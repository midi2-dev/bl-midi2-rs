# System Common and System Real Time Messages (message type 0x1).
#
# Each message also has a MIDI 1.0 byte stream form (`*_bytes`), linked to
# its UMP form by `-midi2-bytes-of`. The byte forms are not reachable from
# the UMP stream.
meta:
  id: system_common
  title: System Common and System Real Time Messages
  endian: be
  bit-endian: be
  -midi2-spec: {document: M2-104-UM, version: 1.1.2, date: '2023-10-27'}
  -midi2-dispatch: [status]
doc: |
  System Common and System Real Time messages carry the same data as their
  MIDI 1.0 equivalents, one message per UMP.
doc-ref: M2-104-UM §7.6
seq:
  - id: message
    type:
      switch-on: (first_word >> 16) & 0xFF
      cases:
        0xF1: time_code
        0xF2: song_position_pointer
        0xF3: song_select
        0xF6: tune_request
        0xF8: timing_clock
        0xFA: start
        0xFB: continue
        0xFC: stop
        0xFE: active_sensing
        0xFF: reset
instances:
  first_word:
    pos: 0
    type: u4
types:
  time_code:
    doc: MIDI Time Code quarter frame.
    doc-ref: M2-104-UM §7.6
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x1}
      - {id: group, type: b4}
      - {id: status, type: b8, valid: 0xF1}
      - {id: reserved_0, type: b1}
      - id: time_code
        type: b7
        doc: The quarter frame's message type (3 bits) and value (4 bits).
      - {id: reserved_1, type: b8}
  time_code_bytes:
    -midi2-bytes-of: time_code
    -midi2-size: {bytes: 2}
    seq:
      - {id: status, type: u1, valid: 0xF1}
      - {id: reserved_0, type: b1}
      - {id: time_code, type: b7}
  song_position_pointer:
    doc: Song Position Pointer. The number of MIDI beats since the song start.
    doc-ref: M2-104-UM §7.6
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x1}
      - {id: group, type: b4}
      - {id: status, type: b8, valid: 0xF2}
      - {id: reserved_0, type: b1}
      - {id: position_lsb, type: b7, -midi2-hidden: true}
      - {id: reserved_1, type: b1}
      - {id: position_msb, type: b7, -midi2-hidden: true}
    instances:
      position:
        doc: The number of MIDI beats (sixteenth notes) since the song start.
        value: (position_msb << 7) | position_lsb
        -midi2-concat: [position_msb, position_lsb]
  song_position_pointer_bytes:
    -midi2-bytes-of: song_position_pointer
    -midi2-size: {bytes: 3}
    seq:
      - {id: status, type: u1, valid: 0xF2}
      - {id: reserved_0, type: b1}
      - {id: position_lsb, type: b7}
      - {id: reserved_1, type: b1}
      - {id: position_msb, type: b7}
  song_select:
    doc: Song Select.
    doc-ref: M2-104-UM §7.6
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x1}
      - {id: group, type: b4}
      - {id: status, type: b8, valid: 0xF3}
      - {id: reserved_0, type: b1}
      - {id: song, type: b7, doc: The song or sequence to play.}
      - {id: reserved_1, type: b8}
  song_select_bytes:
    -midi2-bytes-of: song_select
    -midi2-size: {bytes: 2}
    seq:
      - {id: status, type: u1, valid: 0xF3}
      - {id: reserved_0, type: b1}
      - {id: song, type: b7}
  tune_request:
    doc: Tune Request.
    doc-ref: M2-104-UM §7.6
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x1}
      - {id: group, type: b4}
      - {id: status, type: b8, valid: 0xF6}
      - {id: reserved_0, type: b16}
  tune_request_bytes:
    -midi2-bytes-of: tune_request
    -midi2-size: {bytes: 1}
    seq:
      - {id: status, type: u1, valid: 0xF6}
  timing_clock:
    doc: Timing Clock. Sent 24 times per quarter note.
    doc-ref: M2-104-UM §7.6
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x1}
      - {id: group, type: b4}
      - {id: status, type: b8, valid: 0xF8}
      - {id: reserved_0, type: b16}
  timing_clock_bytes:
    -midi2-bytes-of: timing_clock
    -midi2-size: {bytes: 1}
    seq:
      - {id: status, type: u1, valid: 0xF8}
  start:
    doc: Start the current sequence from its beginning.
    doc-ref: M2-104-UM §7.6
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x1}
      - {id: group, type: b4}
      - {id: status, type: b8, valid: 0xFA}
      - {id: reserved_0, type: b16}
  start_bytes:
    -midi2-bytes-of: start
    -midi2-size: {bytes: 1}
    seq:
      - {id: status, type: u1, valid: 0xFA}
  continue:
    doc: Continue the current sequence from where it stopped.
    doc-ref: M2-104-UM §7.6
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x1}
      - {id: group, type: b4}
      - {id: status, type: b8, valid: 0xFB}
      - {id: reserved_0, type: b16}
  continue_bytes:
    -midi2-bytes-of: continue
    -midi2-size: {bytes: 1}
    seq:
      - {id: status, type: u1, valid: 0xFB}
  stop:
    doc: Stop the current sequence.
    doc-ref: M2-104-UM §7.6
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x1}
      - {id: group, type: b4}
      - {id: status, type: b8, valid: 0xFC}
      - {id: reserved_0, type: b16}
  stop_bytes:
    -midi2-bytes-of: stop
    -midi2-size: {bytes: 1}
    seq:
      - {id: status, type: u1, valid: 0xFC}
  active_sensing:
    doc: Active Sensing.
    doc-ref: M2-104-UM §7.6
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x1}
      - {id: group, type: b4}
      - {id: status, type: b8, valid: 0xFE}
      - {id: reserved_0, type: b16}
  active_sensing_bytes:
    -midi2-bytes-of: active_sensing
    -midi2-size: {bytes: 1}
    seq:
      - {id: status, type: u1, valid: 0xFE}
  reset:
    doc: System Reset.
    doc-ref: M2-104-UM §7.6
    -midi2-size: {ump-words: 1}
    seq:
      - {id: message_type, type: b4, valid: 0x1}
      - {id: group, type: b4}
      - {id: status, type: b8, valid: 0xFF}
      - {id: reserved_0, type: b16}
  reset_bytes:
    -midi2-bytes-of: reset
    -midi2-size: {bytes: 1}
    seq:
      - {id: status, type: u1, valid: 0xFF}
