# UMP Stream Messages (message type 0xF).
meta:
  id: ump_stream
  title: UMP Stream Messages
  endian: be
  bit-endian: be
  imports: [common]
  -midi2-spec: {document: M2-104-UM, version: 1.1.2, date: '2023-10-27'}
  -midi2-dispatch: [status]
doc: |
  UMP Stream messages discover and configure UMP endpoints and their
  function blocks. They are groupless, and each is one or more 128-bit UMPs.
doc-ref: M2-104-UM §7.1
seq:
  - id: message
    type:
      switch-on: (first_word >> 16) & 0x3FF
      cases:
        0x000: endpoint_discovery
        0x001: endpoint_info
        0x002: device_identity
        0x003: endpoint_name
        0x004: product_instance_id
        0x005: stream_configuration_request
        0x006: stream_configuration_notification
        0x010: function_block_discovery
        0x011: function_block_info
        0x012: function_block_name
        0x020: start_of_clip
        0x021: end_of_clip
instances:
  first_word:
    pos: 0
    type: u4
types:
  endpoint_discovery:
    doc: Endpoint Discovery. Asks an endpoint to describe itself.
    doc-ref: M2-104-UM §7.1.1
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: status, type: b10, valid: 0x000}
      - {id: ump_version_major, type: u1, doc: The major version of UMP the endpoint supports.}
      - {id: ump_version_minor, type: u1, doc: The minor version of UMP the endpoint supports.}
      - {id: reserved_0, type: b24}
      - {id: reserved_1, type: b3}
      - {id: request_stream_configuration, type: b1, doc: Request a Stream Configuration Notification.}
      - {id: request_product_instance_id, type: b1, doc: Request a Product Instance Id Notification.}
      - {id: request_endpoint_name, type: b1, doc: Request an Endpoint Name Notification.}
      - {id: request_device_identity, type: b1, doc: Request a Device Identity Notification.}
      - {id: request_endpoint_info, type: b1, doc: Request an Endpoint Info Notification.}
      - {id: reserved_2, type: u4}
      - {id: reserved_3, type: u4}
  endpoint_info:
    doc: Endpoint Info Notification.
    doc-ref: M2-104-UM §7.1.2
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: status, type: b10, valid: 0x001}
      - {id: ump_version_major, type: u1, doc: The major version of UMP the endpoint supports.}
      - {id: ump_version_minor, type: u1, doc: The minor version of UMP the endpoint supports.}
      - {id: static_function_blocks, type: b1, doc: Whether the endpoint's function blocks never change.}
      - {id: number_of_function_blocks, type: b7, doc: The number of function blocks the endpoint has.}
      - {id: reserved_0, type: b14}
      - {id: supports_midi2_protocol, type: b1, doc: Whether the endpoint supports the MIDI 2.0 protocol.}
      - {id: supports_midi1_protocol, type: b1, doc: Whether the endpoint supports the MIDI 1.0 protocol.}
      - {id: reserved_1, type: b6}
      - {id: supports_receiving_jr_timestamps, type: b1, doc: Whether the endpoint can receive JR timestamps.}
      - {id: supports_sending_jr_timestamps, type: b1, doc: Whether the endpoint can send JR timestamps.}
      - {id: reserved_2, type: u4}
      - {id: reserved_3, type: u4}
  device_identity:
    doc: Device Identity Notification.
    doc-ref: M2-104-UM §7.1.3
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: status, type: b10, valid: 0x002}
      - {id: reserved_0, type: u2}
      - {id: reserved_1, type: u1}
      - {id: reserved_device_manufacturer_1, type: b1}
      - {id: device_manufacturer_1, type: b7, -midi2-hidden: true}
      - {id: reserved_device_manufacturer_2, type: b1}
      - {id: device_manufacturer_2, type: b7, -midi2-hidden: true}
      - {id: reserved_device_manufacturer_3, type: b1}
      - {id: device_manufacturer_3, type: b7, -midi2-hidden: true}
      - {id: reserved_family_lsb, type: b1}
      - {id: device_family_lsb, type: b7, -midi2-hidden: true}
      - {id: reserved_family_msb, type: b1}
      - {id: device_family_msb, type: b7, -midi2-hidden: true}
      - {id: reserved_model_lsb, type: b1}
      - {id: device_family_model_number_lsb, type: b7, -midi2-hidden: true}
      - {id: reserved_model_msb, type: b1}
      - {id: device_family_model_number_msb, type: b7, -midi2-hidden: true}
      - {id: reserved_software_version_1, type: b1}
      - {id: software_version_1, type: b7, -midi2-hidden: true}
      - {id: reserved_software_version_2, type: b1}
      - {id: software_version_2, type: b7, -midi2-hidden: true}
      - {id: reserved_software_version_3, type: b1}
      - {id: software_version_3, type: b7, -midi2-hidden: true}
      - {id: reserved_software_version_4, type: b1}
      - {id: software_version_4, type: b7, -midi2-hidden: true}
    instances:
      device_manufacturer:
        doc: The manufacturer's System Exclusive id, as three 7-bit bytes.
        value: '[device_manufacturer_1, device_manufacturer_2, device_manufacturer_3]'
        -midi2-array: [device_manufacturer_1, device_manufacturer_2, device_manufacturer_3]
      device_family:
        doc: The device family.
        value: (device_family_msb << 7) | device_family_lsb
        -midi2-concat: [device_family_msb, device_family_lsb]
      device_family_model_number:
        doc: The model number within the device family.
        value: (device_family_model_number_msb << 7) | device_family_model_number_lsb
        -midi2-concat: [device_family_model_number_msb, device_family_model_number_lsb]
      software_version:
        doc: The software revision level, as four 7-bit bytes.
        value: '[software_version_1, software_version_2, software_version_3, software_version_4]'
        -midi2-array: [software_version_1, software_version_2, software_version_3, software_version_4]
  endpoint_name:
    doc: Endpoint Name Notification.
    doc-ref: M2-104-UM §7.1.4
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: status, type: b10, valid: 0x003}
      - id: name
        type: str
        size: 14
        encoding: UTF-8
        pad-right: 0
        doc: The endpoint's name in UTF-8. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
  product_instance_id:
    doc: Product Instance Id Notification.
    doc-ref: M2-104-UM §7.1.5
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: status, type: b10, valid: 0x004}
      - id: id
        type: str
        size: 14
        encoding: UTF-8
        pad-right: 0
        doc: A unique id for this instance of the product, in ASCII. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
  stream_configuration_request:
    doc: Stream Configuration Request.
    doc-ref: M2-104-UM §7.1.6.2
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: status, type: b10, valid: 0x005}
      - {id: protocol, type: u1, doc: The protocol to use. 0x1 is MIDI 1.0 and 0x2 is MIDI 2.0.}
      - {id: reserved_0, type: b6}
      - {id: receive_jr_timestamps, type: b1, doc: Whether the endpoint should expect JR timestamps.}
      - {id: send_jr_timestamps, type: b1, doc: Whether the endpoint should send JR timestamps.}
      - {id: reserved_1, type: u4}
      - {id: reserved_2, type: u4}
      - {id: reserved_3, type: u4}
  stream_configuration_notification:
    doc: Stream Configuration Notification.
    doc-ref: M2-104-UM §7.1.6.3
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: status, type: b10, valid: 0x006}
      - {id: protocol, type: u1, doc: The protocol in use. 0x1 is MIDI 1.0 and 0x2 is MIDI 2.0.}
      - {id: reserved_0, type: b6}
      - {id: receive_jr_timestamps, type: b1, doc: Whether the endpoint expects JR timestamps.}
      - {id: send_jr_timestamps, type: b1, doc: Whether the endpoint sends JR timestamps.}
      - {id: reserved_1, type: u4}
      - {id: reserved_2, type: u4}
      - {id: reserved_3, type: u4}
  function_block_discovery:
    doc: Function Block Discovery.
    doc-ref: M2-104-UM §7.1.7
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: status, type: b10, valid: 0x010}
      - {id: function_block_number, type: u1, doc: The function block to describe. 0xFF means all of them.}
      - {id: reserved_0, type: b6}
      - {id: requesting_function_block_name, type: b1, doc: Request Function Block Name Notifications.}
      - {id: requesting_function_block_info, type: b1, doc: Request Function Block Info Notifications.}
      - {id: reserved_1, type: u4}
      - {id: reserved_2, type: u4}
      - {id: reserved_3, type: u4}
  function_block_info:
    doc: Function Block Info Notification.
    doc-ref: M2-104-UM §7.1.8
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: status, type: b10, valid: 0x011}
      - {id: active, type: b1, doc: Whether the function block is active.}
      - {id: function_block_number, type: b7, doc: The function block described.}
      - {id: reserved_0, type: b2}
      - {id: ui_hint, type: b2, enum: ui_hint, doc: How a user interface should present the function block.}
      - {id: midi1_port, type: b2, enum: midi1_port, doc: Whether the function block is a MIDI 1.0 port., -midi2-optional: {absent: not_midi1}}
      - {id: direction, type: b2, enum: direction, doc: The direction of the function block's data.}
      - {id: first_group, type: u1, valid: {max: 15}, doc: The first group the function block spans.}
      - {id: number_of_groups_spanned, type: u1, doc: The number of groups the function block spans.}
      - {id: midi_ci_version, type: u1, doc: The MIDI-CI message version the function block supports.}
      - {id: max_number_of_midi_ci_streams, type: u1, doc: The maximum number of simultaneous System Exclusive 8 streams.}
      - {id: reserved_1, type: u4}
      - {id: reserved_2, type: u4}
  function_block_name:
    doc: Function Block Name Notification.
    doc-ref: M2-104-UM §7.1.9
    -midi2-size: {ump-words: 4, repeated: true}
    -midi2-format: format
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format'}
      - {id: status, type: b10, valid: 0x012}
      - {id: function_block, type: u1, doc: The function block named.}
      - id: name
        type: str
        size: 13
        encoding: UTF-8
        pad-right: 0
        doc: The function block's name in UTF-8. Unused bytes at the end are zero.
        -midi2-encoding: utf8_text
  start_of_clip:
    doc: Start of Clip. Marks the start of a MIDI Clip File's sequence.
    doc-ref: M2-104-UM §7.1.10
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: status, type: b10, valid: 0x020}
      - {id: reserved_0, type: u2}
      - {id: reserved_1, type: u4}
      - {id: reserved_2, type: u4}
      - {id: reserved_3, type: u4}
  end_of_clip:
    doc: End of Clip. Marks the end of a MIDI Clip File's sequence.
    doc-ref: M2-104-UM §7.1.11
    -midi2-size: {ump-words: 4}
    seq:
      - {id: message_type, type: b4, valid: 0xF}
      - {id: format, type: b2, enum: 'common::packet_format', valid: 'common::packet_format::complete'}
      - {id: status, type: b10, valid: 0x021}
      - {id: reserved_0, type: u2}
      - {id: reserved_1, type: u4}
      - {id: reserved_2, type: u4}
      - {id: reserved_3, type: u4}
enums:
  ui_hint:
    0b00:
      id: undeclared
      doc: Unknown, or the same as the direction.
      -midi2-default: true
    0b01: {id: receiver, doc: Present the function block as a receiver.}
    0b10: {id: sender, doc: Present the function block as a sender.}
    0b11: {id: sender_receiver, doc: Present the function block as both.}
  midi1_port:
    0b00: {id: not_midi1, doc: The function block is not a MIDI 1.0 port.}
    0b01: {id: dont_restrict_bandwidth, doc: A MIDI 1.0 port without a bandwidth limit.}
    0b10: {id: restrict_bandwidth, doc: A MIDI 1.0 port limited to 31.25 kb/s.}
  direction:
    0b01: {id: input, doc: The function block receives data.}
    0b10: {id: output, doc: The function block sends data.}
    0b11:
      id: bidirectional
      doc: The function block sends and receives data.
      -midi2-default: true
