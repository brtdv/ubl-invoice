//! Compiles rule sets and runs them on documents.

use std::fmt::Write as _;

use std::collections::{BTreeSet, HashSet};

use xee_xpath::context::StaticContextBuilder;
use xee_xpath::query::SequenceQuery;
use xee_xpath::{Documents, Queries, Query};
use xot::{Node, Xot};

use crate::expression::{FUNCTIONS_VARIABLE, context_query, rewrite, variables};
use crate::report::{EvaluationError, Finding, Report};
use crate::schematron::{Check, CheckKind, Let};
use crate::short_circuit::short_circuit;
use crate::xslt::function_map;
use crate::{Error, RuleSet};

/// Checks documents against one or more rule sets.
///
/// Building a validator compiles every rule, which takes a moment, so build
/// it once and reuse it for many documents.
///
/// A validator is not `Send`: the XPath engine underneath is single threaded.
/// Create one validator per thread.
///
/// ```
/// use ubl_validator::Validator;
///
/// let validator = Validator::en16931()?;
/// let report = validator.validate("<Invoice xmlns='urn:oasis:names:specification:ubl:schema:xsd:Invoice-2'/>")?;
///
/// assert!(report.breaks("BR-02"), "an invoice without number breaks BR-02");
/// # Ok::<(), ubl_validator::Error>(())
/// ```
#[derive(Debug)]
pub struct Validator {
    rule_sets: Vec<CompiledRuleSet>,
}

#[derive(Debug)]
struct CompiledRuleSet {
    name: String,
    /// Each pattern is a list of rules that compete for the same nodes.
    patterns: Vec<Vec<CompiledRule>>,
}

#[derive(Debug)]
struct CompiledRule {
    /// The original context pattern, used to identify the rule in errors.
    context_pattern: String,
    context: SequenceQuery,
    checks: Vec<CompiledCheck>,
}

#[derive(Debug)]
struct CompiledCheck {
    check: Check,
    query: SequenceQuery,
}

impl Validator {
    /// Compiles the given rule sets into a validator.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Expression`] when an XPath expression of a rule set
    /// does not compile.
    pub fn new(rule_sets: impl IntoIterator<Item = RuleSet>) -> Result<Self, Error> {
        let rule_sets = rule_sets
            .into_iter()
            .map(|rule_set| compile(&rule_set))
            .collect::<Result<_, _>>()?;
        Ok(Self { rule_sets })
    }

    /// A validator for the European standard EN 16931 on its own.
    ///
    /// # Errors
    ///
    /// See [`Validator::new`] and [`RuleSet::from_schematron`].
    pub fn en16931() -> Result<Self, Error> {
        Self::new([RuleSet::en16931()?])
    }

    /// A validator for Peppol BIS Billing 3.0: the EN 16931 rules plus the
    /// Peppol rules on top, as a Peppol access point applies them. Both come
    /// from the embedded Peppol release, which bundles its own copy of the
    /// EN 16931 rules.
    ///
    /// # Errors
    ///
    /// See [`Validator::new`] and [`RuleSet::from_schematron`].
    pub fn peppol_bis_billing() -> Result<Self, Error> {
        Self::new([RuleSet::peppol_en16931()?, RuleSet::peppol_bis_billing()?])
    }

    /// A validator for a Peppol BIS Billing release on disk, for checking
    /// documents against a release other than the embedded one.
    ///
    /// `release` is a folder as `cargo xtask fetch-peppol <version>` creates
    /// it, such as `spec/peppol-bis-billing/3.0.18`.
    ///
    /// # Errors
    ///
    /// See [`Validator::new`] and [`RuleSet::peppol_release`].
    pub fn peppol_release(release: &std::path::Path) -> Result<Self, Error> {
        Self::new(RuleSet::peppol_release(release)?)
    }

    /// Checks one document against every rule set of the validator.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Document`] when `xml` is not well-formed. Broken rules
    /// are not errors; they end up in the [`Report`].
    pub fn validate(&self, xml: &str) -> Result<Report, Error> {
        let mut documents = Documents::new();
        let document = documents
            .add_string_without_uri(xml)
            .map_err(|error| Error::Document(error.to_string()))?;
        let Some(root) = documents.document_node(document) else {
            return Err(Error::Document("the document was not loaded".to_owned()));
        };

        let mut report = Report::default();
        for rule_set in &self.rule_sets {
            for pattern in &rule_set.patterns {
                run_pattern(&rule_set.name, pattern, &mut documents, root, &mut report);
            }
        }
        Ok(report)
    }
}

