//! Each profile rule fires on a description that breaks it.

use midi2_spec::{load_files, File, FILES};

/// The error from loading the description with `old` replaced by `new` in the
/// file `id`.
fn error_with(id: &str, old: &str, new: &str) -> String {
    let files: Vec<File> = FILES
        .iter()
        .map(|file| {
            if file.id != id {
                return *file;
            }
            assert!(file.source.contains(old), "{id}.ksy has no `{old}`");
            let source = file.source.replacen(old, new, 1);
            File {
                id: file.id,
                source: Box::leak(source.into_boxed_str()),
            }
        })
        .collect();
    load_files(&files).unwrap_err().to_string()
}

fn assert_contains(error: String, expected: &str) {
    assert!(
        error.contains(expected),
        "`{error}` doesn't say `{expected}`"
    );
}

#[test]
fn fields_fill_the_packet() {
    let error = error_with(
        "utility",
        "{id: reserved_1, type: b20}",
        "{id: reserved_1, type: b19}",
    );
    assert_contains(error, "The fields are 31 bits, but a packet is 32");
}

#[test]
fn fields_stay_in_their_word() {
    let error = error_with(
        "channel_voice2",
        "      - {id: reserved_0, type: b16}\n      - {id: channel_pressure_data, type: u4, doc: The pressure on the channel.}\n",
        "      - {id: reserved_0, type: b8}\n      - {id: channel_pressure_data, type: b32}\n      - {id: reserved_9, type: b8}\n",
    );
    assert_contains(error, "crosses a 32-bit word boundary");
}

#[test]
fn unknown_extension_keys_are_rejected() {
    let error = error_with(
        "utility",
        "-midi2-size: {ump-words: 1}",
        "-midi2-size: {ump-words: 1}\n    -midi2-bogus: true",
    );
    assert_contains(error, "Unknown key `-midi2-bogus`");
}

#[test]
fn only_ump_names_the_specification() {
    let error = error_with(
        "utility",
        "  -midi2-dispatch: [status]",
        "  -midi2-spec: {document: M2-104-UM, version: 1.1.2, date: '2023-10-27'}\n  -midi2-dispatch: [status]",
    );
    assert_contains(error, "`-midi2-spec` belongs in `ump.ksy` alone");
}

#[test]
fn ump_names_the_specification() {
    let error = error_with(
        "ump",
        "  -midi2-spec: {document: M2-104-UM, version: 1.1.2, date: '2023-10-27'}\n",
        "",
    );
    assert_contains(error, "Missing key `-midi2-spec`");
}

#[test]
fn the_specification_has_a_version() {
    let error = error_with("ump", "version: 1.1.2, ", "");
    assert_contains(error, "Missing key `version`");
}

#[test]
fn cases_match_dispatch_constants() {
    let error = error_with(
        "utility",
        "        0b0001: clock\n",
        "        0b0111: clock\n",
    );
    assert_contains(
        error,
        "Case 0x7 for `clock`, but its dispatch fields make 0x1",
    );
}

#[test]
fn every_message_has_a_case() {
    let error = error_with("utility", "        0b0001: clock\n", "");
    assert_contains(error, "4 cases for 5 messages");
}

#[test]
fn constants_fit_their_field() {
    let error = error_with(
        "utility",
        "{id: status, type: b4, valid: 0b0100}",
        "{id: status, type: b4, valid: 0b10100}",
    );
    assert_contains(error, "0x14 does not fit in 4 bits");
}

#[test]
fn reserved_fields_have_no_valid() {
    let error = error_with(
        "utility",
        "{id: reserved_1, type: b20}",
        "{id: reserved_1, type: b20, valid: 0}",
    );
    assert_contains(error, "reserved fields have no `valid`");
}

#[test]
fn enum_values_are_unique() {
    let error = error_with(
        "flex_data",
        "    0x4: {id: d, doc: D.}\n",
        "    0x4: {id: d, doc: D.}\n    0x04: {id: d_again, doc: D.}\n",
    );
    assert_contains(error, "Duplicate value 4");
}

#[test]
fn hidden_fields_feed_a_derived_value() {
    let error = error_with(
        "system_common",
        "        -midi2-concat: [position_msb, position_lsb]\n",
        "        -midi2-concat: [position_msb, reserved_1]\n",
    );
    assert_contains(error, "part `reserved_1`");
}

#[test]
fn derived_values_name_existing_fields() {
    let error = error_with(
        "system_common",
        "        -midi2-concat: [position_msb, position_lsb]\n",
        "        -midi2-concat: [position_msb, position_low]\n",
    );
    assert_contains(error, "No field `position_low`");
}

#[test]
fn enum_references_resolve() {
    let error = error_with(
        "flex_data",
        "enum: tonic, doc: The tonic note.}",
        "enum: tonnic, doc: The tonic note.}",
    );
    assert_contains(error, "No enum `flex_data::tonnic`");
}

#[test]
fn byte_forms_share_field_ids() {
    let error = error_with(
        "channel_voice1",
        "      - {id: reserved_0, type: b1}\n      - {id: program, type: b7}\n",
        "      - {id: reserved_0, type: b1}\n      - {id: programme, type: b7}\n",
    );
    assert_contains(
        error,
        "Field `programme` is not a field of `program_change`",
    );
}

#[test]
fn repeated_messages_name_their_format_field() {
    let error = error_with("sysex8", "    -midi2-format: status\n", "");
    assert_contains(error, "Repeated messages name their `-midi2-format` field");
}

#[test]
fn identifiers_are_snake_case() {
    let error = error_with("utility", "  clock:\n", "  Clock:\n");
    assert_contains(error, "`Clock` is not a snake_case identifier");
}

#[test]
fn errors_say_where() {
    let error = error_with(
        "utility",
        "{id: reserved_1, type: b20}",
        "{id: reserved_1, type: b19}",
    );
    assert_contains(error, "utility.ksy: types/no_op:");
}
