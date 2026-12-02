//! Makes `and` and `or` stop at the first operand that decides the outcome.
//!
//! XPath leaves it to the engine whether `A and B` evaluates `B` when `A` is
//! already false. The rule sets are written against Saxon, which does not,
//! and they rely on it: `string(number(.)) != 'NaN' and xs:integer(.) >= 0`
//! only casts once the first operand has established that the cast works.
//! The engine used here evaluates both operands and fails on the cast.
//!
//! A conditional is lazy in every engine, so the operators are rewritten:
//!
//! ```text
//! A and B   becomes   if (A) then boolean(B) else false()
//! A or B    becomes   if (A) then true() else boolean(B)
//! ```
//!
//! The rewrite works on the expression text. It only has to find the `and`
//! and `or` operators of each nesting level, which needs brackets, string
//! literals and a few keywords, not a full XPath grammar.
//!
//! The output is kept free of extra parentheses on purpose. The parser of the
//! engine slows down by a factor of four for every level of nested
//! parentheses, so a rewrite that wrapped each conditional made the rule
//! sets take twelve seconds to compile instead of half a second. A
//! conditional needs no parentheses where an operand chain stood: the chain
//! always fills a whole bracket, argument or branch.

/// Keywords that end an operand of `and` and `or` without being part of it:
/// both operators bind tighter than the expressions these keywords belong to.
const BOUNDARY_KEYWORDS: &[&str] = &["return", "satisfies", "then", "else"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operator {
    And,
    Or,
}

/// Rewrites every `and` and `or` of an expression into a conditional.
pub(crate) fn short_circuit(expression: &str) -> String {
    let characters: Vec<char> = expression.chars().collect();
    let mut position = 0;
    level(&characters, &mut position, None)
}

/// The operands and operators collected between two boundaries.
#[derive(Default)]
struct Segment {
    operands: Vec<String>,
    operators: Vec<Operator>,
    current: String,
}

impl Segment {
    fn operator(&mut self, operator: Operator) {
        self.operands.push(std::mem::take(&mut self.current));
        self.operators.push(operator);
    }

    /// Writes the segment to `output` and resets it.
    fn flush(&mut self, output: &mut String) {
        let last = std::mem::take(&mut self.current);
        if self.operators.is_empty() {
            output.push_str(&last);
            return;
        }
        self.operands.push(last);

        // `or` binds weaker than `and`, so the operands between two `or`
        // operators form one conjunction.
        let mut disjunction: Vec<Vec<&str>> = vec![Vec::new()];
        let mut operands = self.operands.iter().map(|operand| operand.trim());
        if let Some(first) = operands.next() {
            disjunction[0].push(first);
        }
        for (operator, operand) in self.operators.iter().zip(operands) {
            if *operator == Operator::Or {
                disjunction.push(Vec::new());
            }
            if let Some(conjunction) = disjunction.last_mut() {
                conjunction.push(operand);
            }
        }

        let conjunctions: Vec<String> = disjunction
            .iter()
            .map(|operands| conjunction(operands))
            .collect();
        output.push(' ');
        output.push_str(&alternatives(&conjunctions, &disjunction));
        output.push(' ');

        self.operands.clear();
        self.operators.clear();
    }
}

/// `A and B and C` as nested conditionals.
fn conjunction(operands: &[&str]) -> String {
    match operands {
        [] => "true()".to_owned(),
        [only] => (*only).to_owned(),
        [first, last] => format!("if ({first}) then {} else false()", as_boolean(last)),
        [first, rest @ ..] => format!("if ({first}) then {} else false()", conjunction(rest)),
    }
}

/// `A or B or C` as nested conditionals. `sources` holds the operands each
/// alternative was built from, to tell a plain operand from a conjunction.
fn alternatives(operands: &[String], sources: &[Vec<&str>]) -> String {
    match (operands, sources) {
        ([], _) | (_, []) => "false()".to_owned(),
        ([only], _) => only.clone(),
        ([first, rest @ ..], [_, rest_sources @ ..]) => {
            let remainder = match (rest, rest_sources) {
                // A lone last operand is the value of the whole chain. A
                // conjunction was rewritten above and already is a boolean.
                ([last], [source]) if source.len() == 1 => as_boolean(last),
                _ => alternatives(rest, rest_sources),
            };
            format!("if ({first}) then true() else {remainder}")
        }
    }
}

/// The last operand of a chain is the value of the whole chain, so it needs
/// the conversion to a boolean that the operator would have applied. The
/// conversion is left out where the operand is a boolean anyway, because the
/// call adds a level of parentheses.
fn as_boolean(operand: &str) -> String {
    if yields_boolean(operand) {
        operand.to_owned()
    } else {
        format!("boolean({operand})")
    }
}

/// Functions that return a boolean, as they appear at the start of an operand.
const BOOLEAN_FUNCTIONS: &[&str] = &[
    "not(",
    "exists(",
    "empty(",
    "matches(",
    "contains(",
    "starts-with(",
    "ends-with(",
    "boolean(",
    "true()",
    "false()",
];

/// Tells whether an operand is certain to evaluate to a single boolean:
/// a comparison, or one call of a boolean function.
fn yields_boolean(operand: &str) -> bool {
    let characters: Vec<char> = operand.chars().collect();
    let mut depth = 0_usize;
    let mut quote: Option<char> = None;
    let mut top_level_comparison = false;
    // Position right after the bracket that closes the first group, used to
    // tell `not(A)` from `not(A)/b` or `exists(A) + 1`.
    let mut first_group_end = None;

    for (index, &character) in characters.iter().enumerate() {
        match quote {
            Some(open) => {
                if character == open {
                    quote = None;
                }
            }
            None => match character {
                '\'' | '"' => quote = Some(character),
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 && first_group_end.is_none() {
                        first_group_end = Some(index + 1);
                    }
                }
                '=' | '<' | '>' if depth == 0 => top_level_comparison = true,
                _ => {}
            },
        }
    }

    let is_single_boolean_call = BOOLEAN_FUNCTIONS
        .iter()
        .any(|function| operand.starts_with(function))
        && first_group_end == Some(characters.len());
    top_level_comparison || is_single_boolean_call
}

