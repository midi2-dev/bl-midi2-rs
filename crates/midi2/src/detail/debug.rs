//! `Debug` output shared by the message types.

use crate::buffer::{Buffer, UnitPrivate, UNIT_ID_U32, UNIT_ID_U8};

/// Writes `name([units, ...])`, every unit of `buffer` in hex: `0x12` for
/// bytes and `0x12345678` for words.
pub fn fmt_units<B: Buffer>(
    fmt: &mut core::fmt::Formatter,
    name: &str,
    buffer: &B,
) -> core::fmt::Result {
    fmt.write_fmt(format_args!("{name}(["))?;
    let chunks = (0..buffer.chunk_count()).map(|index| buffer.chunk(index));
    match <B::Unit as UnitPrivate>::UNIT_ID {
        UNIT_ID_U8 => fmt_list(
            fmt,
            chunks.flat_map(<B::Unit as UnitPrivate>::specialise_buffer_u8),
            |fmt, v| fmt.write_fmt(format_args!("{v:#04X}")),
        )?,
        UNIT_ID_U32 => fmt_list(
            fmt,
            chunks.flat_map(<B::Unit as UnitPrivate>::specialise_buffer_u32),
            |fmt, v| fmt.write_fmt(format_args!("{v:#010X}")),
        )?,
        _ => unreachable!(),
    }
    fmt.write_str("])")
}

/// Writes `items` separated by `, `.
fn fmt_list<'a, T: 'a>(
    fmt: &mut core::fmt::Formatter,
    items: impl Iterator<Item = &'a T>,
    write: impl Fn(&mut core::fmt::Formatter, &T) -> core::fmt::Result,
) -> core::fmt::Result {
    for (i, item) in items.enumerate() {
        if i > 0 {
            fmt.write_str(", ")?;
        }
        write(fmt, item)?;
    }
    Ok(())
}
