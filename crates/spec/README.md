# midi2-spec

A language-agnostic description of every MIDI 2.0 Universal MIDI Packet (UMP)
message, written in [Kaitai Struct](https://kaitai.io) (`.ksy`).

The description follows the MIDI Association's _Universal MIDI Packet (UMP)
Format and MIDI 2.0 Protocol_ specification, M2-104-UM v1.1.2 (2023-10-27).
It is the single source for the messages of the [`midi2`](https://crates.io/crates/midi2)
crate, whose Rust code is generated from it. Kaitai's own compiler can also
generate read-only parsers from it.

## Contents

- `ksy/ump.ksy`: the entry point. A stream of UMPs, each dispatched on its
  message type to one of the groups below.
- One file per message type:

  | File                 | Message type | Messages                           |
  | -------------------- | ------------ | ---------------------------------- |
  | `utility.ksy`        | 0x0          | Utility                            |
  | `system_common.ksy`  | 0x1          | System Common and System Real Time |
  | `channel_voice1.ksy` | 0x2          | MIDI 1.0 Channel Voice             |
  | `sysex7.ksy`         | 0x3          | System Exclusive (7-bit)           |
  | `channel_voice2.ksy` | 0x4          | MIDI 2.0 Channel Voice             |
  | `sysex8.ksy`         | 0x5          | System Exclusive 8 (8-bit)         |
  | `flex_data.ksy`      | 0xD          | Flex Data                          |
  | `ump_stream.ksy`     | 0xF          | UMP Stream                         |

- `ksy/common.ksy`: enumerations shared by several groups.

Not yet described: the Mixed Data Set message (M2-104-UM §7.9), and the 0xF
"abort" byte count of System Exclusive 8 (M2-104-UM §7.8.1).

From Rust, `midi2-spec::FILES` holds every file's contents. With the default
`model` feature, `midi2-spec::load()` loads them into a normalized model with
every field's position resolved, and checks the profile below.

## Using the files with Kaitai

Every file is standard `.ksy` and compiles with `kaitai-struct-compiler` 0.11:

```sh
kaitai-struct-compiler -t python --outdir out ksy/ump.ksy
```

The generated parsers read UMP words serialized **big-endian**. M2-104-UM §2.1.1
leaves byte order to transports; this description fixes it.

## The midi2 profile

The files use a subset of Kaitai Struct, with conventions and extension keys
that let generators build typed, writable APIs, not only parsers. Kaitai's
compiler ignores keys starting with `-`, so the extensions don't affect it.

### Layout

- Each group file has a top-level `seq` of one field, `message`, whose `type`
  is a `switch-on` over the group's messages. A group of one message (System
  Exclusive) names that message directly.
- Each message is a type whose `seq` lists **every** field of one UMP packet,
  from the most significant bit of word 0 down, as in the spec's figures. A
  field's position follows from the widths before it.
- Bit fields use `bN`; `b1` is a flag. Byte-aligned fields may use `u1`, `u2`,
  `u4`. Fields may not cross a 32-bit word boundary, except byte arrays and
  text.
- Reserved bits are fields named `reserved…`, without `valid`. Senders set
  them to zero and receivers ignore them.
- A field with a constant value (message type, status, …) has `valid: <value>`.
  Other `valid` forms are ranges (`{min: 1, max: 14}`).
- Enumerated fields use `enum:`, with enumerations in the verbose form when
  their values need docs.
- Every message type has `doc` and `doc-ref: M2-104-UM §<section>`.
- Integer literals follow Kaitai's rules (`0x`, `0b`, `0o` and `_`
  separators), whatever YAML would make of them. Constants use the base the
  spec uses for them.
- Identifiers are `snake_case`. A generator converting to `PascalCase` keeps
  an `_` between two runs of digits: `pitch_7_9` becomes `Pitch7_9`.

### Extension keys

On `ump.ksy`'s `meta`, and no other file's, so the revision is written once:

| Key                                      | Meaning                      |
| ---------------------------------------- | ---------------------------- |
| `-midi2-spec: {document, version, date}` | The specification described. |

On a group file's `meta`:

| Key                           | Meaning                                                                                                                                        |
| ----------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `-midi2-dispatch: [field, …]` | The fields whose constants tell the group's messages apart, most significant first. Each `switch-on` case key is their constants concatenated. |

On a message type:

| Key                                           | Meaning                                                                                                                                                      |
| --------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `-midi2-size: {ump-words: N}`                 | The message is one packet of N words.                                                                                                                        |
| `-midi2-size: {ump-words: N, repeated: true}` | The message is one or more packets of N words, each laid out as the type's `seq`. Fields other than the payload repeat in every packet, with the same value. |
| `-midi2-format: field`                        | For a repeated message, the field (a `common::packet_format`) saying whether a packet is the whole message, or its start, a continuation, or its end.        |
| `-midi2-bytes-of: message`                    | The type is the MIDI 1.0 byte stream form of `message`. Fields with the same id hold the same value.                                                         |
| `-midi2-size: {bytes: N}` / `{min-bytes: N}`  | The size of a byte stream form.                                                                                                                              |

On a field of a `seq`:

| Key                                | Meaning                                                                           |
| ---------------------------------- | --------------------------------------------------------------------------------- |
| `-midi2-hidden: true`              | The field is a raw part of a derived value (below), not a value in its own right. |
| `-midi2-encoding: <encoding>`      | The field's data has an algorithmic encoding, described below.                    |
| `-midi2-length: <expression>`      | The number of valid bytes in an encoded field, e.g. `number_of_bytes - 1`.        |
| `-midi2-optional: {absent: value}` | The enum value meaning the field is absent.                                       |
| `-midi2-signed: true`              | The field is a two's complement signed integer.                                   |

On a value instance (a derived value):

| Key                                             | Meaning                                                                                                                         |
| ----------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `-midi2-concat: [msb, …, lsb]`                  | The fields' bits concatenated, most significant first.                                                                          |
| `-midi2-array: [first, …]`                      | The fields' values as an array.                                                                                                 |
| `-midi2-union: {discriminant, payload, absent}` | A tagged union: the discriminant's enum value chooses how the payload is read, and `absent`, if given, means there is no value. |
| `-midi2-optional: {selector, present, absent}`  | The value is present when the selector field is `present`. Writing no value sets the selector to `absent`.                      |

An instance without one of the first three keys is another field's value,
given in its `value`. Every instance also has a Kaitai `value` expression
computing it, for Kaitai's own parsers.

On an enumeration value (verbose form):

| Key                                    | Meaning                                                                                                                                                    |
| -------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `-midi2-default: true`                 | The enumeration's default value.                                                                                                                           |
| `-midi2-payload: {fixed: {int, frac}}` | As a union discriminant, the payload is an unsigned fixed point number with `int` integer and `frac` fractional bits. Otherwise it is an unsigned integer. |

### Encodings

- `utf8_text`: UTF-8 text, without a byte order mark. In a repeated message
  the text continues across packets, in order. Text ending before a packet
  does is padded with zero bytes.
- `sysex7_payload`: System Exclusive payload bytes, each 7 bits (the top bit
  is zero). The payload continues across packets; `-midi2-length` gives the
  valid bytes in each. In the MIDI 1.0 byte stream form, the payload sits
  between 0xF0 and 0xF7 bytes (M2-104-UM §7.7).
- `sysex8_payload`: System Exclusive 8 payload bytes, 8 bits each,
  continuing across packets like `sysex7_payload` (M2-104-UM §7.8).
