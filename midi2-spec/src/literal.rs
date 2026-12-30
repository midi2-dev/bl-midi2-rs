//! Literals, read with Kaitai's rules.

/// The value of a Kaitai integer literal: decimal, or `0x`, `0b` or `0o`
/// prefixed, with optional `_` separators.
pub fn int(text: &str) -> Option<u64> {
    let text = text.trim();
    let (digits, radix) = match text.get(..2) {
        Some("0x" | "0X") => (&text[2..], 16),
        Some("0b" | "0B") => (&text[2..], 2),
        Some("0o" | "0O") => (&text[2..], 8),
        _ => (text, 10),
    };
    let digits: String = digits.chars().filter(|c| *c != '_').collect();
    if digits.is_empty() {
        return None;
    }
    u64::from_str_radix(&digits, radix).ok()
}

/// The value of a YAML boolean.
pub fn bool(text: &str) -> Option<bool> {
    match text {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// Whether `text` is a valid Kaitai identifier: lower snake case, starting
/// with a letter.
pub fn is_identifier(text: &str) -> bool {
    let mut chars = text.chars();
    let starts_with_letter = chars.next().is_some_and(|c| c.is_ascii_lowercase());
    starts_with_letter && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal() {
        assert_eq!(int("12"), Some(12));
    }

    #[test]
    fn hex_with_separators() {
        assert_eq!(int("0x00_06"), Some(6));
    }

    #[test]
    fn binary() {
        assert_eq!(int("0b1001"), Some(9));
    }

    #[test]
    fn octal() {
        assert_eq!(int("0o17"), Some(15));
    }

    #[test]
    fn prefix_alone_is_not_a_literal() {
        assert_eq!(int("0x"), None);
    }

    #[test]
    fn words_are_not_literals() {
        assert_eq!(int("group"), None);
    }

    #[test]
    fn identifiers() {
        assert!(is_identifier("pitch_7_9"));
        assert!(!is_identifier("Pitch"));
        assert!(!is_identifier("7th"));
    }
}
