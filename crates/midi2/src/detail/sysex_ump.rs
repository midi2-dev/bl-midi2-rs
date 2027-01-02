//! The payload of a System Exclusive message carried in UMPs, shared by sysex7 and sysex8.
//!
//! Both formats split the payload across a run of packets (M2-104-UM §7.7 and §7.8). Each
//! packet starts with a header: message type, group, status and a # of bytes field (and in
//! sysex8 a stream id), followed by its share of the payload and then zeroed reserved bytes.
//! They differ only in the numbers, which a [`Layout`] describes.
//!
//! A message is *compact* when every packet but the last carries a full payload. The
//! functions here that index the payload by position need a compact message. Messages read
//! from elsewhere might not be compact, so iteration and [`set_byte`] walk the packets.

#[cfg(feature = "sysex7")]
use crate::ux::u7;
use crate::{
    buffer::{Buffer, BufferMut},
    detail::{
        words::{self, Words, WordsMut},
        BitOps,
    },
    ux::u4,
};

/// How a sysex message's payload is laid out in its packets.
pub trait Layout {
    /// One payload byte.
    type Byte: Copy;
    const MESSAGE_TYPE: u4;
    /// The words in one packet.
    const PACKET_WORDS: usize;
    /// The bytes before the payload in one packet.
    const HEADER_BYTES: usize;
    /// The most payload bytes one packet carries.
    const MAX_PAYLOAD: usize;
    /// The payload bytes in a packet, from its # of bytes field.
    fn payload_len(number_of_bytes: u4) -> usize;
    /// The # of bytes field of a packet with `payload_len` payload bytes.
    fn number_of_bytes(payload_len: usize) -> u4;
    fn from_octet(octet: u8) -> Self::Byte;
    fn into_octet(byte: Self::Byte) -> u8;
}

/// The layout of System Exclusive (7-bit) packets (M2-104-UM §7.7).
#[cfg(feature = "sysex7")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sysex7Layout;

#[cfg(feature = "sysex7")]
impl Layout for Sysex7Layout {
    type Byte = u7;
    const MESSAGE_TYPE: u4 = u4::new(crate::sysex7::UMP_MESSAGE_TYPE);
    const PACKET_WORDS: usize = 2;
    const HEADER_BYTES: usize = 2;
    const MAX_PAYLOAD: usize = 6;
    fn payload_len(number_of_bytes: u4) -> usize {
        u8::from(number_of_bytes).into()
    }
    fn number_of_bytes(payload_len: usize) -> u4 {
        u4::new(payload_len as u8)
    }
    fn from_octet(octet: u8) -> u7 {
        u7::new(octet & 0x7F)
    }
    fn into_octet(byte: u7) -> u8 {
        byte.into()
    }
}

/// The layout of System Exclusive 8 packets (M2-104-UM §7.8).
///
/// The stream id counts towards the # of bytes field, but here it's part of the header.
#[cfg(feature = "sysex8")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sysex8Layout;

#[cfg(feature = "sysex8")]
impl Layout for Sysex8Layout {
    type Byte = u8;
    const MESSAGE_TYPE: u4 = u4::new(crate::sysex8::UMP_MESSAGE_TYPE);
    const PACKET_WORDS: usize = 4;
    const HEADER_BYTES: usize = 3;
    const MAX_PAYLOAD: usize = 13;
    fn payload_len(number_of_bytes: u4) -> usize {
        match u8::from(number_of_bytes) {
            // NOTE: 0xF ends a message unexpectedly, with no payload (M2-104-UM §7.8.1)
            0xF => 0,
            n => usize::from(n).saturating_sub(1),
        }
    }
    fn number_of_bytes(payload_len: usize) -> u4 {
        u4::new(payload_len as u8 + 1)
    }
    fn from_octet(octet: u8) -> u8 {
        octet
    }
    fn into_octet(byte: u8) -> u8 {
        byte
    }
}

const STATUS_COMPLETE: u4 = u4::new(0x0);
const STATUS_START: u4 = u4::new(0x1);
const STATUS_CONTINUE: u4 = u4::new(0x2);
const STATUS_END: u4 = u4::new(0x3);

