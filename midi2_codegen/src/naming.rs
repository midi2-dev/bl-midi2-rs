//! Rust names for the description's snake_case ids.

/// The `PascalCase` form of a snake_case id. An `_` between two runs of
/// digits is kept, so `pitch_7_9` becomes `Pitch7_9`.
pub fn pascal_case(id: &str) -> String {
    let mut out = String::new();
    for part in id.split('_').filter(|p| !p.is_empty()) {
        let between_digits = out.ends_with(|c: char| c.is_ascii_digit())
            && part.starts_with(|c: char| c.is_ascii_digit());
        if between_digits {
            out.push('_');
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    out
}

/// An identifier token.
pub fn ident(name: &str) -> proc_macro2::Ident {
    proc_macro2::Ident::new(name, proc_macro2::Span::call_site())
}

/// The identifier for a message's Rust type.
pub fn type_ident(id: &str) -> proc_macro2::Ident {
    ident(&pascal_case(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words() {
        assert_eq!(pascal_case("note_on"), "NoteOn");
    }

    #[test]
    fn digit_suffix() {
        assert_eq!(pascal_case("channel_voice2"), "ChannelVoice2");
    }

    #[test]
    fn ordinal() {
        assert_eq!(pascal_case("major_6th"), "Major6th");
    }

    #[test]
    fn digit_runs_keep_their_separator() {
        assert_eq!(pascal_case("pitch_7_9"), "Pitch7_9");
    }
}
