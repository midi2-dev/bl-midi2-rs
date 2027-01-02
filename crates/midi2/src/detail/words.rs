//! Views of the words of a UMP buffer, whether it's one slice or a run of chunks.
//!
//! A [`Buffer`] hands out its units chunk by chunk (see the
//! [buffer module docs](crate::buffer)). The message code reads and writes UMP
//! data through [`Words`] and [`WordsMut`], which index the words across the
//! chunks so the code needn't know how the buffer is laid out.
//!
//! The views are generic over the buffer, so every access is statically
//! dispatched. A buffer of one chunk is held as a plain slice, so reading a
//! contiguous buffer costs no more than indexing a slice.
//!
//! The message constructors check that no packet straddles two chunks, so a
//! packet is always one contiguous slice: see [`Words::packet`].

use crate::buffer::{Buffer, BufferMut, UnitPrivate};

/// Chunk `index` of a UMP buffer, as words.
fn ump_chunk<B: Buffer>(buffer: &B, index: usize) -> &[u32] {
    <B::Unit as UnitPrivate>::specialise_buffer_u32(buffer.chunk(index))
}

/// Chunk `index` of a mutable UMP buffer, as words to write to.
fn ump_chunk_mut<B: BufferMut>(buffer: &mut B, index: usize) -> &mut [u32] {
    <B::Unit as UnitPrivate>::specialise_buffer_u32_mut(buffer.chunk_mut(index))
}

/// Where word `index` sits: (chunk, word in the chunk).
fn locate(index: usize, chunk_len: usize) -> (usize, usize) {
    (index / chunk_len, index % chunk_len)
}

/// Panics unless the `len` words from `offset` fit in a chunk of `chunk_len` words.
fn assert_in_chunk(offset: usize, len: usize, chunk_len: usize) {
    assert!(
        offset + len <= chunk_len,
        "A packet of {len} words at word {offset} straddles chunks of {chunk_len} words"
    );
}

/// Panics unless `index` is in a view of `len` words.
fn assert_in_bounds(index: usize, len: usize) {
    assert!(index < len, "Word {index} is out of bounds of {len} words");
}

/// Panics unless packet `index` of `packet_words` words is in a view of `len` words.
fn assert_packet_in_bounds(index: usize, packet_words: usize, len: usize) {
    assert!(
        (index + 1) * packet_words <= len,
        "Packet {index} of {packet_words} words is out of bounds of {len} words"
    );
}

/// The words `start..start + len` of a contiguous view.
fn contiguous_range(start: usize, len: usize) -> core::ops::Range<usize> {
    start..start + len
}

enum Inner<'a, B> {
    Contiguous(&'a [u32]),
    Chunked { chunks: &'a B, chunk_len: usize },
}

impl<B> Clone for Inner<'_, B> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<B> Copy for Inner<'_, B> {}

/// A read-only view of the words of a UMP buffer of type `B`.
pub struct Words<'a, B> {
    inner: Inner<'a, B>,
    len: usize,
}

impl<B> Clone for Words<'_, B> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<B> Copy for Words<'_, B> {}

