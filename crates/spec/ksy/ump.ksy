# A stream of Universal MIDI Packets, dispatched to the message groups.
#
# Kaitai consumers read UMP words serialized big-endian: M2-104-UM §2.1.1
# leaves byte order to transports, and this description fixes it.
meta:
  id: ump
  title: Universal MIDI Packet (UMP) stream
  endian: be
  bit-endian: be
  imports:
    - utility
    - system_common
    - channel_voice1
    - sysex7
    - channel_voice2
    - sysex8
    - flex_data
    - ump_stream
  -midi2-spec: {document: M2-104-UM, version: 1.1.2, date: '2023-10-27'}
doc: A stream of Universal MIDI Packets, as 32-bit big-endian words.
doc-ref: M2-104-UM §2.1
seq:
  - id: packets
    type: packet(_io.pos)
    repeat: eos
types:
  packet:
    doc: |
      One Universal MIDI Packet. Its message type, in the top four bits of
      its first word, sets its size and the group of messages it belongs to.
    doc-ref: M2-104-UM §2.1.4
    params:
      - id: start
        type: u8
        doc: The packet's offset in the stream, in bytes.
    seq:
      - id: message
        size: word_count * 4
        type:
          switch-on: message_type
          cases:
            'message_type::utility': utility
            'message_type::system': system_common
            'message_type::midi1_channel_voice': channel_voice1
            'message_type::sysex7': sysex7
            'message_type::midi2_channel_voice': channel_voice2
            'message_type::sysex8': sysex8
            'message_type::flex_data': flex_data
            'message_type::ump_stream': ump_stream
    instances:
      first_word:
        pos: start
        type: u4
      message_type:
        value: first_word >> 28
        enum: message_type
      word_count:
        doc: The packet's size in 32-bit words (M2-104-UM Table 4).
        value: '[1, 1, 1, 2, 2, 4, 1, 1, 2, 2, 2, 3, 3, 4, 4, 4][first_word >> 28]'
enums:
  message_type:
    0x0: utility
    0x1: system
    0x2: midi1_channel_voice
    0x3: sysex7
    0x4: midi2_channel_voice
    0x5: sysex8
    0x6: reserved_32_6
    0x7: reserved_32_7
    0x8: reserved_64_8
    0x9: reserved_64_9
    0xA: reserved_64_a
    0xB: reserved_96_b
    0xC: reserved_96_c
    0xD: flex_data
    0xE: reserved_128_e
    0xF: ump_stream