/// The payload bytes in the packet starting at `packet[0]`.
fn packet_payload_len<L: Layout>(packet: &[u32]) -> usize {
    L::payload_len(packet[0].nibble(3))
}

/// Where payload byte `index` of a packet sits: (word, octet in the word).
fn octet_position<L: Layout>(index: usize) -> (usize, usize) {
    let octet = L::HEADER_BYTES + index;
    (octet / 4, octet % 4)
}

/// Payload byte `index` of a packet.
fn read_octet<L: Layout>(packet: &[u32], index: usize) -> u8 {
    let (word, octet) = octet_position::<L>(index);
    packet[word].octet(octet)
}

/// Overwrite payload byte `index` of a packet.
///
/// NOTE: this writes the whole octet, so a high bit left in a reused buffer is cleared.
fn write_octet<L: Layout>(packet: &mut [u32], index: usize, value: u8) {
    let (word, octet) = octet_position::<L>(index);
    packet[word].set_octet(octet, value);
}

/// The packets of `words`.
fn packets<L: Layout, B: Buffer>(words: Words<'_, B>) -> words::Packets<'_, B> {
    words.packets(L::PACKET_WORDS)
}

/// Packet `index` of `words`.
fn packet<L: Layout, B: Buffer>(words: Words<'_, B>, index: usize) -> &[u32] {
    words.packet(index, L::PACKET_WORDS)
}

/// The total payload bytes in the packets of `words`.
pub fn payload_len<L: Layout, B: Buffer>(words: Words<'_, B>) -> usize {
    packets::<L, _>(words).map(packet_payload_len::<L>).sum()
}

/// The raw octets of the payload bytes in the packets of `words`, before they are read as
/// the layout's bytes.
#[cfg(feature = "sysex7")]
pub fn payload_octets<L: Layout, B: Buffer>(words: Words<'_, B>) -> impl Iterator<Item = u8> + '_ {
    packets::<L, _>(words).flat_map(|packet| {
        (0..packet_payload_len::<L>(packet)).map(move |index| read_octet::<L>(packet, index))
    })
}

/// The words a compact message with `payload_len` payload bytes takes: one packet at least.
pub fn words_for_payload<L: Layout>(payload_len: usize) -> usize {
    L::PACKET_WORDS * payload_len.div_ceil(L::MAX_PAYLOAD).max(1)
}

/// The most payload bytes a compact message fits in `words` words.
pub fn payload_capacity<L: Layout>(words: usize) -> usize {
    words / L::PACKET_WORDS * L::MAX_PAYLOAD
}

/// Whether every packet of the message in `words`, but the last, carries a full payload.
pub fn is_compact<L: Layout, B: Buffer>(words: Words<'_, B>) -> bool {
    let mut packets = packets::<L, _>(words);
    packets.next_back();
    packets.all(|packet| packet_payload_len::<L>(packet) == L::MAX_PAYLOAD)
}

/// Move the payload of the message in `words` forward to fill each packet in turn, then
/// format the packets it now takes.
///
/// Packets after those are left as they were: they are past the end of the message.
pub fn compact<L: Layout, B: BufferMut>(mut words: WordsMut<'_, B>) {
    let mut len = 0;
    for packet in 0..words.packet_count(L::PACKET_WORDS) {
        for index in 0..packet_payload_len::<L>(words.packet(packet, L::PACKET_WORDS)) {
            // NOTE: the compact position of byte `len` is never after the byte being read,
            // so this never overwrites a byte still to be read.
            let octet = read_octet::<L>(words.packet(packet, L::PACKET_WORDS), index);
            write_compact_octet::<L, _>(&mut words, len, octet);
            len += 1;
        }
    }
    let message_words = words_for_payload::<L>(len);
    format_packets::<L, _>(words.reborrow().prefix(message_words), len);
    debug_assert!(is_compact::<L, _>(words.as_words().prefix(message_words)));
}

/// Payload byte `index` of the compact message in `words`.
pub fn compact_byte<L: Layout, B: Buffer>(words: Words<'_, B>, index: usize) -> L::Byte {
    let packet = packet::<L, _>(words, index / L::MAX_PAYLOAD);
    L::from_octet(read_octet::<L>(packet, index % L::MAX_PAYLOAD))
}

/// Overwrite payload byte `index` of the compact message in `words`.
pub fn write_compact_byte<L: Layout, B: BufferMut>(
    words: &mut WordsMut<'_, B>,
    index: usize,
    byte: L::Byte,
) {
    write_compact_octet::<L, _>(words, index, L::into_octet(byte));
}

fn write_compact_octet<L: Layout, B: BufferMut>(
    words: &mut WordsMut<'_, B>,
    index: usize,
    octet: u8,
) {
    let packet = words.packet_mut(index / L::MAX_PAYLOAD, L::PACKET_WORDS);
    write_octet::<L>(packet, index % L::MAX_PAYLOAD, octet);
}

/// Overwrite payload byte `index` of the message in `words`, compact or not.
///
/// # Panics
///
/// Panics if the message has no byte `index`.
pub fn set_byte<L: Layout, B: BufferMut>(
    mut words: WordsMut<'_, B>,
    mut index: usize,
    byte: L::Byte,
) {
    for packet in 0..words.packet_count(L::PACKET_WORDS) {
        let packet = words.packet_mut(packet, L::PACKET_WORDS);
        let len = packet_payload_len::<L>(packet);
        if index < len {
            write_octet::<L>(packet, index, L::into_octet(byte));
            return;
        }
        index -= len;
    }
    panic!("Payload index out of bounds");
}

/// Format the message's packets after an attempt to resize its buffer, `words`, for a
/// compact payload of `payload_len` bytes.
///
/// If the resize failed, the packets are formatted to fill the whole buffer instead, and the
/// error carries the payload size that fits.
pub fn fit_payload<L: Layout, B: BufferMut>(
    words: WordsMut<'_, B>,
    payload_len: usize,
    resized: Result<(), crate::error::BufferOverflow>,
) -> Result<(), crate::traits::SysexTryResizeError> {
    match resized {
        Ok(()) => {
            format_packets::<L, _>(
                words.prefix(words_for_payload::<L>(payload_len)),
                payload_len,
            );
            Ok(())
        }
        Err(_) => {
            let capacity = payload_capacity::<L>(words.len());
            format_packets::<L, _>(words.prefix(words_for_payload::<L>(capacity)), capacity);
            Err(crate::traits::SysexTryResizeError(capacity))
        }
    }
}

/// Write the headers of the packets in `words` for a compact payload of `payload_len`
/// bytes, and zero the reserved bytes after the payload.
///
/// The fields shared by the whole message (the group, and sysex8's stream id) are copied from
/// the first packet.
fn format_packets<L: Layout, B: BufferMut>(mut words: WordsMut<'_, B>, payload_len: usize) {
    let first_header = words.get(0);
    let packet_count = words.packet_count(L::PACKET_WORDS);
    debug_assert_eq!(
        words_for_payload::<L>(payload_len),
        packet_count * L::PACKET_WORDS,
        "The packets fit a payload of {payload_len} bytes"
    );
    for packet_index in 0..packet_count {
        let packet = words.packet_mut(packet_index, L::PACKET_WORDS);
        let len = (payload_len - packet_index * L::MAX_PAYLOAD).min(L::MAX_PAYLOAD);
        write_header::<L>(
            packet,
            first_header,
            status(packet_index, packet_count),
            len,
        );
        for index in len..L::MAX_PAYLOAD {
            write_octet::<L>(packet, index, 0x0);
        }
    }
}

/// The status of packet `packet_index` of `packet_count`.
fn status(packet_index: usize, packet_count: usize) -> u4 {
    match (packet_index, packet_count) {
        (_, 1) => STATUS_COMPLETE,
        (0, _) => STATUS_START,
        (i, n) if i + 1 == n => STATUS_END,
        _ => STATUS_CONTINUE,
    }
}

/// Write a packet's header, taking the message-wide fields from `first_header`.
fn write_header<L: Layout>(packet: &mut [u32], first_header: u32, status: u4, payload_len: usize) {
    packet[0]
        .set_nibble(0, L::MESSAGE_TYPE)
        .set_nibble(1, first_header.nibble(1))
        .set_nibble(2, status)
        .set_nibble(3, L::number_of_bytes(payload_len));
    // NOTE: the header octets after the # of bytes field (sysex8's stream id)
    for octet in 2..L::HEADER_BYTES {
        packet[0].set_octet(octet, first_header.octet(octet));
    }
}

/// The payload bytes of one packet.
#[derive(Debug, Clone)]
pub struct PacketPayload<'a, L> {
    packet: &'a [u32],
    index: usize,
    len: usize,
    layout: core::marker::PhantomData<L>,
}

impl<'a, L: Layout> PacketPayload<'a, L> {
    pub fn new(packet: &'a [u32]) -> Self {
        PacketPayload {
            packet,
            index: 0,
            len: packet_payload_len::<L>(packet),
            layout: core::marker::PhantomData,
        }
    }

    /// Skip the rest of the payload.
    fn exhaust(&mut self) {
        self.index = self.len;
    }
}

impl<L: Layout> Iterator for PacketPayload<'_, L> {
    type Item = L::Byte;

    fn next(&mut self) -> Option<Self::Item> {
        self.nth(0)
    }

    /// # Complexity
    ///
    /// O(1)
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        if n >= self.len() {
            self.exhaust();
            return None;
        }
        let octet = read_octet::<L>(self.packet, self.index + n);
        self.index += n + 1;
        Some(L::from_octet(octet))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }

    fn count(self) -> usize {
        self.len()
    }
}

