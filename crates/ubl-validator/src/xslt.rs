//! Translates the XSLT functions of a rule set to XPath.
//!
//! Peppol defines its check digit helpers (`u:gln`, `u:mod11`, ...) as
//! `xsl:function` elements inside the Schematron file. The XPath engine has no
//! XSLT, but the functions only use a small, declarative part of it: local
//! variables, one final `xsl:sequence`, and `xsl:choose`. That part maps one
//! to one onto an XPath 3.1 inline function:
//!
//! ```text
//! <function name="u:slack">                function($__functions, $exp as xs:decimal) {
//!   <param name="exp" as="xs:decimal"/>      let $twice := ($exp * 2) return
//!   <variable name="twice" select="..."/>    ($twice > 0)
//!   <sequence select="$twice > 0"/>        }
//! </function>
//! ```
//!
//! Every function takes the map of all functions as its first argument, which
//! is how they call each other (and themselves) without named functions.

use std::fmt::Write as _;

use roxmltree::Node;

use crate::expression::{FUNCTIONS_VARIABLE, rewrite};
use crate::schematron::Function;

const XSLT: &str = "http://www.w3.org/1999/XSL/Transform";

/// Translates one `xsl:function`. The error is a description of the
/// unsupported construct.
pub(crate) fn inline_function(function: Node<'_, '_>) -> Result<Function, String> {
    let name = function
        .attribute("name")
        .ok_or("<function> without `name` attribute")?;
    let elements: Vec<Node<'_, '_>> = function.children().filter(Node::is_element).collect();

    let mut parameters = vec![format!("${FUNCTIONS_VARIABLE}")];
    let parameter_count = elements
        .iter()
        .take_while(|element| is_xslt(**element, "param"))
        .count();
    for parameter in &elements[..parameter_count] {
        let parameter_name = parameter
            .attribute("name")
            .ok_or("<param> without `name` attribute")?;
        parameters.push(match parameter.attribute("as") {
            Some(sequence_type) => format!("${parameter_name} as {sequence_type}"),
            None => format!("${parameter_name}"),
        });
    }

    let body = body(&elements[parameter_count..])
        .map_err(|reason| format!("function {name}: {reason}"))?;
    Ok(Function {
        name: name.to_owned(),
        xpath: format!("function({}) {{ {body} }}", parameters.join(", ")),
    })
}

fn is_xslt(node: Node<'_, '_>, name: &str) -> bool {
    node.has_tag_name((XSLT, name))
}

/// Translates a sequence of instructions: variables followed by the
/// instruction that produces the result.
fn body(instructions: &[Node<'_, '_>]) -> Result<String, String> {
    let Some((first, rest)) = instructions.split_first() else {
        return Err("an instruction that produces the result is missing".to_owned());
    };

    if is_xslt(*first, "variable") {
        let name = first
            .attribute("name")
            .ok_or("<variable> without `name` attribute")?;
        return Ok(format!(
            "let ${name} := {} return {}",
            variable_value(*first)?,
            body(rest)?
        ));
    }
    if !rest.is_empty() {
        return Err(format!(
            "<{}> is followed by more instructions",
            first.tag_name().name()
        ));
    }
    // Older Peppol releases return the result with `xsl:value-of`. That yields
    // the value as text, which the declared return type of the function then
    // casts back. The functions return booleans and integers, for which that
    // round trip changes nothing, so both instructions translate alike.
    if is_xslt(*first, "sequence") || is_xslt(*first, "value-of") {
        return select(*first);
    }
    if is_xslt(*first, "choose") {
        return choose(*first);
    }
    Err(format!(
        "unsupported instruction <{}>",
        first.tag_name().name()
    ))
}

fn select(node: Node<'_, '_>) -> Result<String, String> {
    let expression = node
        .attribute("select")
        .ok_or_else(|| format!("<{}> without `select` attribute", node.tag_name().name()))?;
    Ok(format!("({expression})"))
}

/// The value of an `xsl:variable`: its `select`, a nested `xsl:sequence`, or
/// its text content as a string.
fn variable_value(variable: Node<'_, '_>) -> Result<String, String> {
    if variable.has_attribute("select") {
        return select(variable);
    }
    let children: Vec<Node<'_, '_>> = variable.children().filter(Node::is_element).collect();
    if !children.is_empty() {
        return body(&children);
    }
    let text = variable.text().unwrap_or_default();
    Ok(format!("'{}'", text.replace('\'', "''")))
}

