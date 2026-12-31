# System Exclusive 8 (8-Bit) Messages (message type 0x5).
meta:
  id: sysex8
  title: System Exclusive 8 (8-Bit) Messages
  endian: be
  bit-endian: be
  imports: [common]
doc: |
  A System Exclusive 8 message carries 8-bit payload bytes in one or more
  128-bit UMPs. It has no MIDI 1.0 byte stream form.
doc-ref: M2-104-UM §7.8
seq:
  - id: message
    type: sysex8
types:
  sysex8:
    doc: A System Exclusive 8 (8-bit) message.
    doc-ref: M2-104-UM §7.8
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: status
    seq:
      - {id: message_type, type: b4, valid: 0x5}
      - {id: group, type: b4}
      - {id: status, type: b4, enum: 'common::packet_format'}
      - id: number_of_bytes
        type: b4
        valid: {min: 1, max: 15}
        doc: |
          The number of valid bytes in this UMP, counting the stream id and
          the payload: 1 to 14. The value 0xF is only valid in an end UMP
          whose data bytes are all zero: it ends a message unexpectedly,
          when its earlier data might be incomplete (M2-104-UM §7.8.1), and
          the UMP carries no payload.
      - id: stream_id
        type: u1
        doc: Distinguishes simultaneous System Exclusive 8 messages.
      - id: data
        size: 13
        doc: The payload, then zeros after the first `number_of_bytes - 1`.
        -midi2-encoding: sysex8_payload
        -midi2-length: number_of_bytes - 1
