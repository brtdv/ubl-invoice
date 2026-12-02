//! Turns UBL names into Rust names.

/// Words that cannot be used as a Rust field name without the `r#` prefix.
const KEYWORDS: &[&str] = &[
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "do", "dyn",
    "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref", "return",
    "static", "struct", "trait", "true", "try", "type", "typeof", "unsafe", "unsized", "use",
    "virtual", "where", "while", "yield",
];

/// Converts a UBL element name such as `UBLVersionID` to `ubl_version_id`.
///
/// UBL names are upper camel case with acronyms in capitals. A word starts at
/// a capital that follows a lower case letter or digit (`taxAmount`), and at
/// the last capital of an acronym that runs into a word (`UBLVersion`).
pub fn snake_case(name: &str) -> String {
    let characters: Vec<char> = name.chars().collect();
    let mut snake = String::with_capacity(name.len() + 4);

    for (index, &character) in characters.iter().enumerate() {
        let previous = index.checked_sub(1).map(|previous| characters[previous]);
        let next = characters.get(index + 1);

        let after_lower =
            previous.is_some_and(|previous| previous.is_lowercase() || previous.is_ascii_digit());
        let ends_acronym = previous.is_some_and(char::is_uppercase)
            && next.is_some_and(|next| next.is_lowercase());
        if character.is_uppercase() && (after_lower || ends_acronym) {
            snake.push('_');
        }
        snake.extend(character.to_lowercase());
    }
    snake
}

/// The Rust field name for a UBL element.
pub fn field_name(element: &str) -> String {
    let snake = snake_case(element);
    if KEYWORDS.contains(&snake.as_str()) {
        format!("r#{snake}")
    } else {
        snake
    }
}

/// The Rust struct name for a UBL type such as `AddressType`.
pub fn struct_name(type_name: &str) -> String {
    type_name
        .strip_suffix("Type")
        .unwrap_or(type_name)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_case_splits_plain_words() {
        assert_eq!(snake_case("AccountingCostCode"), "accounting_cost_code");
    }

    #[test]
    fn snake_case_keeps_a_leading_acronym_together() {
        assert_eq!(snake_case("UBLVersionID"), "ubl_version_id");
    }

    #[test]
    fn snake_case_keeps_a_lone_acronym_together() {
        assert_eq!(snake_case("UUID"), "uuid");
    }

    #[test]
    fn snake_case_starts_a_word_after_a_digit() {
        assert_eq!(snake_case("CV2ID"), "cv2_id");
    }

    #[test]
    fn field_name_escapes_keywords() {
        assert_eq!(field_name("Type"), "r#type");
    }

    #[test]
    fn struct_name_drops_the_type_suffix() {
        assert_eq!(struct_name("AddressType"), "Address");
    }
}