fn choose(choose: Node<'_, '_>) -> Result<String, String> {
    let mut expression = String::new();
    let mut has_otherwise = false;

    for branch in choose.children().filter(Node::is_element) {
        let instructions: Vec<Node<'_, '_>> = branch.children().filter(Node::is_element).collect();
        if is_xslt(branch, "when") {
            let test = branch
                .attribute("test")
                .ok_or("<when> without `test` attribute")?;
            let _ = write!(
                expression,
                "if ({test}) then ({}) else ",
                body(&instructions)?
            );
        } else if is_xslt(branch, "otherwise") {
            let _ = write!(expression, "({})", body(&instructions)?);
            has_otherwise = true;
        } else {
            return Err(format!("<{}> inside <choose>", branch.tag_name().name()));
        }
    }
    if !has_otherwise {
        // Without `xsl:otherwise` no branch may match, which yields nothing.
        expression.push_str("()");
    }
    Ok(expression)
}

/// Builds the expression for the map that holds every function of a rule set.
pub(crate) fn function_map(functions: &[Function]) -> String {
    let names: Vec<String> = functions
        .iter()
        .map(|function| function.name.clone())
        .collect();
    let entries: Vec<String> = functions
        .iter()
        .map(|function| format!("'{}': {}", function.name, rewrite(&function.xpath, &names)))
        .collect();
    format!("map {{ {} }}", entries.join(", "))
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    fn translate(function: &str) -> Result<Function, String> {
        let text = format!(r#"<x xmlns="http://www.w3.org/1999/XSL/Transform">{function}</x>"#);
        let document = roxmltree::Document::parse(&text).unwrap();
        let node = document.root_element().first_element_child().unwrap();
        inline_function(node)
    }

    #[test]
    fn inline_function_passes_the_function_map_as_first_parameter() {
        let function = translate(
            r#"<function name="u:id"><param name="val"/><sequence select="$val"/></function>"#,
        )
        .unwrap();

        assert_eq!(function.xpath, "function($__functions, $val) { ($val) }");
    }

    #[test]
    fn inline_function_keeps_the_type_of_a_parameter() {
        let function =
            translate(r#"<function name="u:id"><param name="val" as="xs:decimal"/><sequence select="$val"/></function>"#)
                .unwrap();

        assert_eq!(
            function.xpath,
            "function($__functions, $val as xs:decimal) { ($val) }"
        );
    }

    #[test]
    fn inline_function_turns_a_variable_into_a_let() {
        let function = translate(
            r#"<function name="u:f"><variable name="twice" select="2 * 2"/><sequence select="$twice"/></function>"#,
        )
        .unwrap();

        assert_eq!(
            function.xpath,
            "function($__functions) { let $twice := (2 * 2) return ($twice) }"
        );
    }

    #[test]
    fn inline_function_turns_variable_text_into_a_string() {
        let function =
            translate(r#"<function name="u:f"><variable name="letters">AB'C</variable><sequence select="$letters"/></function>"#)
                .unwrap();

        assert_eq!(
            function.xpath,
            "function($__functions) { let $letters := 'AB''C' return ($letters) }"
        );
    }

    #[test]
    fn inline_function_accepts_value_of_as_result() {
        let function =
            translate(r#"<function name="u:f"><value-of select="1 = 1"/></function>"#).unwrap();

        assert_eq!(function.xpath, "function($__functions) { (1 = 1) }");
    }

    #[test]
    fn inline_function_turns_choose_into_if_then_else() {
        let function = translate(
            r#"<function name="u:f"><choose><when test="1 = 1"><sequence select="true()"/></when><otherwise><sequence select="false()"/></otherwise></choose></function>"#,
        )
        .unwrap();

        assert_eq!(
            function.xpath,
            "function($__functions) { if (1 = 1) then ((true())) else ((false())) }"
        );
    }

    #[test]
    fn inline_function_returns_error_when_an_instruction_is_unsupported() {
        let error = translate(r#"<function name="u:f"><for-each select="1 to 3"/></function>"#)
            .unwrap_err();

        assert_eq!(error, "function u:f: unsupported instruction <for-each>");
    }

    #[test]
    fn function_map_lets_functions_call_each_other() {
        let functions = vec![
            Function {
                name: "u:a".to_owned(),
                xpath: "function($__functions) { u:b() }".to_owned(),
            },
            Function {
                name: "u:b".to_owned(),
                xpath: "function($__functions) { 1 }".to_owned(),
            },
        ];

        assert_eq!(
            function_map(&functions),
            "map { 'u:a': function($__functions) { $__functions('u:b')($__functions) }, 'u:b': function($__functions) { 1 } }"
        );
    }
}