fn run_pattern(
    rule_set: &str,
    pattern: &[CompiledRule],
    documents: &mut Documents,
    root: Node,
    report: &mut Report,
) {
    // Within a pattern a node belongs to the first rule that matches it.
    let mut claimed: HashSet<Node> = HashSet::new();

    for rule in pattern {
        let nodes = match rule.context.execute(documents, root) {
            Ok(sequence) => sequence,
            Err(error) => {
                report.evaluation_errors.push(EvaluationError {
                    rule_id: format!("context `{}`", rule.context_pattern),
                    location: "/".to_owned(),
                    reason: error.to_string(),
                    rule_set: rule_set.to_owned(),
                });
                continue;
            }
        };
        let nodes: Vec<Node> = nodes
            .iter()
            .filter_map(|item| item.to_node().ok())
            .filter(|node| claimed.insert(*node))
            .collect();

        for node in nodes {
            for compiled in &rule.checks {
                run_check(rule_set, compiled, documents, node, report);
            }
        }
    }
}

fn run_check(
    rule_set: &str,
    compiled: &CompiledCheck,
    documents: &mut Documents,
    node: Node,
    report: &mut Report,
) {
    let check = &compiled.check;
    let holds = compiled
        .query
        .execute(documents, node)
        .and_then(|sequence| sequence.effective_boolean_value().map_err(Into::into));

    match holds {
        Ok(holds) => {
            let complains = match check.kind {
                CheckKind::Assert => !holds,
                CheckKind::Report => holds,
            };
            if complains {
                report.findings.push(Finding {
                    rule_id: check.id.clone(),
                    severity: check.severity,
                    message: check.message.clone(),
                    location: location(documents.xot(), node),
                    test: check.test.clone(),
                    rule_set: rule_set.to_owned(),
                });
            }
        }
        Err(error) => report.evaluation_errors.push(EvaluationError {
            rule_id: check.id.clone(),
            location: location(documents.xot(), node),
            reason: error.to_string(),
            rule_set: rule_set.to_owned(),
        }),
    }
}

fn compile(rule_set: &RuleSet) -> Result<CompiledRuleSet, Error> {
    let schema = &rule_set.schema;
    let mut builder = StaticContextBuilder::default();
    for (prefix, uri) in &schema.namespaces {
        builder.add_namespace(prefix, uri);
    }
    let compiler = Compiler {
        rule_set: &rule_set.name,
        queries: Queries::new(builder),
        function_names: schema
            .functions
            .iter()
            .map(|function| function.name.clone())
            .collect(),
        function_map: function_map(&schema.functions),
    };

    let mut patterns = Vec::with_capacity(schema.patterns.len());
    for pattern in &schema.patterns {
        let mut rules = Vec::with_capacity(pattern.rules.len());
        for rule in &pattern.rules {
            let scope = Scope {
                document: schema.lets.iter().chain(&pattern.lets).collect(),
                node: rule.lets.iter().collect(),
            };
            let checks = rule
                .checks
                .iter()
                .map(|check| {
                    Ok(CompiledCheck {
                        query: compiler.check(check, &scope)?,
                        check: check.clone(),
                    })
                })
                .collect::<Result<_, Error>>()?;
            rules.push(CompiledRule {
                context: compiler.context(&rule.context, &scope)?,
                context_pattern: rule.context.clone(),
                checks,
            });
        }
        patterns.push(rules);
    }

    Ok(CompiledRuleSet {
        name: rule_set.name.clone(),
        patterns,
    })
}

/// The variables a check can refer to, in declaration order.
struct Scope<'a> {
    /// Schema and pattern level variables, evaluated on the document.
    document: Vec<&'a Let>,
    /// Rule level variables, evaluated on the node the rule matched.
    node: Vec<&'a Let>,
}

struct Compiler<'a> {
    rule_set: &'a str,
    queries: Queries<'a>,
    function_names: Vec<String>,
    function_map: String,
}