impl<'a, B: Buffer> Words<'a, B> {
    /// The words of `buffer`, which must be a UMP buffer.
    pub fn new(buffer: &'a B) -> Self {
        let inner = match buffer.chunk_count() {
            0 => Inner::Contiguous(&[]),
            1 => Inner::Contiguous(ump_chunk(buffer, 0)),
            _ => Inner::Chunked {
                chunks: buffer,
                chunk_len: buffer.chunk_len(),
            },
        };
        Words {
            inner,
            len: buffer.chunk_count() * buffer.chunk_len(),
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// The first `len` words.
    ///
    /// # Panics
    ///
    /// Panics if the view has fewer than `len` words.
    pub fn prefix(self, len: usize) -> Self {
        assert!(len <= self.len, "{len} words is more than the {}", self.len);
        let inner = match self.inner {
            Inner::Contiguous(words) => Inner::Contiguous(&words[..len]),
            chunked @ Inner::Chunked { .. } => chunked,
        };
        Words { inner, len }
    }

    /// Word `index`.
    ///
    /// # Panics
    ///
    /// Panics if `index` is out of bounds.
    pub fn get(&self, index: usize) -> u32 {
        assert_in_bounds(index, self.len);
        match self.inner {
            Inner::Contiguous(words) => words[index],
            Inner::Chunked { chunks, chunk_len } => {
                let (chunk, offset) = locate(index, chunk_len);
                ump_chunk(chunks, chunk)[offset]
            }
        }
    }

    /// The words of packet `index`, in packets of `packet_words` words.
    ///
    /// # Panics
    ///
    /// Panics if the packet is out of bounds, or if it straddles two chunks.
    pub fn packet(&self, index: usize, packet_words: usize) -> &'a [u32] {
        assert_packet_in_bounds(index, packet_words, self.len);
        let start = index * packet_words;
        match self.inner {
            Inner::Contiguous(words) => &words[contiguous_range(start, packet_words)],
            Inner::Chunked { chunks, chunk_len } => {
                let (chunk, offset) = locate(start, chunk_len);
                assert_in_chunk(offset, packet_words, chunk_len);
                &ump_chunk(chunks, chunk)[contiguous_range(offset, packet_words)]
            }
        }
    }

    /// The number of whole packets of `packet_words` words.
    pub fn packet_count(&self, packet_words: usize) -> usize {
        self.len / packet_words
    }

    /// The whole packets of `packet_words` words, like [`slice::chunks_exact`].
    pub fn packets(self, packet_words: usize) -> Packets<'a, B> {
        Packets {
            words: self,
            packet_words,
            front: 0,
            back: self.packet_count(packet_words),
        }
    }

    /// The words in order.
    pub fn iter(self) -> impl DoubleEndedIterator<Item = u32> + ExactSizeIterator + 'a {
        (0..self.len).map(move |index| self.get(index))
    }

    /// Copy the words to the start of `destination`.
    ///
    /// # Panics
    ///
    /// Panics if `destination` is shorter than the view.
    pub fn copy_to(&self, destination: &mut [u32]) {
        for (to, from) in destination[..self.len].iter_mut().zip(self.iter()) {
            *to = from;
        }
    }
}

impl<B: Buffer> core::fmt::Debug for Words<'_, B> {
    fn fmt(&self, fmt: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        fmt.debug_list().entries(self.iter()).finish()
    }
}

impl<B: Buffer> PartialEq for Words<'_, B> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl<B: Buffer> Eq for Words<'_, B> {}

/// The whole packets of a [`Words`] view, each one contiguous slice.
pub struct Packets<'a, B> {
    words: Words<'a, B>,
    packet_words: usize,
    front: usize,
    back: usize,
}

impl<B> Clone for Packets<'_, B> {
    fn clone(&self) -> Self {
        Packets {
            words: self.words,
            packet_words: self.packet_words,
            front: self.front,
            back: self.back,
        }
    }
}

impl<B: Buffer> core::fmt::Debug for Packets<'_, B> {
    fn fmt(&self, fmt: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        fmt.debug_list().entries(self.clone()).finish()
    }
}

impl<'a, B: Buffer> Iterator for Packets<'a, B> {
    type Item = &'a [u32];

    fn next(&mut self) -> Option<Self::Item> {
        self.nth(0)
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.front = self.front.saturating_add(n).min(self.back);
        if self.front == self.back {
            return None;
        }
        let packet = self.words.packet(self.front, self.packet_words);
        self.front += 1;
        Some(packet)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }

    fn count(self) -> usize {
        self.len()
    }
}

impl<B: Buffer> DoubleEndedIterator for Packets<'_, B> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front == self.back {
            return None;
        }
        self.back -= 1;
        Some(self.words.packet(self.back, self.packet_words))
    }
}

impl<B: Buffer> ExactSizeIterator for Packets<'_, B> {
    fn len(&self) -> usize {
        self.back - self.front
    }
}

impl<B: Buffer> core::iter::FusedIterator for Packets<'_, B> {}

