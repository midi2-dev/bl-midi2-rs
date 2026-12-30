# Flex Data Messages (message type 0xD).
meta:
  id: flex_data
  title: Flex Data Messages
  endian: be
  bit-endian: be
  imports: [common]
  -midi2-spec: {document: M2-104-UM, version: 1.1.2, date: '2023-10-27'}
  -midi2-dispatch: [status_bank, status]
doc: |
  Flex Data messages carry performance and metadata: tempo, time and key
  signatures, chord names and text. Each is addressed to a channel or a
  whole group, and is one or more 128-bit UMPs.
doc-ref: M2-104-UM §7.5
seq:
  - id: message
    type:
      switch-on: first_word & 0xFFFF
      cases:
        0x00_00: set_tempo
        0x00_01: set_time_signature
        0x00_02: set_metronome
        0x00_05: set_key_signature
        0x00_06: set_chord_name
        0x01_00: unknown_metadata_text
        0x01_01: project_name
        0x01_02: composition_name
        0x01_03: midi_clip_name
        0x01_04: copyright_notice
        0x01_05: composer_name
        0x01_06: lyricist_name
        0x01_07: arranger_name
        0x01_08: publisher_name
        0x01_09: primary_performer_name
        0x01_0A: accompanying_performer_name
        0x01_0B: recording_date
        0x01_0C: recording_location
        0x02_00: unknown_performance_text
        0x02_01: lyrics
        0x02_02: lyrics_language
        0x02_03: ruby
        0x02_04: ruby_language
instances:
  first_word:
    pos: 0
    type: u4