impl Compiler<'_> {
    /// Compiles the context of a rule into a query that selects the nodes
    /// the rule applies to. A context only sees document level variables:
    /// the variables of the rule itself are defined on the matched node.
    fn context(&self, pattern: &str, scope: &Scope<'_>) -> Result<SequenceQuery, Error> {
        let document_scope = Scope {
            document: scope.document.clone(),
            node: Vec::new(),
        };
        let expression = self.with_variables(&context_query(pattern), &document_scope);
        self.query(&expression, || format!("rule context `{pattern}`"))
    }

    fn check(&self, check: &Check, scope: &Scope<'_>) -> Result<SequenceQuery, Error> {
        let expression = self.with_variables(&format!("boolean({})", check.test), scope);
        self.query(&expression, || format!("check {}", check.id))
    }

    /// Builds one self-contained expression out of `body`.
    ///
    /// Schematron variables become a chain of XPath `let` clauses in front of
    /// the body. Only the variables the body needs are included, because the
    /// chain is evaluated again for every node a rule matches.
    fn with_variables(&self, body: &str, scope: &Scope<'_>) -> String {
        let needed = needed_variables(body, scope);
        let mut expression = String::new();

        for variable in scope
            .document
            .iter()
            .filter(|variable| needed.contains(variable.name.as_str()))
        {
            // A schema or pattern level variable is defined relative to the
            // document, whatever node the rule is checked on.
            let _ = write!(
                expression,
                "let ${} := root(.)/({}) return ",
                variable.name, variable.value
            );
        }
        for variable in scope
            .node
            .iter()
            .filter(|variable| needed.contains(variable.name.as_str()))
        {
            let _ = write!(
                expression,
                "let ${} := ({}) return ",
                variable.name, variable.value
            );
        }
        expression.push_str(body);

        let expression = rewrite(&expression, &self.function_names);
        let expression = if expression.contains(FUNCTIONS_VARIABLE) {
            format!(
                "let ${FUNCTIONS_VARIABLE} := {} return {expression}",
                self.function_map
            )
        } else {
            expression
        };
        short_circuit(&expression)
    }

    fn query(
        &self,
        expression: &str,
        location: impl FnOnce() -> String,
    ) -> Result<SequenceQuery, Error> {
        self.queries
            .sequence(expression)
            .map_err(|error| Error::Expression {
                rule_set: self.rule_set.to_owned(),
                location: location(),
                reason: error.to_string(),
            })
    }
}

/// The variables a test needs, including the ones those variables need.
fn needed_variables<'a>(test: &'a str, scope: &Scope<'a>) -> BTreeSet<&'a str> {
    let mut needed = variables(test);
    // Walking the declarations backwards resolves the dependencies in one
    // pass: a variable can only refer to variables declared before it.
    for variable in scope.node.iter().rev().chain(scope.document.iter().rev()) {
        if needed.contains(variable.name.as_str()) {
            needed.extend(variables(&variable.value));
        }
    }
    needed
}

/// Describes where a node sits in its document, such as
/// `/Invoice/cac:InvoiceLine[2]/cbc:ID`.
fn location(xot: &Xot, node: Node) -> String {
    let mut steps = Vec::new();
    let mut current = Some(node);
    while let Some(node) = current {
        if let Some(step) = step(xot, node) {
            steps.push(step);
        }
        current = xot.parent(node);
    }

    if steps.is_empty() {
        return "/".to_owned();
    }
    steps
        .iter()
        .rev()
        .fold(String::new(), |path, step| path + "/" + step)
}

fn step(xot: &Xot, node: Node) -> Option<String> {
    if xot.is_text(node) {
        return Some("text()".to_owned());
    }
    let name = qualified_name(xot, node)?;
    if xot.is_attribute_node(node) {
        return Some(format!("@{name}"));
    }

    // A position is only added when the element has siblings of the same
    // name, which keeps paths to unique elements short.
    let same_name = |sibling: &Node| xot.node_name(*sibling) == xot.node_name(node);
    let before = xot
        .preceding_siblings(node)
        .filter(|sibling| *sibling != node)
        .filter(same_name)
        .count();
    let after = xot
        .following_siblings(node)
        .filter(|sibling| *sibling != node)
        .filter(same_name)
        .count();
    if before + after == 0 {
        Some(name)
    } else {
        Some(format!("{name}[{}]", before + 1))
    }
}

fn qualified_name(xot: &Xot, node: Node) -> Option<String> {
    let (local, namespace) = xot.name_ns_str(xot.node_name(node)?);
    let prefix = match namespace {
        "urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2" => "cbc:",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2" => "cac:",
        "urn:oasis:names:specification:ubl:schema:xsd:CommonExtensionComponents-2" => "ext:",
        _ => "",
    };
    Some(format!("{prefix}{local}"))
}
