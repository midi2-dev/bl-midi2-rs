//! Operations over the units of any buffer, UMP or bytes, chunk by chunk.

use crate::{
    buffer::{Buffer, BufferMut, Unit, UnitPrivate, UNIT_ID_U8},
    detail::common_err_strings::{ERR_CHUNKED_BYTES, ERR_CHUNKS_SPLIT_PACKETS, ERR_UNEQUAL_CHUNKS},
    error::InvalidData,
};

/// The number of units in `buffer`, across all its chunks.
pub fn len<B: Buffer>(buffer: &B) -> usize {
    buffer.chunk_len() * buffer.chunk_count()
}

/// The chunks of `buffer`, in order.
fn chunks<B: Buffer>(buffer: &B) -> impl Iterator<Item = &[B::Unit]> {
    (0..buffer.chunk_count()).map(|index| buffer.chunk(index))
}

/// The units of `buffer`, in order.
pub fn iter<B: Buffer>(buffer: &B) -> impl Iterator<Item = B::Unit> + '_ {
    chunks(buffer).flat_map(|chunk| chunk.iter().copied())
}

/// Copy the first `count` units of `buffer` to the start of `destination`.
///
/// # Panics
///
/// Panics if `buffer` or `destination` has fewer than `count` units.
pub fn copy_to<B: Buffer>(buffer: &B, count: usize, destination: &mut [B::Unit]) {
    assert!(
        count <= len(buffer),
        "Can't copy {count} units from a buffer of {}",
        len(buffer)
    );
    for (to, from) in destination[..count].iter_mut().zip(iter(buffer)) {
        *to = from;
    }
}

/// Zero the first `count` units of `buffer`.
///
/// # Panics
///
/// Panics if `buffer` has fewer than `count` units.
pub fn zero<B: BufferMut>(buffer: &mut B, count: usize) {
    assert!(
        count <= len(buffer),
        "Can't zero {count} units of a buffer of {}",
        len(buffer)
    );
    let chunk_len = buffer.chunk_len();
    let mut remaining = count;
    let mut index = 0;
    while remaining > 0 {
        let zeroed = remaining.min(chunk_len);
        buffer.chunk_mut(index)[..zeroed].fill(B::Unit::zero());
        remaining -= zeroed;
        index += 1;
    }
}

/// Whether a buffer's chunks each hold whole packets of `packet_units` units.
///
/// A contiguous buffer always does: no packet can straddle two chunks.
pub fn chunks_hold_whole_packets<B: Buffer>(buffer: &B, packet_units: usize) -> bool {
    buffer.chunk_count() <= 1 || buffer.chunk_len().is_multiple_of(packet_units)
}

/// Whether a buffer is a byte buffer of more than one chunk, which no message supports.
pub fn is_chunked_bytes<B: Buffer>(buffer: &B) -> bool {
    <B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U8 && buffer.chunk_count() > 1
}

/// Whether every chunk of a buffer is as long as the buffer's chunk length.
pub fn chunks_equal_len<B: Buffer>(buffer: &B) -> bool {
    chunks(buffer).all(|chunk| chunk.len() == buffer.chunk_len())
}

/// Check that a buffer's chunks can back a message whose packets are `packet_units` units:
/// a byte buffer is one chunk, and a UMP buffer's chunks are all the same length and each
/// holds whole packets.
pub fn validate_chunks<B: Buffer>(buffer: &B, packet_units: usize) -> Result<(), InvalidData> {
    if is_chunked_bytes(buffer) {
        return Err(InvalidData(ERR_CHUNKED_BYTES));
    }
    if !chunks_equal_len(buffer) {
        return Err(InvalidData(ERR_UNEQUAL_CHUNKS));
    }
    if !chunks_hold_whole_packets(buffer, packet_units) {
        return Err(InvalidData(ERR_CHUNKS_SPLIT_PACKETS));
    }
    Ok(())
}

/// Panics unless a buffer's chunks can back a message whose packets are `packet_units` units:
/// see [`validate_chunks`].
pub fn assert_valid_chunks<B: Buffer>(buffer: &B, packet_units: usize) {
    if let Err(InvalidData(message)) = validate_chunks(buffer, packet_units) {
        panic!("{message}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    /// `chunks` as a buffer.
    fn chunked<'a>(chunks: &'a [&'a [u32]]) -> &'a [&'a [u32]] {
        chunks
    }

    #[test]
    fn chunked_copy_to() {
        let buffer = chunked(&[&[0x1, 0x2], &[0x3, 0x4]]);
        let mut destination = [0x0; 4];
        copy_to(&buffer, 3, &mut destination);
        assert_eq!(destination, [0x1, 0x2, 0x3, 0x0]);
    }

    #[test]
    fn chunked_zero() {
        let mut first = [0x1, 0x2];
        let mut second = [0x3, 0x4];
        let mut chunks = [&mut first[..], &mut second[..]];
        let mut buffer = &mut chunks[..];
        zero(&mut buffer, 3);
        assert_eq!((first, second), ([0x0, 0x0], [0x0, 0x4]));
    }

    #[test]
    fn whole_packets_in_chunks() {
        let buffer = chunked(&[&[0x1, 0x2, 0x3, 0x4], &[0x5, 0x6, 0x7, 0x8]]);
        assert!(chunks_hold_whole_packets(&buffer, 2));
    }

    #[test]
    fn packets_straddling_chunks() {
        let buffer = chunked(&[&[0x1, 0x2], &[0x3, 0x4]]);
        assert!(!chunks_hold_whole_packets(&buffer, 4));
    }

    #[test]
    fn equal_chunks() {
        assert!(chunks_equal_len(&chunked(&[&[0x1, 0x2], &[0x3, 0x4]])));
    }

    #[test]
    fn unequal_chunks() {
        assert!(!chunks_equal_len(&chunked(&[&[0x1, 0x2], &[0x3]])));
    }

    #[test]
    fn validate_unequal_chunks() {
        assert_eq!(
            validate_chunks(&chunked(&[&[0x1, 0x2], &[0x3]]), 1),
            Err(InvalidData(ERR_UNEQUAL_CHUNKS))
        );
    }

    #[test]
    fn validate_chunks_splitting_packets() {
        assert_eq!(
            validate_chunks(&chunked(&[&[0x1, 0x2], &[0x3, 0x4]]), 4),
            Err(InvalidData(ERR_CHUNKS_SPLIT_PACKETS))
        );
    }

    #[test]
    #[should_panic(expected = "Every chunk should be the same length")]
    fn assert_unequal_chunks() {
        assert_valid_chunks(&chunked(&[&[0x1, 0x2], &[0x3]]), 1);
    }

    #[test]
    fn contiguous_holds_whole_packets() {
        assert!(chunks_hold_whole_packets(&[0x1_u32, 0x2, 0x3], 2));
    }
}
