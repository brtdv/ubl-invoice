//! Text-level rewriting of the XPath expressions found in Schematron files.
//!
//! The XPath engine receives plain XPath 3.1. Schematron adds things on top
//! that have to be folded into the expression text first: rule contexts are
//! match patterns rather than expressions, and tests may call functions that
//! the rule set defines itself. Everything here works on the expression text
//! and only needs to tell code from string literals, so no XPath parser is
//! involved.

use std::fmt::Write as _;

use std::collections::BTreeSet;

/// Name of the variable that holds the functions a rule set defines.
pub(crate) const FUNCTIONS_VARIABLE: &str = "__functions";

/// Splits an expression into code and string literal segments.
///
/// Yields `(is_literal, text)` pairs that concatenate back to the input. A
/// literal includes its quotes; a doubled quote inside a literal is the XPath
/// escape for that quote and does not end it.
fn segments(expression: &str) -> Vec<(bool, &str)> {
    let mut segments = Vec::new();
    let mut start = 0;
    let mut quote: Option<char> = None;
    let mut characters = expression.char_indices().peekable();

    while let Some((index, character)) = characters.next() {
        match quote {
            None if character == '\'' || character == '"' => {
                segments.push((false, &expression[start..index]));
                start = index;
                quote = Some(character);
            }
            Some(open) if character == open => {
                if characters.peek().is_some_and(|(_, next)| *next == open) {
                    characters.next();
                } else {
                    let end = index + character.len_utf8();
                    segments.push((true, &expression[start..end]));
                    start = end;
                    quote = None;
                }
            }
            _ => {}
        }
    }
    segments.push((quote.is_some(), &expression[start..]));
    segments
}

fn is_name_character(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '_' | '-' | '.' | ':')
}

/// Turns the match pattern of a rule context into an expression that selects
/// every matching node of a document.
///
/// A pattern such as `cac:InvoiceLine | cac:CreditNoteLine` matches a node
/// anywhere in the document, so each alternative that does not start at the
/// root gets a `//` in front.
pub(crate) fn context_query(pattern: &str) -> String {
    let alternatives: Vec<String> = split_union(pattern)
        .into_iter()
        .map(str::trim)
        .map(|alternative| {
            if alternative.starts_with('/') {
                alternative.to_owned()
            } else {
                format!("//{alternative}")
            }
        })
        .collect();
    format!("({})", alternatives.join(" | "))
}

/// Splits a pattern on the `|` operators that are not nested in a predicate,
/// a parenthesised expression or a string literal.
fn split_union(pattern: &str) -> Vec<&str> {
    let mut alternatives = Vec::new();
    let mut depth = 0_usize;
    let mut start = 0;
    let mut offset = 0;

    for (is_literal, segment) in segments(pattern) {
        if !is_literal {
            for (index, character) in segment.char_indices() {
                match character {
                    '[' | '(' => depth += 1,
                    ']' | ')' => depth = depth.saturating_sub(1),
                    '|' if depth == 0 => {
                        alternatives.push(&pattern[start..offset + index]);
                        start = offset + index + 1;
                    }
                    _ => {}
                }
            }
        }
        offset += segment.len();
    }
    alternatives.push(&pattern[start..]);
    alternatives
}

/// The names of the variables an expression refers to.
pub(crate) fn variables(expression: &str) -> BTreeSet<&str> {
    let mut names = BTreeSet::new();
    for (is_literal, segment) in segments(expression) {
        if is_literal {
            continue;
        }
        let mut rest = segment;
        while let Some(dollar) = rest.find('$') {
            let after = &rest[dollar + 1..];
            let end = after
                .find(|character| !is_name_character(character))
                .unwrap_or(after.len());
            if end > 0 {
                names.insert(&after[..end]);
            }
            rest = &after[end..];
        }
    }
    names
}

/// Rewrites an expression so that the XPath engine can run it.
///
/// - A call to a function that the rule set defines, `u:gln(x)`, becomes a
///   lookup in the function map: `$__functions('u:gln')($__functions, x)`.
///   The map is passed along so that the functions can call each other.
/// - `name()` becomes `local-name()`. The engine fails on `name()` for
///   documents that bind one namespace to both a prefix and the default
///   namespace. The official rules only use it to test the end of an element
///   name, where the prefix makes no difference.
/// - `normalize-space()` and the other string functions that default to the
///   context item get that item as explicit argument, see [`CONTEXT_CALLS`].
pub(crate) fn rewrite(expression: &str, functions: &[String]) -> String {
    let mut output = String::with_capacity(expression.len());
    for (is_literal, segment) in segments(expression) {
        if is_literal {
            output.push_str(segment);
        } else {
            rewrite_code(segment, functions, &mut output);
        }
    }
    output
}

fn rewrite_code(code: &str, functions: &[String], output: &mut String) {
    let mut index = 0;
    while index < code.len() {
        let rest = &code[index..];
        let starts_name = !code[..index].chars().next_back().is_some_and(|previous| {
            is_name_character(previous) || previous == '$' || previous == '@'
        });

        if starts_name {
            if let Some(length) = function_call(rest, functions) {
                let name = &rest[..length];
                let after_parenthesis = length + call_parenthesis(&rest[length..]).unwrap_or(0);
                // A call without arguments must not end up with a dangling comma.
                let separator = if rest[after_parenthesis..].trim_start().starts_with(')') {
                    ""
                } else {
                    ", "
                };
                let _ = write!(
                    output,
                    "${FUNCTIONS_VARIABLE}('{name}')(${FUNCTIONS_VARIABLE}{separator}"
                );
                index += after_parenthesis;
                continue;
            }
            if let Some((replacement, length)) = context_call(rest) {
                output.push_str(replacement);
                index += length;
                continue;
            }
        }

        let character = rest.chars().next().unwrap_or_default();
        output.push(character);
        index += character.len_utf8().max(1);
    }
}

