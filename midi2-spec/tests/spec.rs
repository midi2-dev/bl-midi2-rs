use midi2_spec::{load, model::Size};

#[test]
fn loads_and_validates() {
    let spec = load().unwrap();
    assert_eq!(spec.groups.len(), 8);
}

#[test]
fn every_message_has_a_doc_ref() {
    let spec = load().unwrap();
    for group in &spec.groups {
        for message in &group.messages {
            assert!(message.doc_ref.is_some(), "{} has no doc-ref", message.id);
        }
    }
}

#[test]
fn note_on_positions() {
    let spec = load().unwrap();
    let note_on = spec
        .group("channel_voice2")
        .unwrap()
        .messages
        .iter()
        .find(|m| m.id == "note_on")
        .unwrap();
    assert_eq!(note_on.size, Size::Fixed { ump_words: 2 });
    let velocity = note_on.field("velocity").unwrap();
    assert_eq!(velocity.word(), 1);
    assert_eq!(velocity.msb(), 31);
    assert_eq!(velocity.lsb(), 16);
}
