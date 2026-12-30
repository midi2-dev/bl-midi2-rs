# MIDI 2.0 Channel Voice Messages (message type 0x4).
meta:
  id: channel_voice2
  title: MIDI 2.0 Channel Voice Messages
  endian: be
  bit-endian: be
  -midi2-spec: {document: M2-104-UM, version: 1.1.2, date: '2023-10-27'}
  -midi2-dispatch: [status]
doc: MIDI 2.0 Channel Voice messages, with higher resolution data than MIDI 1.0.
doc-ref: M2-104-UM §7.4
seq:
  - id: message
    type:
      switch-on: (first_word >> 20) & 0xF
      cases:
        0b0000: registered_per_note_controller
        0b0001: assignable_per_note_controller
        0b0010: registered_controller
        0b0011: assignable_controller
        0b0100: relative_registered_controller
        0b0101: relative_assignable_controller
        0b0110: per_note_pitch_bend
        0b1000: note_off
        0b1001: note_on
        0b1010: key_pressure
        0b1011: control_change
        0b1100: program_change
        0b1101: channel_pressure
        0b1110: channel_pitch_bend
        0b1111: per_note_management
instances:
  first_word:
    pos: 0
    type: u4
types:
  registered_per_note_controller:
    doc: MIDI 2.0 Registered Per-Note Controller.
    doc-ref: M2-104-UM §7.4.4
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b0000}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7, doc: The note the controller applies to.}
      - {id: index, type: u1, enum: per_note_controller, -midi2-hidden: true}
      - {id: controller_data, type: u4, -midi2-hidden: true}
    instances:
      controller:
        doc: The registered per-note controller and its value.
        value: controller_data
        -midi2-union: {discriminant: index, payload: controller_data}
  assignable_per_note_controller:
    doc: MIDI 2.0 Assignable Per-Note Controller.
    doc-ref: M2-104-UM §7.4.4
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b0001}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7, doc: The note the controller applies to.}
      - {id: index, type: u1, doc: The assignable per-note controller index.}
      - {id: controller_data, type: u4}
  registered_controller:
    doc: MIDI 2.0 Registered Controller (RPN).
    doc-ref: M2-104-UM §7.4.7
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b0010}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: bank, type: b7, doc: The registered controller bank.}
      - {id: reserved_1, type: b1}
      - {id: index, type: b7, doc: The registered controller index within the bank.}
      - {id: controller_data, type: u4}
  assignable_controller:
    doc: MIDI 2.0 Assignable Controller (NRPN).
    doc-ref: M2-104-UM §7.4.7
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b0011}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: bank, type: b7, doc: The assignable controller bank.}
      - {id: reserved_1, type: b1}
      - {id: index, type: b7, doc: The assignable controller index within the bank.}
      - {id: controller_data, type: u4}
  relative_registered_controller:
    doc: MIDI 2.0 Relative Registered Controller (RPN). Its data is a signed change to the current value.
    doc-ref: M2-104-UM §7.4.8
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b0100}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: bank, type: b7, doc: The registered controller bank.}
      - {id: reserved_1, type: b1}
      - {id: index, type: b7, doc: The registered controller index within the bank.}
      - {id: controller_data, type: u4}
  relative_assignable_controller:
    doc: MIDI 2.0 Relative Assignable Controller (NRPN). Its data is a signed change to the current value.
    doc-ref: M2-104-UM §7.4.8
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b0101}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: bank, type: b7, doc: The assignable controller bank.}
      - {id: reserved_1, type: b1}
      - {id: index, type: b7, doc: The assignable controller index within the bank.}
      - {id: controller_data, type: u4}
  per_note_pitch_bend:
    doc: MIDI 2.0 Per-Note Pitch Bend.
    doc-ref: M2-104-UM §7.4.12
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b0110}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7, doc: The note to bend.}
      - {id: reserved_1, type: b8}
      - {id: pitch_bend_data, type: u4, doc: The pitch bend centred on 0x8000_0000.}
  note_off:
    doc: MIDI 2.0 Note Off.
    doc-ref: M2-104-UM §7.4.1
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1000}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7, doc: The note to stop.}
      - {id: attribute_type, type: u1, enum: note_attribute_type, -midi2-hidden: true}
      - {id: velocity, type: u2, doc: How quickly the note was released.}
      - {id: attribute_data, type: u2, -midi2-hidden: true}
    instances:
      attribute:
        doc: Extra data for the note, chosen by the attribute type.
        value: attribute_data
        -midi2-union: {discriminant: attribute_type, payload: attribute_data, absent: none}
  note_on:
    doc: MIDI 2.0 Note On.
    doc-ref: M2-104-UM §7.4.2
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1001}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7, doc: The note to start.}
      - {id: attribute_type, type: u1, enum: note_attribute_type, -midi2-hidden: true}
      - {id: velocity, type: u2, doc: How hard the note was struck.}
      - {id: attribute_data, type: u2, -midi2-hidden: true}
    instances:
      attribute:
        doc: Extra data for the note, chosen by the attribute type.
        value: attribute_data
        -midi2-union: {discriminant: attribute_type, payload: attribute_data, absent: none}
  key_pressure:
    doc: MIDI 2.0 Poly Pressure (polyphonic aftertouch).
    doc-ref: M2-104-UM §7.4.3
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1010}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7, doc: The note the pressure applies to.}
      - {id: reserved_1, type: b8}
      - {id: key_pressure_data, type: u4, doc: The pressure on the key.}
  control_change:
    doc: MIDI 2.0 Control Change.
    doc-ref: M2-104-UM §7.4.6
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1011}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: control, type: b7, doc: The controller number.}
      - {id: reserved_1, type: b8}
      - {id: control_change_data, type: u4, doc: The controller value.}
  program_change:
    doc: MIDI 2.0 Program Change.
    doc-ref: M2-104-UM §7.4.9
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1100}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b15}
      - {id: bank_valid, type: b1, doc: Whether the message selects a bank., -midi2-hidden: true}
      - {id: reserved_1, type: b1}
      - {id: program, type: b7, doc: The program to select.}
      - {id: reserved_2, type: b8}
      - {id: reserved_3, type: b1}
      - {id: bank_msb, type: b7, -midi2-hidden: true}
      - {id: reserved_4, type: b1}
      - {id: bank_lsb, type: b7, -midi2-hidden: true}
    instances:
      bank:
        doc: The bank to select the program from, if any.
        value: (bank_msb << 7) | bank_lsb
        if: bank_valid
        -midi2-concat: [bank_msb, bank_lsb]
        -midi2-optional: {selector: bank_valid, present: 1, absent: 0}
  channel_pressure:
    doc: MIDI 2.0 Channel Pressure (channel aftertouch).
    doc-ref: M2-104-UM §7.4.10
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1101}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b16}
      - {id: channel_pressure_data, type: u4, doc: The pressure on the channel.}
  channel_pitch_bend:
    doc: MIDI 2.0 Pitch Bend.
    doc-ref: M2-104-UM §7.4.11
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1110}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b16}
      - {id: pitch_bend_data, type: u4, doc: The pitch bend centred on 0x8000_0000.}
  per_note_management:
    doc: MIDI 2.0 Per-Note Management.
    doc-ref: M2-104-UM §7.4.5
    -midi2-size: {ump-words: 2}
    seq:
      - {id: message_type, type: b4, valid: 0x4}
      - {id: group, type: b4}
      - {id: status, type: b4, valid: 0b1111}
      - {id: channel, type: b4}
      - {id: reserved_0, type: b1}
      - {id: note_number, type: b7, doc: The note to manage.}
      - {id: reserved_1, type: b6}
      - {id: detach, type: b1, doc: Detach the per-note controllers from previously received notes.}
      - {id: reset, type: b1, doc: Reset the per-note controllers to their defaults.}
      - {id: reserved_2, type: u4}
