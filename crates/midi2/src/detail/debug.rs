//! `Debug` output shared by the message types.

use crate::buffer::{Unit, UNIT_ID_U32, UNIT_ID_U8};

/// Writes `name([units, ...])`, each unit in hex: `0x12` for bytes and
/// `0x12345678` for words.
pub fn fmt_units<U: Unit>(
    fmt: &mut core::fmt::Formatter,
    name: &str,
    units: &[U],
) -> core::fmt::Result {
    fmt.write_fmt(format_args!("{name}(["))?;
    match U::UNIT_ID {
        UNIT_ID_U8 => fmt_list(fmt, U::specialise_buffer_u8(units), |fmt, v| {
            fmt.write_fmt(format_args!("{v:#04X}"))
        })?,
        UNIT_ID_U32 => fmt_list(fmt, U::specialise_buffer_u32(units), |fmt, v| {
            fmt.write_fmt(format_args!("{v:#010X}"))
        })?,
        _ => unreachable!(),
    }
    fmt.write_str("])")
}

/// Writes `items` separated by `, `.
fn fmt_list<T>(
    fmt: &mut core::fmt::Formatter,
    items: &[T],
    write: impl Fn(&mut core::fmt::Formatter, &T) -> core::fmt::Result,
) -> core::fmt::Result {
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            fmt.write_str(", ")?;
        }
        write(fmt, item)?;
    }
    Ok(())
}