fn is_name_character(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '_' | '-' | '.')
}

/// Rewrites one nesting level, up to the closing bracket `closing` or the end
/// of the input.
fn level(characters: &[char], position: &mut usize, closing: Option<char>) -> String {
    let mut output = String::new();
    let mut segment = Segment::default();

    while let Some(&character) = characters.get(*position) {
        match character {
            _ if Some(character) == closing => break,
            '\'' | '"' => copy_literal(characters, position, &mut segment.current),
            '(' | '[' | '{' => {
                let close = match character {
                    '(' => ')',
                    '[' => ']',
                    _ => '}',
                };
                *position += 1;
                let inner = level(characters, position, Some(close));
                // Skips the closing bracket; at the end of a malformed
                // expression there is none, and the compiler reports it.
                *position += 1;
                segment.current.push(character);
                segment.current.push_str(&inner);
                segment.current.push(close);
            }
            ',' => {
                segment.flush(&mut output);
                output.push(',');
                *position += 1;
            }
            ':' if characters.get(*position + 1) == Some(&'=') => {
                segment.flush(&mut output);
                output.push_str(":=");
                *position += 2;
            }
            _ if starts_word(characters, *position) => {
                let word = read_word(characters, position);
                match word.as_str() {
                    "and" => segment.operator(Operator::And),
                    "or" => segment.operator(Operator::Or),
                    keyword if BOUNDARY_KEYWORDS.contains(&keyword) => {
                        segment.flush(&mut output);
                        output.push_str(keyword);
                    }
                    _ => segment.current.push_str(&word),
                }
            }
            _ => {
                segment.current.push(character);
                *position += 1;
            }
        }
    }

    segment.flush(&mut output);
    output
}

/// Tells whether a name starts at `position`: a letter that does not continue
/// a name and is not the name of a variable, an attribute or a prefixed name.
fn starts_word(characters: &[char], position: usize) -> bool {
    let previous = position
        .checked_sub(1)
        .and_then(|previous| characters.get(previous));
    characters[position].is_alphabetic()
        && !previous.is_some_and(|previous| {
            is_name_character(*previous) || matches!(previous, '$' | '@' | ':')
        })
}

/// Reads a name. A name that is followed by a colon is a prefix, never a
/// keyword, so the colon is kept with it to make it fail the keyword checks.
fn read_word(characters: &[char], position: &mut usize) -> String {
    let mut word = String::new();
    while let Some(character) = characters
        .get(*position)
        .filter(|character| is_name_character(**character))
    {
        word.push(*character);
        *position += 1;
    }
    let is_prefix =
        characters.get(*position) == Some(&':') && characters.get(*position + 1) != Some(&'=');
    if is_prefix {
        word.push(':');
        *position += 1;
    }
    word
}

