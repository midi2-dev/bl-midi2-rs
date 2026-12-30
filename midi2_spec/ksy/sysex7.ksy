# System Exclusive (7-Bit) Messages (message type 0x3).
meta:
  id: sysex7
  title: System Exclusive (7-Bit) Messages
  endian: be
  bit-endian: be
  imports: [common]
  -midi2-spec: {document: M2-104-UM, version: 1.1.2, date: '2023-10-27'}
doc: |
  A System Exclusive message carries the same payload as a MIDI 1.0 System
  Exclusive message, without the 0xF0 and 0xF7 bracketing bytes, in one or
  more 64-bit UMPs.
doc-ref: M2-104-UM §7.7
seq:
  - id: message
    type: sysex7
types:
  sysex7:
    doc: A System Exclusive (7-bit) message.
    doc-ref: M2-104-UM §7.7
    -midi2-size: {ump-words: 2, repeated: true}
    -midi2-format: status
    seq:
      - {id: message_type, type: b4, valid: 0x3}
      - {id: group, type: b4}
      - {id: status, type: b4, enum: 'common::packet_format'}
      - id: number_of_bytes
        type: b4
        valid: {max: 6}
        doc: The number of valid payload bytes in this UMP.
      - id: data
        size: 6
        doc: |
          The payload: 7-bit bytes, then zeros after the first
          `number_of_bytes`.
        -midi2-encoding: sysex7_payload
        -midi2-length: number_of_bytes
  sysex7_bytes:
    doc: |
      The MIDI 1.0 byte stream form: 0xF0, the 7-bit payload bytes, then 0xF7.
    -midi2-bytes-of: sysex7
    -midi2-size: {min-bytes: 2}
    seq:
      - {id: start, type: u1, valid: 0xF0}
      - id: data
        terminator: 0xF7
        -midi2-encoding: sysex7_payload