enum InnerMut<'a, B> {
    Contiguous(&'a mut [u32]),
    Chunked { chunks: &'a mut B, chunk_len: usize },
}

/// A mutable view of the words of a UMP buffer of type `B`.
pub struct WordsMut<'a, B> {
    inner: InnerMut<'a, B>,
    len: usize,
}

impl<'a, B: BufferMut> WordsMut<'a, B> {
    /// The words of `buffer`, which must be a UMP buffer.
    pub fn new(buffer: &'a mut B) -> Self {
        let len = buffer.chunk_count() * buffer.chunk_len();
        let inner = match buffer.chunk_count() {
            0 => InnerMut::Contiguous(&mut []),
            1 => InnerMut::Contiguous(ump_chunk_mut(buffer, 0)),
            _ => {
                let chunk_len = buffer.chunk_len();
                InnerMut::Chunked {
                    chunks: buffer,
                    chunk_len,
                }
            }
        };
        WordsMut { inner, len }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// A shorter-lived view of the same words, so this one can be used again after.
    pub fn reborrow(&mut self) -> WordsMut<'_, B> {
        let inner = match &mut self.inner {
            InnerMut::Contiguous(words) => InnerMut::Contiguous(words),
            InnerMut::Chunked { chunks, chunk_len } => InnerMut::Chunked {
                chunks: &mut **chunks,
                chunk_len: *chunk_len,
            },
        };
        WordsMut {
            inner,
            len: self.len,
        }
    }

    /// A read-only view of the same words.
    pub fn as_words(&self) -> Words<'_, B> {
        let inner = match &self.inner {
            InnerMut::Contiguous(words) => Inner::Contiguous(words),
            InnerMut::Chunked { chunks, chunk_len } => Inner::Chunked {
                chunks: &**chunks,
                chunk_len: *chunk_len,
            },
        };
        Words {
            inner,
            len: self.len,
        }
    }

    /// The first `len` words.
    ///
    /// # Panics
    ///
    /// Panics if the view has fewer than `len` words.
    pub fn prefix(self, len: usize) -> Self {
        assert!(len <= self.len, "{len} words is more than the {}", self.len);
        let inner = match self.inner {
            InnerMut::Contiguous(words) => InnerMut::Contiguous(&mut words[..len]),
            chunked @ InnerMut::Chunked { .. } => chunked,
        };
        WordsMut { inner, len }
    }

    /// Word `index`.
    ///
    /// # Panics
    ///
    /// Panics if `index` is out of bounds.
    pub fn get(&self, index: usize) -> u32 {
        self.as_words().get(index)
    }

    /// Word `index`, to write to.
    ///
    /// # Panics
    ///
    /// Panics if `index` is out of bounds.
    pub fn get_mut(&mut self, index: usize) -> &mut u32 {
        assert_in_bounds(index, self.len);
        match &mut self.inner {
            InnerMut::Contiguous(words) => &mut words[index],
            InnerMut::Chunked { chunks, chunk_len } => {
                let (chunk, offset) = locate(index, *chunk_len);
                &mut ump_chunk_mut(*chunks, chunk)[offset]
            }
        }
    }

    /// The words of packet `index`, in packets of `packet_words` words.
    ///
    /// # Panics
    ///
    /// Panics if the packet is out of bounds, or if it straddles two chunks.
    pub fn packet(&self, index: usize, packet_words: usize) -> &[u32] {
        self.as_words().packet(index, packet_words)
    }

    /// The words of packet `index`, in packets of `packet_words` words, to write to.
    ///
    /// # Panics
    ///
    /// Panics if the packet is out of bounds, or if it straddles two chunks.
    pub fn packet_mut(&mut self, index: usize, packet_words: usize) -> &mut [u32] {
        assert_packet_in_bounds(index, packet_words, self.len);
        let start = index * packet_words;
        match &mut self.inner {
            InnerMut::Contiguous(words) => &mut words[contiguous_range(start, packet_words)],
            InnerMut::Chunked { chunks, chunk_len } => {
                let (chunk, offset) = locate(start, *chunk_len);
                assert_in_chunk(offset, packet_words, *chunk_len);
                &mut ump_chunk_mut(*chunks, chunk)[contiguous_range(offset, packet_words)]
            }
        }
    }

    /// The number of whole packets of `packet_words` words.
    pub fn packet_count(&self, packet_words: usize) -> usize {
        self.len / packet_words
    }
}