/// Copies a string literal, including its quotes, without looking inside.
fn copy_literal(characters: &[char], position: &mut usize, output: &mut String) {
    let quote = characters[*position];
    output.push(quote);
    *position += 1;
    while let Some(&character) = characters.get(*position) {
        output.push(character);
        *position += 1;
        if character == quote {
            // A doubled quote is an escaped quote and stays inside the literal.
            if characters.get(*position) == Some(&quote) {
                output.push(quote);
                *position += 1;
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    /// Collapses whitespace, so that the tests do not depend on spacing.
    fn rewritten(expression: &str) -> String {
        short_circuit(expression)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn expression_without_operators_is_unchanged() {
        assert_eq!(rewritten("exists(cbc:ID)"), "exists(cbc:ID)");
    }

    #[test]
    fn and_becomes_a_conditional() {
        assert_eq!(rewritten("A and B"), "if (A) then boolean(B) else false()");
    }

    #[test]
    fn or_becomes_a_conditional() {
        assert_eq!(rewritten("A or B"), "if (A) then true() else boolean(B)");
    }

    #[test]
    fn chain_of_and_nests_to_the_right() {
        assert_eq!(
            rewritten("A and B and C"),
            "if (A) then if (B) then boolean(C) else false() else false()"
        );
    }

    #[test]
    fn chain_of_or_nests_to_the_right() {
        assert_eq!(
            rewritten("A or B or C"),
            "if (A) then true() else if (B) then true() else boolean(C)"
        );
    }

    #[test]
    fn and_binds_tighter_than_or() {
        assert_eq!(
            rewritten("A or B and C"),
            "if (A) then true() else if (B) then boolean(C) else false()"
        );
    }

    #[test]
    fn conjunction_can_be_the_first_alternative() {
        assert_eq!(
            rewritten("A and B or C"),
            "if (if (A) then boolean(B) else false()) then true() else boolean(C)"
        );
    }

    #[test]
    fn comparison_as_last_operand_needs_no_conversion() {
        assert_eq!(
            rewritten("A and cbc:ID = 'x'"),
            "if (A) then cbc:ID = 'x' else false()"
        );
    }

    #[test]
    fn boolean_function_as_last_operand_needs_no_conversion() {
        assert_eq!(rewritten("A or not(B)"), "if (A) then true() else not(B)");
    }

    #[test]
    fn path_that_starts_with_a_boolean_function_is_converted() {
        assert_eq!(
            rewritten("A and exists(B)/c"),
            "if (A) then boolean(exists(B)/c) else false()"
        );
    }

    #[test]
    fn comparison_inside_a_predicate_does_not_make_a_path_boolean() {
        assert_eq!(
            rewritten("A and cac:B[cbc:ID = 1]"),
            "if (A) then boolean(cac:B[cbc:ID = 1]) else false()"
        );
    }

    #[test]
    fn operators_inside_parentheses_are_rewritten() {
        assert_eq!(
            rewritten("not(A and B)"),
            "not( if (A) then boolean(B) else false() )"
        );
    }

    #[test]
    fn operators_inside_a_predicate_are_rewritten() {
        assert_eq!(
            rewritten("cac:Item[cbc:Name or cbc:Description]"),
            "cac:Item[ if (cbc:Name) then true() else boolean(cbc:Description) ]"
        );
    }

    #[test]
    fn function_arguments_are_rewritten_separately() {
        assert_eq!(
            rewritten("f(A and B, C)"),
            "f( if (A) then boolean(B) else false() , C)"
        );
    }

    #[test]
    fn branches_of_a_conditional_are_rewritten_separately() {
        assert_eq!(
            rewritten("if (A) then B or C else D"),
            "if (A) then if (B) then true() else boolean(C) else D"
        );
    }

    #[test]
    fn body_of_a_quantified_expression_is_rewritten() {
        assert_eq!(
            rewritten("some $c in $list satisfies $c = 1 and $c = 2"),
            "some $c in $list satisfies if ($c = 1) then $c = 2 else false()"
        );
    }

    #[test]
    fn value_of_a_let_clause_is_rewritten() {
        assert_eq!(
            rewritten("let $x := A or B return $x"),
            "let $x := if (A) then true() else boolean(B) return $x"
        );
    }

    #[test]
    fn operator_word_inside_a_literal_is_left_alone() {
        assert_eq!(rewritten(". = 'this and that'"), ". = 'this and that'");
    }

    #[test]
    fn name_that_contains_an_operator_word_is_left_alone() {
        assert_eq!(
            rewritten("cbc:BrandName = $android"),
            "cbc:BrandName = $android"
        );
    }

    #[test]
    fn element_with_a_prefix_named_like_an_operator_is_left_alone() {
        assert_eq!(rewritten("or:Thing = 1"), "or:Thing = 1");
    }

    #[test]
    fn literal_with_an_escaped_quote_is_copied_whole() {
        assert_eq!(rewritten("'it''s (' = A"), "'it''s (' = A");
    }
}