impl<L: Layout> ExactSizeIterator for PacketPayload<'_, L> {
    fn len(&self) -> usize {
        self.len - self.index
    }
}

impl<L: Layout> core::iter::FusedIterator for PacketPayload<'_, L> {}

/// The payload bytes of a whole message in a buffer of type `B`: the payload of each packet
/// in turn.
pub struct Payload<'a, L, B> {
    packets: words::Packets<'a, B>,
    current: PacketPayload<'a, L>,
    len: usize,
}

impl<L: Clone, B> Clone for Payload<'_, L, B> {
    fn clone(&self) -> Self {
        Payload {
            packets: self.packets.clone(),
            current: self.current.clone(),
            len: self.len,
        }
    }
}

impl<L: core::fmt::Debug, B: Buffer> core::fmt::Debug for Payload<'_, L, B> {
    fn fmt(&self, fmt: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        fmt.debug_struct("Payload")
            .field("packets", &self.packets)
            .field("current", &self.current)
            .field("len", &self.len)
            .finish()
    }
}

impl<'a, L: Layout, B: Buffer> Payload<'a, L, B> {
    /// The payload of the message in `words`, which has at least one packet.
    pub fn new(words: Words<'a, B>) -> Self {
        let mut packets = packets::<L, _>(words);
        let first = packets.next().expect("A message has at least one packet");
        Payload {
            packets,
            current: PacketPayload::new(first),
            len: payload_len::<L, _>(words),
        }
    }
}

impl<L: Layout, B: Buffer> Iterator for Payload<'_, L, B> {
    type Item = L::Byte;

    fn next(&mut self) -> Option<Self::Item> {
        self.nth(0)
    }

    /// # Complexity
    ///
    /// O(n), where n is the number of packets skipped.
    fn nth(&mut self, mut n: usize) -> Option<Self::Item> {
        loop {
            let current_len = self.current.len();
            if n < current_len {
                self.len -= n + 1;
                return self.current.nth(n);
            }
            n -= current_len;
            self.len -= current_len;
            // NOTE: exhaust first, so the iterator is finished if there are no more packets
            self.current.exhaust();
            self.current = PacketPayload::new(self.packets.next()?);
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }

    fn count(self) -> usize {
        self.len
    }
}

impl<L: Layout, B: Buffer> ExactSizeIterator for Payload<'_, L, B> {
    fn len(&self) -> usize {
        self.len
    }
}

impl<L: Layout, B: Buffer> core::iter::FusedIterator for Payload<'_, L, B> {}