enums:
  note_attribute_type:
    0x00:
      id: none
      doc: No attribute data.
    0x01:
      id: manufacturer_specific
      doc: Manufacturer specific attribute data.
    0x02:
      id: profile_specific
      doc: Profile specific attribute data.
    0x03:
      id: pitch_7_9
      doc: The note's pitch, as a 7.9 fixed point note number.
      doc-ref: M2-104-UM §7.4.15.3
      -midi2-payload: {fixed: {int: 7, frac: 9}}
  per_note_controller:
    1: {id: modulation, doc: Modulation.}
    2: {id: breath, doc: Breath.}
    3:
      id: pitch_7_25
      doc: The note's pitch, as a 7.25 fixed point note number.
      doc-ref: M2-104-UM §7.4.15.2
      -midi2-payload: {fixed: {int: 7, frac: 25}}
    7: {id: volume, doc: Volume.}
    8: {id: balance, doc: Balance.}
    10: {id: pan, doc: Pan.}
    11: {id: expression, doc: Expression.}
    70: {id: sound_controller_1, doc: Sound Controller 1 (default Sound Variation).}
    71: {id: sound_controller_2, doc: Sound Controller 2 (default Timbre/Harmonic Intensity).}
    72: {id: sound_controller_3, doc: Sound Controller 3 (default Release Time).}
    73: {id: sound_controller_4, doc: Sound Controller 4 (default Attack Time).}
    74: {id: sound_controller_5, doc: Sound Controller 5 (default Brightness).}
    75: {id: sound_controller_6, doc: Sound Controller 6 (default Decay Time).}
    76: {id: sound_controller_7, doc: Sound Controller 7 (default Vibrato Rate).}
    77: {id: sound_controller_8, doc: Sound Controller 8 (default Vibrato Depth).}
    78: {id: sound_controller_9, doc: Sound Controller 9 (default Vibrato Delay).}
    79: {id: sound_controller_10, doc: Sound Controller 10.}
    91: {id: effect_1_depth, doc: Effects 1 Depth (default Reverb Send Level).}
    92: {id: effect_2_depth, doc: Effects 2 Depth.}
    93: {id: effect_3_depth, doc: Effects 3 Depth (default Chorus Send Level).}
    94: {id: effect_4_depth, doc: Effects 4 Depth.}
    95: {id: effect_5_depth, doc: Effects 5 Depth.}
