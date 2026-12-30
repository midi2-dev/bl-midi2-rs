# Utility Messages (message type 0x0).
meta:
  id: utility
  title: Utility Messages
  endian: be
  bit-endian: be
  -midi2-spec: {document: M2-104-UM, version: 1.1.2, date: '2023-10-27'}
  -midi2-dispatch: [status]
doc: |
  Utility messages carry timing information: jitter reduction timestamps and
  delta clockstamps. They are groupless.
doc-ref: M2-104-UM §7.2
seq:
  - id: message
    type:
      switch-on: (first_word >> 20) & 0xF
      cases:
        0b0000: no_op
        0b0001: clock
        0b0010: timestamp
        0b0011: delta_clockstamp_tpq
        0b0100: delta_clockstamp
instances:
  first_word:
    pos: 0
    type: u4
types:
  no_op:
    doc: No operation.
    doc-ref: M2-104-UM §7.2.1
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x0}
      - {id: reserved_0, type: b4}
      - {id: status, type: b4, valid: 0b0000}
      - {id: reserved_1, type: b20}
  clock:
    doc: Jitter Reduction Clock. The sender's clock time.
    doc-ref: M2-104-UM §7.2.2.1
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x0}
      - {id: reserved_0, type: b4}
      - {id: status, type: b4, valid: 0b0001}
      - {id: reserved_1, type: b4}
      - id: time_data
        type: b16
        doc: The sender's clock time, in units of 1/31250 seconds.
  timestamp:
    doc: Jitter Reduction Timestamp. When the following message was sent.
    doc-ref: M2-104-UM §7.2.2.2
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x0}
      - {id: reserved_0, type: b4}
      - {id: status, type: b4, valid: 0b0010}
      - {id: reserved_1, type: b4}
      - id: time_data
        type: b16
        doc: The sender's clock time, in units of 1/31250 seconds.
  delta_clockstamp_tpq:
    doc: Delta Clockstamp Ticks Per Quarter Note (DCTPQ).
    doc-ref: M2-104-UM §7.2.3.1
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x0}
      - {id: reserved_0, type: b4}
      - {id: status, type: b4, valid: 0b0011}
      - {id: reserved_1, type: b4}
      - id: time_data
        type: b16
        doc: The number of delta clockstamp ticks per quarter note.
  delta_clockstamp:
    doc: Delta Clockstamp (DC). The ticks since the last event.
    doc-ref: M2-104-UM §7.2.3.2
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x0}
      - {id: reserved_0, type: b4}
      - {id: status, type: b4, valid: 0b0100}
      - id: time_data
        type: b20
        doc: The number of ticks since the last event.