types:
  set_tempo:
    doc: Set Tempo.
    doc-ref: M2-104-UM §7.5.3
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: address, type: b2, enum: address, valid: 'address::group'}
      - {id: reserved_channel, type: b4}
      - {id: status_bank, type: u1, valid: 0x00}
      - {id: status, type: u1, valid: 0x00}
      - id: number_of_10_nanosecond_units_per_quarter_note
        type: u4
        doc: The tempo, in 10 nanosecond units per quarter note.
      - {id: reserved_0, type: u4}
      - {id: reserved_1, type: u4}
  set_time_signature:
    doc: Set Time Signature.
    doc-ref: M2-104-UM §7.5.4
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: address, type: b2, enum: address, valid: 'address::group'}
      - {id: reserved_channel, type: b4}
      - {id: status_bank, type: u1, valid: 0x00}
      - {id: status, type: u1, valid: 0x01}
      - {id: numerator, type: u1, doc: The number of beats in a bar.}
      - {id: denominator, type: u1, doc: The beat's note value as a negative power of 2.}
      - {id: number_of_32nd_notes, type: u1, doc: The number of 1/32 notes in a quarter note.}
      - {id: reserved_0, type: u1}
      - {id: reserved_1, type: u4}
      - {id: reserved_2, type: u4}
  set_metronome:
    doc: Set Metronome.
    doc-ref: M2-104-UM §7.5.5
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: address, type: b2, enum: address, valid: 'address::group'}
      - {id: reserved_channel, type: b4}
      - {id: status_bank, type: u1, valid: 0x00}
      - {id: status, type: u1, valid: 0x02}
      - {id: number_of_clocks_per_primary_click, type: u1, doc: The number of MIDI clocks per primary click.}
      - {id: bar_accent1, type: u1, doc: The number of primary clicks in the first part of the bar.}
      - {id: bar_accent2, type: u1, doc: The number of primary clicks in the second part of the bar.}
      - {id: bar_accent3, type: u1, doc: The number of primary clicks in the third part of the bar.}
      - {id: number_of_subdivision_clicks1, type: u1, doc: The first number of subdivision clicks per primary click.}
      - {id: number_of_subdivision_clicks2, type: u1, doc: The second number of subdivision clicks per primary click.}
      - {id: reserved_0, type: u2}
      - {id: reserved_1, type: u4}
  set_key_signature:
    doc: Set Key Signature.
    doc-ref: M2-104-UM §7.5.7
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x00}
      - {id: status, type: u1, valid: 0x05}
      - id: sharps_flats
        type: b4
        doc: |
          A 4-bit two's complement number: positive values are the number of
          sharps, negative values the number of flats. -8 (0x8) means a
          non-standard key.
        -midi2-signed: true
      - {id: tonic, type: b4, enum: tonic, doc: The tonic note.}
      - {id: reserved_0, type: b24}
      - {id: reserved_1, type: u4}
      - {id: reserved_2, type: u4}
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  set_chord_name:
    doc: Set Chord Name.
    doc-ref: M2-104-UM §7.5.8
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x00}
      - {id: status, type: u1, valid: 0x06}
      - {id: tonic_sharps_flats, type: b4, enum: sharps_flats, doc: The sharps or flats applied to the tonic.}
      - {id: tonic, type: b4, enum: tonic, doc: The chord tonic note.}
      - {id: chord_type, type: u1, enum: chord_type, doc: The chord type.}
      - {id: chord_alteration1_type, type: b4, enum: alteration_type, -midi2-hidden: true}
      - {id: chord_alteration1_degree, type: b4, -midi2-hidden: true}
      - {id: chord_alteration2_type, type: b4, enum: alteration_type, -midi2-hidden: true}
      - {id: chord_alteration2_degree, type: b4, -midi2-hidden: true}
      - {id: chord_alteration3_type, type: b4, enum: alteration_type, -midi2-hidden: true}
      - {id: chord_alteration3_degree, type: b4, -midi2-hidden: true}
      - {id: chord_alteration4_type, type: b4, enum: alteration_type, -midi2-hidden: true}
      - {id: chord_alteration4_degree, type: b4, -midi2-hidden: true}
      - {id: reserved_0, type: u2}
      - {id: bass_sharps_flats, type: b4, enum: bass_sharps_flats, doc: The sharps or flats applied to the bass note.}
      - {id: bass_note, type: b4, enum: tonic, doc: The bass note. 0x0 when the bass note is the chord tonic.}
      - {id: bass_chord_type, type: u1, enum: chord_type, doc: The bass chord type.}
      - {id: bass_alteration1_type, type: b4, enum: alteration_type, -midi2-hidden: true}
      - {id: bass_alteration1_degree, type: b4, -midi2-hidden: true}
      - {id: bass_alteration2_type, type: b4, enum: alteration_type, -midi2-hidden: true}
      - {id: bass_alteration2_degree, type: b4, -midi2-hidden: true}
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
      chord_alteration1:
        doc: Alteration 1 of the chord, if any.
        value: chord_alteration1_degree
        -midi2-union: {discriminant: chord_alteration1_type, payload: chord_alteration1_degree, absent: none}
      chord_alteration2:
        doc: Alteration 2 of the chord, if any.
        value: chord_alteration2_degree
        -midi2-union: {discriminant: chord_alteration2_type, payload: chord_alteration2_degree, absent: none}
      chord_alteration3:
        doc: Alteration 3 of the chord, if any.
        value: chord_alteration3_degree
        -midi2-union: {discriminant: chord_alteration3_type, payload: chord_alteration3_degree, absent: none}
      chord_alteration4:
        doc: Alteration 4 of the chord, if any.
        value: chord_alteration4_degree
        -midi2-union: {discriminant: chord_alteration4_type, payload: chord_alteration4_degree, absent: none}
      bass_alteration1:
        doc: Alteration 1 of the bass chord, if any.
        value: bass_alteration1_degree
        -midi2-union: {discriminant: bass_alteration1_type, payload: bass_alteration1_degree, absent: none}
      bass_alteration2:
        doc: Alteration 2 of the bass chord, if any.
        value: bass_alteration2_degree
        -midi2-union: {discriminant: bass_alteration2_type, payload: bass_alteration2_degree, absent: none}
  unknown_metadata_text:
    doc: Unknown Metadata Text.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x00}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  project_name:
    doc: Project Name.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x01}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  composition_name:
    doc: Composition (Song) Name.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x02}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  midi_clip_name:
    doc: MIDI Clip Name.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x03}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  copyright_notice:
    doc: Copyright Notice.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x04}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  composer_name:
    doc: Composer Name.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x05}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  lyricist_name:
    doc: Lyricist Name.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x06}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  arranger_name:
    doc: Arranger Name.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x07}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  publisher_name:
    doc: Publisher Name.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x08}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  primary_performer_name:
    doc: Primary Performer Name.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x09}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  accompanying_performer_name:
    doc: Accompanying Performer Name.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x0A}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  recording_date:
    doc: Recording or Concert Date.
    doc-ref: M2-104-UM §7.5.9.2
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x0B}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  recording_location:
    doc: Recording or Concert Location.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x01}
      - {id: status, type: u1, valid: 0x0C}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  unknown_performance_text:
    doc: Unknown Performance Text.
    doc-ref: M2-104-UM §7.5.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x02}
      - {id: status, type: u1, valid: 0x00}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  lyrics:
    doc: Lyrics.
    doc-ref: M2-104-UM §7.5.10
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x02}
      - {id: status, type: u1, valid: 0x01}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  lyrics_language:
    doc: Lyrics Language. A BCP 47 language identifier.
    doc-ref: M2-104-UM §7.5.11
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x02}
      - {id: status, type: u1, valid: 0x02}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  ruby:
    doc: Ruby.
    doc-ref: M2-104-UM §7.5.12
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x02}
      - {id: status, type: u1, valid: 0x03}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
  ruby_language:
    doc: Ruby Language. A BCP 47 language identifier.
    doc-ref: M2-104-UM §7.5.13
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xD}
      - {id: group, type: b4}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: address, type: b2, enum: address, -midi2-hidden: true}
      - {id: channel, type: b4, -midi2-hidden: true}
      - {id: status_bank, type: u1, valid: 0x02}
      - {id: status, type: u1, valid: 0x04}
      - id: text
        type: str
        size: 12
        encoding: UTF-8
        pad-right: 0
        doc: UTF-8 text without a byte order mark. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
    instances:
      optional_channel:
        doc: The channel the message applies to, or none if it applies to the whole group.
        value: channel
        -midi2-optional: {selector: address, present: 'address::channel', absent: 'address::group'}