impl<B: BufferMut> core::fmt::Debug for WordsMut<'_, B> {
    fn fmt(&self, fmt: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.as_words().fmt(fmt)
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
    fn contiguous_get() {
        let buffer = &[0x1_u32, 0x2, 0x3][..];
        assert_eq!(Words::new(&buffer).get(2), 0x3);
    }

    #[test]
    fn chunked_get() {
        let buffer = chunked(&[&[0x1, 0x2], &[0x3, 0x4]]);
        assert_eq!(Words::new(&buffer).get(2), 0x3);
    }

    #[test]
    fn chunked_len() {
        let buffer = chunked(&[&[0x1, 0x2], &[0x3, 0x4], &[0x5, 0x6]]);
        assert_eq!(Words::new(&buffer).len(), 6);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn chunked_get_out_of_bounds() {
        let buffer = chunked(&[&[0x1, 0x2], &[0x3, 0x4]]);
        Words::new(&buffer).get(4);
    }

    #[test]
    fn chunked_packets() {
        let buffer = chunked(&[&[0x1, 0x2], &[0x3, 0x4]]);
        let packets: std::vec::Vec<&[u32]> = Words::new(&buffer).packets(2).collect();
        assert_eq!(packets, std::vec![&[0x1, 0x2][..], &[0x3, 0x4][..]]);
    }

    #[test]
    fn chunked_packets_smaller_than_chunks() {
        let buffer = chunked(&[&[0x1, 0x2], &[0x3, 0x4]]);
        let packets: std::vec::Vec<&[u32]> = Words::new(&buffer).packets(1).collect();
        assert_eq!(
            packets,
            std::vec![&[0x1][..], &[0x2][..], &[0x3][..], &[0x4][..]]
        );
    }

    #[test]
    fn chunked_packets_back() {
        let buffer = chunked(&[&[0x1, 0x2], &[0x3, 0x4]]);
        assert_eq!(
            Words::new(&buffer).packets(2).next_back(),
            Some(&[0x3, 0x4][..])
        );
    }

    #[test]
    #[should_panic(expected = "straddles")]
    fn chunked_packet_straddling_chunks() {
        let buffer = chunked(&[&[0x1, 0x2], &[0x3, 0x4]]);
        Words::new(&buffer).packet(0, 4);
    }

    #[test]
    fn chunked_prefix() {
        let buffer = chunked(&[&[0x1, 0x2], &[0x3, 0x4]]);
        let words = Words::new(&buffer).prefix(3);
        assert_eq!(
            words.iter().collect::<std::vec::Vec<_>>(),
            std::vec![0x1, 0x2, 0x3]
        );
    }

    #[test]
    fn chunked_get_mut() {
        let mut first = [0x1, 0x2];
        let mut second = [0x3, 0x4];
        let mut chunks = [&mut first[..], &mut second[..]];
        let mut buffer = &mut chunks[..];
        *WordsMut::new(&mut buffer).get_mut(3) = 0x5;
        assert_eq!(second, [0x3, 0x5]);
    }

    #[test]
    fn chunked_packet_mut() {
        let mut first = [0x1, 0x2];
        let mut second = [0x3, 0x4];
        let mut chunks = [&mut first[..], &mut second[..]];
        let mut buffer = &mut chunks[..];
        WordsMut::new(&mut buffer).packet_mut(1, 2)[0] = 0x5;
        assert_eq!(second, [0x5, 0x4]);
    }

    #[test]
    fn contiguous_copy_to() {
        let mut destination = [0x0; 4];
        let buffer = &[0x1_u32, 0x2][..];
        Words::new(&buffer).copy_to(&mut destination);
        assert_eq!(destination, [0x1, 0x2, 0x0, 0x0]);
    }
}
