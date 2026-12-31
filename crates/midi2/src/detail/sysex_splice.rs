//! Splicing data into a System Exclusive message's payload, shared by sysex7 and sysex8.
//!
//! The data comes from an iterator of unknown length, and the buffer might be fixed in size,
//! so a splice works in place:
//!
//! 1. remove the replaced bytes, moving the bytes after them down,
//! 2. append the new bytes after the end of the payload, growing the buffer as they come,
//! 3. rotate the appended bytes back to where the replaced ones were.

use crate::{
    buffer::{Buffer, BufferMut, BufferResize, BufferTryResize},
    error::BufferOverflow,
    traits::{SysexInternal, SysexTryResizeError},
};

/// Replace the payload bytes in `range` with `data`, in a resizable buffer.
pub fn splice<B, S, D, R>(sysex: &mut S, data: D, range: R)
where
    B: Buffer + BufferMut + BufferResize,
    S: SysexInternal<B>,
    D: Iterator<Item = S::Byte>,
    R: core::ops::RangeBounds<usize>,
{
    let resize = |sysex: &mut S, payload_size| {
        sysex.resize(payload_size);
        Ok(())
    };
    try_splice_with(sysex, data, range, resize).expect("Resizable buffers don't overflow");
}

/// Replace the payload bytes in `range` with `data`, in a buffer that might not have room.
///
/// When `data` doesn't fit, the payload is left empty.
pub fn try_splice<B, S, D, R>(sysex: &mut S, data: D, range: R) -> Result<(), BufferOverflow>
where
    B: Buffer + BufferMut + BufferTryResize,
    S: SysexInternal<B>,
    D: Iterator<Item = S::Byte>,
    R: core::ops::RangeBounds<usize>,
{
    let result = try_splice_with(sysex, data, range, S::try_resize);
    if result.is_err() {
        sysex
            .try_resize(0)
            .expect("An empty payload fits any message buffer");
    }
    result
}

fn try_splice_with<B, S, D, R, Resize>(
    sysex: &mut S,
    data: D,
    range: R,
    resize: Resize,
) -> Result<(), BufferOverflow>
where
    B: Buffer + BufferMut,
    S: SysexInternal<B>,
    D: Iterator<Item = S::Byte>,
    R: core::ops::RangeBounds<usize>,
    Resize: Fn(&mut S, usize) -> Result<(), SysexTryResizeError>,
{
    sysex.compact();
    let range = payload_range(range, sysex.payload_size());
    remove(sysex, range.clone(), &resize);
    let inserted = append(sysex, data, &resize)?;
    rotate_right(sysex, range.start, inserted);
    Ok(())
}

/// The payload positions `range` covers, in a payload of `len` bytes.
///
/// # Panics
///
/// Panics if `range` starts after it ends, or ends after the payload.
fn payload_range<R: core::ops::RangeBounds<usize>>(
    range: R,
    len: usize,
) -> core::ops::Range<usize> {
    use core::ops::Bound;
    let start = match range.start_bound() {
        Bound::Included(&start) => start,
        Bound::Excluded(&start) => start + 1,
        Bound::Unbounded => 0,
    };
    let end = match range.end_bound() {
        Bound::Included(&end) => end + 1,
        Bound::Excluded(&end) => end,
        Bound::Unbounded => len,
    };
    assert!(
        start <= end,
        "Splice range starts at {start}, after its end {end}"
    );
    assert!(
        end <= len,
        "Splice range ends at {end}, after the payload's {len} bytes"
    );
    start..end
}

/// Remove the payload bytes in `range`, moving the bytes after them down.
fn remove<B, S, Resize>(sysex: &mut S, range: core::ops::Range<usize>, resize: &Resize)
where
    B: Buffer + BufferMut,
    S: SysexInternal<B>,
    Resize: Fn(&mut S, usize) -> Result<(), SysexTryResizeError>,
{
    let len = sysex.payload_size();
    for index in range.end..len {
        let byte = sysex.byte(index);
        sysex.write_byte(index - range.len(), byte);
    }
    resize(sysex, len - range.len()).expect("A smaller payload fits");
}

/// Write `data` after the end of the payload, growing the buffer as it's needed.
///
/// Returns how many bytes were written.
fn append<B, S, D, Resize>(
    sysex: &mut S,
    mut data: D,
    resize: &Resize,
) -> Result<usize, BufferOverflow>
where
    B: Buffer + BufferMut,
    S: SysexInternal<B>,
    D: Iterator<Item = S::Byte>,
    Resize: Fn(&mut S, usize) -> Result<(), SysexTryResizeError>,
{
    let start = sysex.payload_size();
    let mut len = start;
    let mut capacity = start;
    while let Some(byte) = data.next() {
        if len == capacity {
            capacity = grow(sysex, len, data.size_hint(), resize)?;
        }
        sysex.write_byte(len, byte);
        len += 1;
    }
    resize(sysex, len).expect("A payload no bigger than the buffer fits");
    Ok(len - start)
}

/// Grow the payload, now `len` bytes, to make room for at least one more byte, and as many
/// as the data still to come might need.
///
/// Returns the new payload size.
fn grow<B, S, Resize>(
    sysex: &mut S,
    len: usize,
    remaining: (usize, Option<usize>),
    resize: &Resize,
) -> Result<usize, BufferOverflow>
where
    B: Buffer + BufferMut,
    S: SysexInternal<B>,
    Resize: Fn(&mut S, usize) -> Result<(), SysexTryResizeError>,
{
    // NOTE: the byte in hand isn't in the size hint. With no upper bound, at least double the
    // payload, so an iterator of unknown length doesn't regrow the buffer for every byte.
    let additional = match remaining {
        (_, Some(upper)) => upper.saturating_add(1),
        (lower, None) => lower.saturating_add(1).max(len),
    };
    let wanted = len.saturating_add(additional);
    match resize(sysex, wanted) {
        Ok(()) => Ok(wanted),
        Err(SysexTryResizeError(capacity)) if capacity > len => Ok(capacity),
        Err(_) => Err(BufferOverflow),
    }
}

/// Rotate the payload bytes from `start` to the end right by `by`, so the last `by` bytes
/// move to `start`.
fn rotate_right<B, S>(sysex: &mut S, start: usize, by: usize)
where
    B: Buffer + BufferMut,
    S: SysexInternal<B>,
{
    let end = sysex.payload_size();
    let middle = end - by;
    if start == middle {
        return;
    }
    reverse(sysex, start..middle);
    reverse(sysex, middle..end);
    reverse(sysex, start..end);
}

/// Reverse the order of the payload bytes in `range`.
fn reverse<B, S>(sysex: &mut S, range: core::ops::Range<usize>)
where
    B: Buffer + BufferMut,
    S: SysexInternal<B>,
{
    for offset in 0..range.len() / 2 {
        let (low, high) = (range.start + offset, range.end - 1 - offset);
        let low_byte = sysex.byte(low);
        let high_byte = sysex.byte(high);
        sysex.write_byte(low, high_byte);
        sysex.write_byte(high, low_byte);
    }
}