/// When `text` starts with a call to one of `functions`, returns the length
/// of the function name.
fn function_call(text: &str, functions: &[String]) -> Option<usize> {
    functions
        .iter()
        .map(String::as_str)
        .find(|name| {
            text.strip_prefix(*name)
                .is_some_and(|rest| call_parenthesis(rest).is_some())
        })
        .map(str::len)
}

/// When `text` starts with optional whitespace and `(`, returns the length up
/// to and including the parenthesis.
fn call_parenthesis(text: &str) -> Option<usize> {
    let trimmed = text.trim_start();
    trimmed
        .starts_with('(')
        .then(|| text.len() - trimmed.len() + 1)
}

/// Calls without arguments that are replaced by an equivalent the engine
/// handles, as `(call, replacement)`.
///
/// The string functions default to the context item when called without
/// argument. The engine rejects that form when the context item is a node, so
/// the context item is passed explicitly, which means the same.
const CONTEXT_CALLS: &[(&str, &str)] = &[
    ("name", "local-name()"),
    ("normalize-space", "normalize-space(.)"),
    ("string-length", "string-length(.)"),
    ("string", "string(.)"),
    ("number", "number(.)"),
];

/// When `text` starts with one of [`CONTEXT_CALLS`] without arguments,
/// returns its replacement and the length of the call.
fn context_call(text: &str) -> Option<(&'static str, usize)> {
    CONTEXT_CALLS.iter().find_map(|(name, replacement)| {
        let rest = text.strip_prefix(name)?;
        let open = call_parenthesis(rest)?;
        let inside = &rest[open..];
        let trimmed = inside.trim_start();
        trimmed.starts_with(')').then(|| {
            (
                *replacement,
                name.len() + open + (inside.len() - trimmed.len()) + 1,
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    fn functions() -> Vec<String> {
        vec![
            "u:checkCF".to_owned(),
            "u:checkCF16".to_owned(),
            "u:gln".to_owned(),
        ]
    }

    #[test]
    fn context_query_searches_a_relative_pattern_everywhere() {
        assert_eq!(context_query("cac:InvoiceLine"), "(//cac:InvoiceLine)");
    }

    #[test]
    fn context_query_keeps_an_absolute_pattern() {
        assert_eq!(context_query("/ubl:Invoice"), "(/ubl:Invoice)");
    }

    #[test]
    fn context_query_handles_each_alternative_of_a_union() {
        assert_eq!(
            context_query("cac:InvoiceLine | /cn:CreditNote/cac:CreditNoteLine"),
            "(//cac:InvoiceLine | /cn:CreditNote/cac:CreditNoteLine)"
        );
    }

    #[test]
    fn context_query_does_not_split_a_union_inside_a_predicate() {
        assert_eq!(
            context_query("cac:Item[cbc:Name | cbc:Description]"),
            "(//cac:Item[cbc:Name | cbc:Description])"
        );
    }

    #[test]
    fn context_query_does_not_split_on_a_pipe_inside_a_literal() {
        assert_eq!(
            context_query("cbc:ID[contains(., '|')]"),
            "(//cbc:ID[contains(., '|')])"
        );
    }

    #[test]
    fn variables_finds_every_reference() {
        let names: Vec<&str> = variables("$supplierCountry = 'DE' and not($isGreekSender)")
            .into_iter()
            .collect();

        assert_eq!(names, vec!["isGreekSender", "supplierCountry"]);
    }

    #[test]
    fn variables_ignores_a_dollar_inside_a_literal() {
        assert!(variables("matches(., '^[0-9]+$')").is_empty());
    }

    #[test]
    fn rewrite_routes_a_function_call_through_the_function_map() {
        assert_eq!(
            rewrite("u:gln(cbc:ID)", &functions()),
            "$__functions('u:gln')($__functions, cbc:ID)"
        );
    }

    #[test]
    fn rewrite_passes_only_the_function_map_to_a_call_without_arguments() {
        assert_eq!(
            rewrite("u:gln()", &functions()),
            "$__functions('u:gln')($__functions)"
        );
    }

    #[test]
    fn rewrite_tells_functions_with_a_common_prefix_apart() {
        assert_eq!(
            rewrite("u:checkCF16($arg)", &functions()),
            "$__functions('u:checkCF16')($__functions, $arg)"
        );
    }

    #[test]
    fn rewrite_leaves_a_function_name_inside_a_literal_alone() {
        assert_eq!(rewrite(". = 'u:gln(1)'", &functions()), ". = 'u:gln(1)'");
    }

    #[test]
    fn rewrite_replaces_name_with_local_name() {
        assert_eq!(
            rewrite("//*[ends-with(name(), 'Amount')]", &[]),
            "//*[ends-with(local-name(), 'Amount')]"
        );
    }

    #[test]
    fn rewrite_passes_the_context_item_to_normalize_space() {
        assert_eq!(
            rewrite("matches(normalize-space(), '^[0-9]+$')", &[]),
            "matches(normalize-space(.), '^[0-9]+$')"
        );
    }

    #[test]
    fn rewrite_leaves_a_call_with_arguments_alone() {
        assert_eq!(
            rewrite("string-length(cbc:ID) > 0", &[]),
            "string-length(cbc:ID) > 0"
        );
    }

    #[test]
    fn rewrite_leaves_local_name_alone() {
        assert_eq!(
            rewrite("local-name() = 'Invoice'", &[]),
            "local-name() = 'Invoice'"
        );
    }

    #[test]
    fn rewrite_leaves_a_literal_with_an_escaped_quote_alone() {
        assert_eq!(rewrite("'it''s name()'", &[]), "'it''s name()'");
    }
}
