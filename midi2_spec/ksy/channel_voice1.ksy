# MIDI 1.0 Channel Voice Messages (message type 0x2).
#
# Each message also has a MIDI 1.0 byte stream form (`*_bytes`), linked to
# its UMP form by `-midi2-bytes-of`. The byte forms are not reachable from
# the UMP stream.
meta:
  id: channel_voice1
  title: MIDI 1.0 Channel Voice Messages
  endian: be
  bit-endian: be
  -midi2-spec: {document: M2-104-UM, version: 1.1.2, date: '2023-10-27'}
  -midi2-dispatch: [status]
doc: |
  MIDI 1.0 Channel Voice messages in a UMP. They carry the same data as the
  MIDI 1.0 byte stream messages.
doc-ref: M2-104-UM §7.3
seq:
  - id: message
    type:
      switch-on: (first_word >> 20) & 0xF
      cases:
        0b1000: note_off
        0b1001: note_on
        0b1010: key_pressure
        0b1011: control_change
        0b1100: program_change
        0b1101: channel_pressure
        0b1110: pitch_bend
instances:
  first_word:
    pos: 0
    type: u4
types:
  note_off:
    doc: MIDI 1.0 Note Off.
    doc-ref: M2-104-UM §7.3.1
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x2}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1000}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7, doc: The note to stop.}
      - {id: reserved_1, type: b1}
      - {id: velocity, type: b7, doc: How quickly the note was released.}
  note_off_bytes:
    -midi2-bytes-of: note_off
    -midi2-size: {bytes: 3}
    seq:
      - {id: status, type: b4, valid: 0b1000}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7}
      - {id: reserved_1, type: b1}
      - {id: velocity, type: b7}
  note_on:
    doc: MIDI 1.0 Note On.
    doc-ref: M2-104-UM §7.3.2
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x2}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1001}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7, doc: The note to start.}
      - {id: reserved_1, type: b1}
      - {id: velocity, type: b7, doc: How hard the note was struck. A velocity of 0 means note off.}
  note_on_bytes:
    -midi2-bytes-of: note_on
    -midi2-size: {bytes: 3}
    seq:
      - {id: status, type: b4, valid: 0b1001}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7}
      - {id: reserved_1, type: b1}
      - {id: velocity, type: b7}
  key_pressure:
    doc: MIDI 1.0 Poly Pressure (polyphonic aftertouch).
    doc-ref: M2-104-UM §7.3.3
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x2}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1010}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7, doc: The note the pressure applies to.}
      - {id: reserved_1, type: b1}
      - {id: pressure, type: b7, doc: The pressure on the key.}
  key_pressure_bytes:
    -midi2-bytes-of: key_pressure
    -midi2-size: {bytes: 3}
    seq:
      - {id: status, type: b4, valid: 0b1010}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7}
      - {id: reserved_1, type: b1}
      - {id: pressure, type: b7}
  control_change:
    doc: MIDI 1.0 Control Change.
    doc-ref: M2-104-UM §7.3.4
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x2}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1011}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: control, type: b7, doc: The controller number.}
      - {id: reserved_1, type: b1}
      - {id: control_data, type: b7, doc: The controller value.}
  control_change_bytes:
    -midi2-bytes-of: control_change
    -midi2-size: {bytes: 3}
    seq:
      - {id: status, type: b4, valid: 0b1011}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: control, type: b7}
      - {id: reserved_1, type: b1}
      - {id: control_data, type: b7}
  program_change:
    doc: MIDI 1.0 Program Change.
    doc-ref: M2-104-UM §7.3.5
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x2}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1100}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: program, type: b7, doc: The program to select.}
      - {id: reserved_1, type: b8}
  program_change_bytes:
    -midi2-bytes-of: program_change
    -midi2-size: {bytes: 2}
    seq:
      - {id: status, type: b4, valid: 0b1100}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: program, type: b7}
  channel_pressure:
    doc: MIDI 1.0 Channel Pressure (channel aftertouch).
    doc-ref: M2-104-UM §7.3.6
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x2}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1101}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: pressure, type: b7, doc: The pressure on the channel.}
      - {id: reserved_1, type: b8}
  channel_pressure_bytes:
    -midi2-bytes-of: channel_pressure
    -midi2-size: {bytes: 2}
    seq:
      - {id: status, type: b4, valid: 0b1101}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: pressure, type: b7}
  pitch_bend:
    doc: MIDI 1.0 Pitch Bend.
    doc-ref: M2-104-UM §7.3.7
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x2}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1110}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: bend_lsb, type: b7, -midi2-hidden: true}
      - {id: reserved_1, type: b1}
      - {id: bend_msb, type: b7, -midi2-hidden: true}
    instances:
      bend:
        doc: The pitch bend, centred on 0x2000.
        value: (bend_msb << 7) | bend_lsb
        -midi2-concat: [bend_msb, bend_lsb]
  pitch_bend_bytes:
    -midi2-bytes-of: pitch_bend
    -midi2-size: {bytes: 3}
    seq:
      - {id: status, type: b4, valid: 0b1110}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: bend_lsb, type: b7}
      - {id: reserved_1, type: b1}
      - {id: bend_msb, type: b7}
