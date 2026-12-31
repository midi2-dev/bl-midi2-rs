# System Exclusive 8Bit

A semantic wrapper type around MIDI 2.0 system exclusive 8bit data.

System Exclusive 8 messages only exist in the UMP format, so they're backed by a
[Ump](crate::buffer::Ump) buffer.

```rust
use midi2::prelude::*;

let mut message = sysex8::Sysex8::<Vec<u32>>::new();
message.set_payload(0..20);
message.set_group(u4::new(0x4));
message.set_stream_id(0xBB);

assert_eq!(
    message.data(),
    &[
        0x541E_BB00,
        0x0102_0304,
        0x0506_0708,
        0x090A_0B0C,
        0x5438_BB0D,
        0x0E0F_1011,
        0x1213_0000,
        0x0000_0000,
    ],
);
```

## Borrowed workflow

You can create a [Sysex8] from borrowed data and avoid copying or allocating if you
have the data already existing in a buffer.

```rust
use midi2::prelude::*;

let buffer = [
    0x541E_BB00_u32,
    0x0102_0304,
    0x0506_0708,
    0x090A_0B0C,
    0x5432_BB0D,
    0x0000_0000,
    0x0000_0000,
    0x0000_0000,
];

let borrowed = sysex8::Sysex8::try_from(&buffer[..]).expect("Data is valid");

assert_eq!(borrowed.stream_id(), 0xBB);
assert_eq!(
    borrowed.payload().collect::<Vec<u8>>(),
    (0..14).collect::<Vec<u8>>(),
);

// Borrowed messages are immutable and their lifetimes are
// tied to the original buffer.
//
// To create an owned version use the `Rebuffer` traits.

let mut owned: sysex8::Sysex8<Vec<u32>> = borrowed.rebuffer_into();
owned.append_payload(14..16);

assert_eq!(
    owned.data(),
    &[
        0x541E_BB00,
        0x0102_0304,
        0x0506_0708,
        0x090A_0B0C,
        0x5434_BB0D,
        0x0E0F_0000,
        0x0000_0000,
        0x0000_0000,
    ],
);
```

## Fixed size buffers

Use with fixed size, or fallible buffers.

```rust
use midi2::prelude::*;

let mut message = sysex8::Sysex8::<[u32; 8]>::new();

// only fallible methods are available
assert_eq!(message.try_set_payload(0..20), Ok(()));
assert_eq!(message.payload_size(), 20);

// setting payloads larger than the available size will fail,
// and leave the payload empty
assert_eq!(message.try_set_payload(0..30), Err(midi2::error::BufferOverflow));
assert_eq!(message.data(), &[0x5001_0000, 0x0, 0x0, 0x0]);
```

## Unexpected end

A sender that runs out of data mid-message ends it with an end packet whose
`# of bytes` field is 0xF (M2-104-UM §7.8.1). The message is then aborted:
its payload is the data received before the end, which might be incomplete.

```rust
use midi2::prelude::*;

let buffer = [
    0x541E_BB00_u32,
    0x0102_0304,
    0x0506_0708,
    0x090A_0B0C,
    0x543F_BB00,
    0x0000_0000,
    0x0000_0000,
    0x0000_0000,
];

let message = sysex8::Sysex8::try_from(&buffer[..]).expect("Data is valid");

assert!(message.is_aborted());
assert_eq!(message.payload().collect::<Vec<u8>>(), (0..13).collect::<Vec<u8>>());
```