enums:
  address:
    0x0:
      id: channel
      doc: The message applies to the channel in the channel field.
    0x1:
      id: group
      doc: The message applies to the whole group. The channel field is zero.
  tonic:
    0x0:
      id: non_standard
      doc: A non-standard note, or, for a bass note, the chord tonic.
    0x1: {id: a, doc: A.}
    0x2: {id: b, doc: B.}
    0x3:
      id: c
      doc: C.
      -midi2-default: true
    0x4: {id: d, doc: D.}
    0x5: {id: e, doc: E.}
    0x6: {id: f, doc: F.}
    0x7: {id: g, doc: G.}
  sharps_flats:
    0x2: {id: double_sharp, doc: Double sharp.}
    0x1: {id: sharp, doc: Sharp.}
    0x0:
      id: natural
      doc: Natural.
      -midi2-default: true
    0xF: {id: flat, doc: Flat.}
    0xE: {id: double_flat, doc: Double flat.}
  bass_sharps_flats:
    0x2: {id: double_sharp, doc: Double sharp.}
    0x1: {id: sharp, doc: Sharp.}
    0x0:
      id: natural
      doc: Natural.
      -midi2-default: true
    0xF: {id: flat, doc: Flat.}
    0xE: {id: double_flat, doc: Double flat.}
    0x8:
      id: same_as_chord_tonic
      doc: The bass note is the chord tonic. The bass note field is then 0x0.
      doc-ref: M2-104-UM Table 15
  chord_type:
    0x00:
      id: clear_chord
      doc: No chord. Clears any previously declared chord.
      -midi2-default: true
    0x01: {id: major, doc: Major.}
    0x02: {id: major_6th, doc: 6.}
    0x03: {id: major_7th, doc: Major 7.}
    0x04: {id: major_9th, doc: Major 9.}
    0x05: {id: major_11th, doc: Major 11.}
    0x06: {id: major_13th, doc: Major 13.}
    0x07: {id: minor, doc: Minor.}
    0x08: {id: minor_6th, doc: Minor 6.}
    0x09: {id: minor_7th, doc: Minor 7.}
    0x0A: {id: minor_9th, doc: Minor 9.}
    0x0B: {id: minor_11th, doc: Minor 11.}
    0x0C: {id: minor_13th, doc: Minor 13.}
    0x0D: {id: dominant, doc: Dominant 7.}
    0x0E: {id: dominant_9th, doc: Dominant 9.}
    0x0F: {id: dominant_11th, doc: Dominant 11.}
    0x10: {id: dominant_13th, doc: Dominant 13.}
    0x11: {id: augmented, doc: Augmented.}
    0x12: {id: augmented_7th, doc: Augmented 7.}
    0x13: {id: diminished, doc: Diminished.}
    0x14: {id: diminished_7th, doc: Diminished 7.}
    0x15: {id: half_diminished, doc: Half diminished.}
    0x16: {id: major_minor, doc: Major minor.}
    0x17: {id: pedal, doc: Pedal.}
    0x18: {id: power, doc: Power.}
    0x19: {id: suspended_2nd, doc: Suspended 2nd.}
    0x1A: {id: suspended_4th, doc: Suspended 4th.}
    0x1B: {id: seventh_suspended_4th, doc: 7 suspended 4th.}
  alteration_type:
    0x0: {id: none, doc: No alteration.}
    0x1: {id: add_degree, doc: Add the degree.}
    0x2: {id: subtract_degree, doc: Subtract the degree.}
    0x3: {id: raise_degree, doc: 'Raise the degree, adding it if needed.'}
    0x4: {id: lower_degree, doc: 'Lower the degree, adding it if needed.'}
