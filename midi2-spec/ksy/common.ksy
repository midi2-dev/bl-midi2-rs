# Enumerations shared by several message groups.
meta:
  id: common
  title: Shared UMP enumerations
  bit-endian: be
  -midi2-spec: {document: M2-104-UM, version: 1.1.2, date: '2023-10-27'}
doc: Enumerations shared by several message groups.
enums:
  # NOTE: System Exclusive (7-bit and 8-bit) call this field "status", Flex
  # Data and UMP Stream call it "format". The values mean the same in all four.
  packet_format:
    0x0:
      id: complete
      doc: The message is complete in one UMP.
    0x1:
      id: start
      doc: The first UMP of a message that spans several.
    0x2:
      id: continuation
      doc: A middle UMP of a message that spans several. There may be any number.
    0x3:
      id: end
      doc: The last UMP of a message that spans several.
