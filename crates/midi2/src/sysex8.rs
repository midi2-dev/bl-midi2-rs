#![doc = include_str!("sysex8/README.md")]

use crate::{
    buffer::{Buffer, BufferMut, BufferResize, BufferTryResize, Ump},
    detail::{
        helpers as message_helpers,
        property::{Property, ReadProperty, WriteProperty},
        sysex_splice,
        sysex_ump::{self, Sysex8Layout},
        words::{Words, WordsMut},
        BitOps,
    },
    error::{BufferOverflow, InvalidData},
    traits::{Size, Sysex, SysexInternal, SysexTryResizeError},
    ux::u4,
};

mod generated;
mod packet;

pub use generated::*;
pub use packet::Packet;

pub(crate) const UMP_MESSAGE_TYPE: u8 = 0x5;

const ERR_INVALID_NUMBER_OF_PAYLOAD_BYTES: &str = "Invalid number of payload bytes in packet";
/// The # of bytes field of an unexpected end packet (M2-104-UM §7.8.1).
const NUMBER_OF_BYTES_UNEXPECTED_END: u8 = 0xF;

const ERR_INCONSISTENT_STREAM_ID: &str = "Inconsistent stream id fields across packets";

// ***********************************************************************
// properties

struct ConsistentStatuses;

impl<B: Ump> Property<B> for ConsistentStatuses {
    type Type = ();
}

impl<'a, B: Ump> ReadProperty<'a, B> for ConsistentStatuses {
    fn read(_buffer: &'a B) -> Self::Type {}
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        message_helpers::validate_sysex_group_statuses(
            Words::new(buffer),
            |p| u8::from(p[0].nibble(2)) == 0x0,
            |p| u8::from(p[0].nibble(2)) == 0x1,
            |p| u8::from(p[0].nibble(2)) == 0x2,
            |p| u8::from(p[0].nibble(2)) == 0x3,
            4,
            u4::new(UMP_MESSAGE_TYPE),
        )
    }
}

struct ValidPacketSizes;

impl<B: Ump> Property<B> for ValidPacketSizes {
    type Type = ();
}

impl<'a, B: Ump> ReadProperty<'a, B> for ValidPacketSizes {
    fn read(_buffer: &'a B) -> Self::Type {}
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        // NOTE: an unexpected end packet (# of bytes 0xF) is only valid as an end packet
        // with no data, which the packet validation checks.
        for packet in message_packets(Words::new(buffer)) {
            packet::validate_packet(packet)?;
        }
        Ok(())
    }
}

impl<B: Ump + BufferMut> WriteProperty<B> for ValidPacketSizes {
    fn write(buffer: &mut B, _: Self::Type) {
        for_each_message_packet_mut(buffer, |packet| {
            let sz = packet[0].nibble(3);
            packet[0].set_nibble(3, sz.max(u4::new(1)));
        });
    }
    fn validate(_v: &Self::Type) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {}
}

struct GroupProperty;

impl<B: Ump> Property<B> for GroupProperty {
    type Type = u4;
}

impl<'a, B: Ump> ReadProperty<'a, B> for GroupProperty {
    fn read(buffer: &'a B) -> Self::Type {
        Words::new(buffer).get(0).nibble(1)
    }
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        message_helpers::sysex_group_consistent_groups(
            Words::new(buffer),
            4,
            u4::new(UMP_MESSAGE_TYPE),
        )
    }
}

impl<B: Ump + BufferMut> WriteProperty<B> for GroupProperty {
    fn write(buffer: &mut B, group: Self::Type) {
        message_helpers::set_packet_groups(
            WordsMut::new(buffer),
            4,
            u4::new(UMP_MESSAGE_TYPE),
            group,
        );
    }
    fn validate(_v: &Self::Type) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {
        Default::default()
    }
}

struct StreamIdProperty;

impl<B: Ump> Property<B> for StreamIdProperty {
    type Type = u8;
}

impl<'a, B: Ump> ReadProperty<'a, B> for StreamIdProperty {
    fn read(buffer: &'a B) -> Self::Type {
        stream_id_from_packet(Words::new(buffer).packet(0, 4))
    }
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        let words = Words::new(buffer);
        let stream_id = stream_id_from_packet(words.packet(0, 4));
        if message_packets(words).all(|packet| stream_id_from_packet(packet) == stream_id) {
            Ok(())
        } else {
            Err(InvalidData(ERR_INCONSISTENT_STREAM_ID))
        }
    }
}

impl<B: Ump + BufferMut> WriteProperty<B> for StreamIdProperty {
    fn write(buffer: &mut B, id: Self::Type) {
        for_each_message_packet_mut(buffer, |packet| {
            packet[0].set_octet(2, id);
        });
    }
    fn validate(_v: &Self::Type) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {
        Default::default()
    }
}

fn stream_id_from_packet(packet: &[u32]) -> u8 {
    packet[0].octet(2)
}

/// The packets of the message at the start of `words`.
fn message_packets<B: Buffer>(words: Words<'_, B>) -> impl Iterator<Item = &[u32]> {
    words
        .packets(4)
        .take_while(|packet| u8::from(packet[0].nibble(0)) == UMP_MESSAGE_TYPE)
}

/// Apply `f` to each packet of the message at the start of `buffer`.
fn for_each_message_packet_mut<B: Ump + BufferMut>(buffer: &mut B, mut f: impl FnMut(&mut [u32])) {
    let mut words = WordsMut::new(buffer);
    for index in 0..words.packet_count(4) {
        let packet = words.packet_mut(index, 4);
        if u8::from(packet[0].nibble(0)) != UMP_MESSAGE_TYPE {
            return;
        }
        f(packet);
    }
}

// ***********************************************************************
// trait impls

impl<B: Ump> Size<B> for Sysex8<B> {
    fn size(&self) -> usize {
        Words::new(&self.0)
            .packets(4)
            .position(|p| {
                let status: u8 = p[0].nibble(2).into();
                status == 0x0 || status == 0x3
            })
            .expect("Message is in an invalid state. Couldn't find end packet.")
            * 4
            + 4
    }
}

impl<B: Ump> Sysex8<B> {
    /// Whether the message ends in an unexpected end packet: the sender ran out of data
    /// before the end of the message, and its earlier data might be incomplete
    /// (M2-104-UM §7.8.1).
    ///
    /// The [payload](Sysex::payload) is then the data received before the end.
    /// Changing the payload's size, as setting, splicing, inserting or appending
    /// payload does, makes the message a normal, complete one.
    /// [`set_byte`](Sysex::set_byte) keeps the unexpected end.
    pub fn is_aborted(&self) -> bool {
        let words = self.message_words();
        let last_packet = words.packet(words.packet_count(4) - 1, 4);
        u8::from(last_packet[0].nibble(3)) == NUMBER_OF_BYTES_UNEXPECTED_END
    }

    /// The words of the message, up to the end of its last packet.
    fn message_words_mut(&mut self) -> WordsMut<'_, B>
    where
        B: BufferMut,
    {
        let size = self.size();
        WordsMut::new(&mut self.0).prefix(size)
    }

    /// The words of the message, up to the end of its last packet.
    fn message_words(&self) -> Words<'_, B> {
        Words::new(&self.0).prefix(self.size())
    }
}

impl<B: Ump> Sysex<B> for Sysex8<B> {
    type Byte = u8;
    type PayloadIterator<'a>
        = PayloadIterator<'a, B>
    where
        B: 'a;

    fn payload<'a>(&'a self) -> Self::PayloadIterator<'a>
    where
        B::Unit: 'a,
    {
        PayloadIterator(sysex_ump::Payload::new(self.message_words()))
    }

    fn set_payload<D>(&mut self, data: D)
    where
        D: Iterator<Item = Self::Byte>,
        B: BufferMut + BufferResize,
    {
        self.splice_payload(data, ..);
    }

    fn try_set_payload<D>(&mut self, data: D) -> Result<(), BufferOverflow>
    where
        D: Iterator<Item = Self::Byte>,
        B: BufferMut + BufferTryResize,
    {
        self.try_splice_payload(data, ..)
    }

    fn payload_size(&self) -> usize {
        sysex_ump::payload_len::<Sysex8Layout, _>(self.message_words())
    }

    fn set_byte(&mut self, byte: u8, index: usize)
    where
        B: BufferMut,
    {
        sysex_ump::set_byte::<Sysex8Layout, _>(self.message_words_mut(), index, byte);
    }

    fn splice_payload<D, R>(&mut self, data: D, range: R)
    where
        D: Iterator<Item = Self::Byte>,
        B: BufferMut + BufferResize,
        R: core::ops::RangeBounds<usize>,
    {
        sysex_splice::splice(self, data, range)
    }

    fn try_splice_payload<D, R>(&mut self, data: D, range: R) -> Result<(), BufferOverflow>
    where
        D: Iterator<Item = Self::Byte>,
        B: BufferMut + BufferTryResize,
        R: core::ops::RangeBounds<usize>,
    {
        sysex_splice::try_splice(self, data, range)
    }
}

impl<B: Ump> SysexInternal<B> for Sysex8<B> {
    fn compact(&mut self)
    where
        B: BufferMut,
    {
        sysex_ump::compact::<Sysex8Layout, _>(self.message_words_mut());
    }

    fn resize(&mut self, payload_size: usize)
    where
        B: BufferMut + BufferResize,
    {
        self.0
            .resize(sysex_ump::words_for_payload::<Sysex8Layout>(payload_size));
        sysex_ump::fit_payload::<Sysex8Layout, _>(WordsMut::new(&mut self.0), payload_size, Ok(()))
            .expect("The buffer was resized to fit");
    }

    fn try_resize(&mut self, payload_size: usize) -> Result<(), SysexTryResizeError>
    where
        B: BufferMut + BufferTryResize,
    {
        let resized = self
            .0
            .try_resize(sysex_ump::words_for_payload::<Sysex8Layout>(payload_size));
        sysex_ump::fit_payload::<Sysex8Layout, _>(WordsMut::new(&mut self.0), payload_size, resized)
    }

    fn byte(&self, index: usize) -> u8 {
        sysex_ump::compact_byte::<Sysex8Layout, _>(self.message_words(), index)
    }

    fn write_byte(&mut self, index: usize, byte: u8)
    where
        B: BufferMut,
    {
        sysex_ump::write_compact_byte::<Sysex8Layout, _>(
            &mut self.message_words_mut(),
            index,
            byte,
        );
    }
}

// ***********************************************************************
// payload iterator

/// An iterator over the payload bytes of a [Sysex8] message.
///
/// Custom implementation of [nth](PayloadIterator::nth) has complexity O(n), where n is the
/// number of packets it skips.
pub struct PayloadIterator<'a, B>(sysex_ump::Payload<'a, Sysex8Layout, B>);

impl<B> Clone for PayloadIterator<'_, B> {
    fn clone(&self) -> Self {
        PayloadIterator(self.0.clone())
    }
}

impl<B: Ump> core::fmt::Debug for PayloadIterator<'_, B> {
    fn fmt(&self, fmt: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        fmt.debug_tuple("PayloadIterator").field(&self.0).finish()
    }
}

impl<B: Ump> Iterator for PayloadIterator<'_, B> {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next()
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.0.nth(n)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }

    fn count(self) -> usize {
        self.0.count()
    }
}

impl<B: Ump> ExactSizeIterator for PayloadIterator<'_, B> {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl<B: Ump> core::iter::FusedIterator for PayloadIterator<'_, B> {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::Data;
    use pretty_assertions::assert_eq;

    #[test]
    fn new() {
        assert_eq!(
            Sysex8::<std::vec::Vec<u32>>::new(),
            Sysex8(std::vec![0x5001_0000, 0x0, 0x0, 0x0])
        );
    }

    #[test]
    fn try_new_with_buffer() {
        let mut buffer = [0x0_u32; 16];
        let message = Sysex8::try_new_with_buffer(&mut buffer[..]).unwrap();
        assert_eq!(
            message.data(),
            &[0x5001_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000,]
        );
    }

    #[test]
    fn try_new_with_buffer_undersized_buffer() {
        let mut buffer = [0x0_u32; 2];
        let result = Sysex8::try_new_with_buffer(&mut buffer[..]);
        assert_eq!(result, Err(crate::error::BufferOverflow));
    }

    #[test]
    fn try_new_with_buffer_write_payload() {
        let mut buffer = [0x0_u32; 16];
        let mut message = Sysex8::try_new_with_buffer(&mut buffer[..]).unwrap();
        message.try_set_payload(0..10).unwrap();
        assert_eq!(
            message.data(),
            &[0x500B_0000, 0x0102_0304, 0x0506_0708, 0x0900_0000,][..]
        );
    }

    #[test]
    fn new_with_buffer_buffer_is_zeroed() {
        let mut buffer = (0_u32..4).collect::<std::vec::Vec<u32>>();
        let _ = Sysex8::new_with_buffer(&mut buffer);
        assert_eq!(buffer, std::vec![0x5001_0000, 0x0, 0x0, 0x0]);
    }

    #[test]
    fn new_set_group() {
        use crate::traits::Grouped;

        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_group(ux::u4::new(0xC));

        assert_eq!(message, Sysex8(std::vec![0x5C01_0000, 0x0, 0x0, 0x0]));
    }

    #[test]
    fn try_from_slice() {
        assert_eq!(
            Sysex8::try_from(
                &[
                    0x541E_BB00,
                    0x0102_0304,
                    0x0506_0708,
                    0x090A_0B0C,
                    0x542E_BB0D,
                    0x0E0F_1011,
                    0x1213_1415,
                    0x1617_1819,
                    0x542E_BB1A,
                    0x1B1C_1D1E,
                    0x1F20_2122,
                    0x2324_2526,
                    0x543C_BB27,
                    0x2829_2A2B,
                    0x2C2D_2E2F,
                    0x3031_0000,
                ][..]
            ),
            Ok(Sysex8(
                &[
                    0x541E_BB00,
                    0x0102_0304,
                    0x0506_0708,
                    0x090A_0B0C,
                    0x542E_BB0D,
                    0x0E0F_1011,
                    0x1213_1415,
                    0x1617_1819,
                    0x542E_BB1A,
                    0x1B1C_1D1E,
                    0x1F20_2122,
                    0x2324_2526,
                    0x543C_BB27,
                    0x2829_2A2B,
                    0x2C2D_2E2F,
                    0x3031_0000,
                ][..]
            )),
        );
    }

    #[test]
    fn try_from_slice_invalid_packet_size() {
        assert_eq!(
            Sysex8::try_from(
                &[
                    0x541E_BB00,
                    0x0102_0304,
                    0x0506_0708,
                    0x090A_0B0C,
                    0x542F_BB0D,
                    0x0E0F_1011,
                    0x1213_1415,
                    0x1617_1819,
                    0x542E_BB1A,
                    0x1B1C_1D1E,
                    0x1F20_2122,
                    0x2324_2526,
                    0x543C_BB27,
                    0x2829_2A2B,
                    0x2C2D_2E2F,
                    0x3031_0000,
                ][..]
            ),
            Err(crate::error::InvalidData(
                ERR_INVALID_NUMBER_OF_PAYLOAD_BYTES
            )),
        );
    }

    #[test]
    fn try_from_slice_inconsistent_groups() {
        assert_eq!(
            Sysex8::try_from(
                &[
                    0x541E_BB00,
                    0x0102_0304,
                    0x0506_0708,
                    0x090A_0B0C,
                    0x512E_BB0D,
                    0x0E0F_1011,
                    0x1213_1415,
                    0x1617_1819,
                    0x542E_BB1A,
                    0x1B1C_1D1E,
                    0x1F20_2122,
                    0x2324_2526,
                    0x543C_BB27,
                    0x2829_2A2B,
                    0x2C2D_2E2F,
                    0x3031_0000,
                ][..]
            ),
            Err(crate::error::InvalidData(
                crate::detail::helpers::ERR_INCONSISTENT_GROUPS
            )),
        );
    }

    #[test]
    fn try_from_slice_inconsistent_stream_id() {
        assert_eq!(
            Sysex8::try_from(
                &[
                    0x541E_BB00,
                    0x0102_0304,
                    0x0506_0708,
                    0x090A_0B0C,
                    0x542E_CC0D,
                    0x0E0F_1011,
                    0x1213_1415,
                    0x1617_1819,
                    0x542E_BB1A,
                    0x1B1C_1D1E,
                    0x1F20_2122,
                    0x2324_2526,
                    0x543C_BB27,
                    0x2829_2A2B,
                    0x2C2D_2E2F,
                    0x3031_0000,
                ][..]
            ),
            Err(crate::error::InvalidData(ERR_INCONSISTENT_STREAM_ID,)),
        );
    }

    #[test]
    fn try_from_slice_expected_start() {
        assert_eq!(
            Sysex8::try_from(
                &[
                    0x540E_BB00,
                    0x0102_0304,
                    0x0506_0708,
                    0x090A_0B0C,
                    0x542E_BB0D,
                    0x0E0F_1011,
                    0x1213_1415,
                    0x1617_1819,
                    0x542E_BB1A,
                    0x1B1C_1D1E,
                    0x1F20_2122,
                    0x2324_2526,
                    0x543C_BB27,
                    0x2829_2A2B,
                    0x2C2D_2E2F,
                    0x3031_0000,
                ][..]
            ),
            Err(crate::error::InvalidData(
                crate::detail::helpers::ERR_SYSEX_EXPECTED_BEGIN
            )),
        );
    }

    #[test]
    fn try_from_slice_expected_continue() {
        assert_eq!(
            Sysex8::try_from(
                &[
                    0x541E_BB00,
                    0x0102_0304,
                    0x0506_0708,
                    0x090A_0B0C,
                    0x541E_BB0D,
                    0x0E0F_1011,
                    0x1213_1415,
                    0x1617_1819,
                    0x542E_BB1A,
                    0x1B1C_1D1E,
                    0x1F20_2122,
                    0x2324_2526,
                    0x543C_BB27,
                    0x2829_2A2B,
                    0x2C2D_2E2F,
                    0x3031_0000,
                ][..]
            ),
            Err(crate::error::InvalidData(
                crate::detail::helpers::ERR_SYSEX_EXPECTED_CONTINUE
            )),
        );
    }

    #[test]
    fn try_from_slice_expected_end() {
        assert_eq!(
            Sysex8::try_from(
                &[
                    0x541E_BB00,
                    0x0102_0304,
                    0x0506_0708,
                    0x090A_0B0C,
                    0x542E_BB0D,
                    0x0E0F_1011,
                    0x1213_1415,
                    0x1617_1819,
                    0x542E_BB1A,
                    0x1B1C_1D1E,
                    0x1F20_2122,
                    0x2324_2526,
                    0x542C_BB27,
                    0x2829_2A2B,
                    0x2C2D_2E2F,
                    0x3031_0000,
                ][..]
            ),
            Err(crate::error::InvalidData(
                crate::detail::helpers::ERR_SYSEX_EXPECTED_END
            )),
        );
    }

    #[test]
    fn try_from_slice_expected_complete() {
        assert_eq!(
            Sysex8::try_from(&[0x541C_BB00, 0x0102_0304, 0x0506_0708, 0x090A_0B00,][..]),
            Err(crate::error::InvalidData(
                crate::detail::helpers::ERR_SYSEX_EXPECTED_COMPLETE
            )),
        );
    }

    #[test]
    fn group() {
        use crate::Grouped;

        assert_eq!(
            Sysex8::try_from(
                &[
                    0x541E_BB00,
                    0x0102_0304,
                    0x0506_0708,
                    0x090A_0B0C,
                    0x542E_BB0D,
                    0x0E0F_1011,
                    0x1213_1415,
                    0x1617_1819,
                    0x542E_BB1A,
                    0x1B1C_1D1E,
                    0x1F20_2122,
                    0x2324_2526,
                    0x543C_BB27,
                    0x2829_2A2B,
                    0x2C2D_2E2F,
                    0x3031_0000,
                ][..]
            )
            .unwrap()
            .group(),
            ux::u4::new(0x4),
        );
    }

    #[test]
    fn stream_id() {
        assert_eq!(
            Sysex8::try_from(
                &[
                    0x541E_BB00,
                    0x0102_0304,
                    0x0506_0708,
                    0x090A_0B0C,
                    0x542E_BB0D,
                    0x0E0F_1011,
                    0x1213_1415,
                    0x1617_1819,
                    0x542E_BB1A,
                    0x1B1C_1D1E,
                    0x1F20_2122,
                    0x2324_2526,
                    0x543C_BB27,
                    0x2829_2A2B,
                    0x2C2D_2E2F,
                    0x3031_0000,
                ][..]
            )
            .unwrap()
            .stream_id(),
            0xBB,
        );
    }

    #[test]
    fn payload() {
        assert_eq!(
            Sysex8::try_from(
                &[
                    0x541E_BB00,
                    0x0102_0304,
                    0x0506_0708,
                    0x090A_0B0C,
                    0x542E_BB0D,
                    0x0E0F_1011,
                    0x1213_1415,
                    0x1617_1819,
                    0x542E_BB1A,
                    0x1B1C_1D1E,
                    0x1F20_2122,
                    0x2324_2526,
                    0x543C_BB27,
                    0x2829_2A2B,
                    0x2C2D_2E2F,
                    0x3031_0000,
                ][..]
            )
            .unwrap()
            .payload()
            .collect::<std::vec::Vec<u8>>(),
            std::vec![
                0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D,
                0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B,
                0x1C, 0x1D, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x29,
                0x2A, 0x2B, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31
            ]
        );
    }

    #[test]
    fn payload_nth() {
        let message = Sysex8::try_from(
            &[
                0x541E_BB00,
                0x0102_0304,
                0x0506_0708,
                0x090A_0B0C,
                0x542E_BB0D,
                0x0E0F_1011,
                0x1213_1415,
                0x1617_1819,
                0x542E_BB1A,
                0x1B1C_1D1E,
                0x1F20_2122,
                0x2324_2526,
                0x543C_BB27,
                0x2829_2A2B,
                0x2C2D_2E2F,
                0x3031_0000,
            ][..],
        )
        .unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.len(), 50);
        assert_eq!(payload.nth(13), Some(0x0D));
        assert_eq!(payload.len(), 36);
        assert_eq!(payload.nth(11), Some(0x19));
        assert_eq!(payload.len(), 24);
        assert_eq!(payload.nth(11), Some(0x25));
        assert_eq!(payload.len(), 12);
        assert_eq!(payload.nth(4), Some(0x2A));
        assert_eq!(payload.len(), 7);
        assert_eq!(payload.nth(5), Some(0x30));
        assert_eq!(payload.len(), 1);
        assert_eq!(payload.next(), Some(0x31));
        assert_eq!(payload.len(), 0);
        assert_eq!(payload.next(), None);
    }

    #[test]
    fn payload_nth_non_contiguous_payload() {
        let message = Sysex8::try_from(
            &[
                // empty
                0x5411_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x5422_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x5423_BB01,
                0x0200_0000,
                0x0000_0000,
                0x0000_0000,
                // empty
                0x5421_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                // empty
                0x5421_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x5424_BB03,
                0x0405_0000,
                0x0000_0000,
                0x0000_0000,
                0x5425_BB06,
                0x0708_0900,
                0x0000_0000,
                0x0000_0000,
                0x5426_BB0A,
                0x0B0C_0D0E,
                0x0000_0000,
                0x0000_0000,
                0x5427_BB0F,
                0x1011_1213,
                0x1400_0000,
                0x0000_0000,
                0x5428_BB15,
                0x1617_1819,
                0x1A1B_0000,
                0x0000_0000,
                0x5429_BB1C,
                0x1D1E_1F20,
                0x2122_2300,
                0x0000_0000,
                0x542A_BB24,
                0x2526_2728,
                0x292A_2B2C,
                0x0000_0000,
                0x5436_BB2D,
                0x2E2F_3031,
                0x0000_0000,
                0x0000_0000,
            ][..],
        )
        .unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.len(), 50);
        assert_eq!(payload.nth(13), Some(0x0D));
        assert_eq!(payload.len(), 36);
        assert_eq!(payload.nth(11), Some(0x19));
        assert_eq!(payload.len(), 24);
        assert_eq!(payload.nth(11), Some(0x25));
        assert_eq!(payload.len(), 12);
        assert_eq!(payload.nth(4), Some(0x2A));
        assert_eq!(payload.len(), 7);
        assert_eq!(payload.nth(5), Some(0x30));
        assert_eq!(payload.len(), 1);
        assert_eq!(payload.next(), Some(0x31));
        assert_eq!(payload.len(), 0);
        assert_eq!(payload.next(), None);
    }

    #[test]
    fn payload_next_non_contiguous_payload() {
        let message = Sysex8::try_from(
            &[
                // empty
                0x5411_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x5422_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x5423_BB01,
                0x0200_0000,
                0x0000_0000,
                0x0000_0000,
                // empty
                0x5421_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                // empty
                0x5421_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x5424_BB03,
                0x0405_0000,
                0x0000_0000,
                0x0000_0000,
                0x5425_BB06,
                0x0708_0900,
                0x0000_0000,
                0x0000_0000,
                0x5426_BB0A,
                0x0B0C_0D0E,
                0x0000_0000,
                0x0000_0000,
                0x5427_BB0F,
                0x1011_1213,
                0x1400_0000,
                0x0000_0000,
                0x5428_BB15,
                0x1617_1819,
                0x1A1B_0000,
                0x0000_0000,
                0x5429_BB1C,
                0x1D1E_1F20,
                0x2122_2300,
                0x0000_0000,
                0x542A_BB24,
                0x2526_2728,
                0x292A_2B2C,
                0x0000_0000,
                0x5436_BB2D,
                0x2E2F_3031,
                0x0000_0000,
                0x0000_0000,
            ][..],
        )
        .unwrap();
        let mut payload = message.payload();
        for i in 0..50 {
            assert_eq!(payload.len(), 50 - i);
            assert_eq!(payload.next(), Some(i as u8));
        }
    }

    #[test]
    fn collect_payload_non_contiguous() {
        let message = Sysex8::try_from(
            &[
                // empty
                0x5411_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x5422_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x5423_BB01,
                0x0200_0000,
                0x0000_0000,
                0x0000_0000,
                // empty
                0x5421_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                // empty
                0x5421_BB00,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x5424_BB03,
                0x0405_0000,
                0x0000_0000,
                0x0000_0000,
                0x5425_BB06,
                0x0708_0900,
                0x0000_0000,
                0x0000_0000,
                0x5426_BB0A,
                0x0B0C_0D0E,
                0x0000_0000,
                0x0000_0000,
                0x5427_BB0F,
                0x1011_1213,
                0x1400_0000,
                0x0000_0000,
                0x5428_BB15,
                0x1617_1819,
                0x1A1B_0000,
                0x0000_0000,
                0x5429_BB1C,
                0x1D1E_1F20,
                0x2122_2300,
                0x0000_0000,
                0x542A_BB24,
                0x2526_2728,
                0x292A_2B2C,
                0x0000_0000,
                0x5436_BB2D,
                0x2E2F_3031,
                0x0000_0000,
                0x0000_0000,
            ][..],
        )
        .unwrap();
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
                23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43,
                44, 45, 46, 47, 48, 49,
            ]
        );
    }

    #[test]
    fn set_payload() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        assert_eq!(
            message,
            Sysex8(std::vec![
                0x501E_0000,
                0x0102_0304,
                0x0506_0708,
                0x090A_0B0C,
                0x5038_000D,
                0x0E0F_1011,
                0x1213_0000,
                0x0000_0000,
            ]),
        );
    }

    #[test]
    fn set_rubbish_payload() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(RubbishPayloadIterator::new());
        assert_eq!(
            message,
            Sysex8(std::vec![
                0x501E_0000,
                0x0102_0304,
                0x0506_0708,
                0x090A_0B0C,
                0x502E_000D,
                0x0E0F_1011,
                0x1213_1415,
                0x1617_1819,
                0x502E_001A,
                0x1B1C_1D1E,
                0x1F20_2122,
                0x2324_2526,
                0x503C_0027,
                0x2829_2A2B,
                0x2C2D_2E2F,
                0x3031_0000,
            ]),
        );
    }

    #[test]
    fn set_rubbish_payload_to_fixed_size_buffer() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex8::<[u32; 16]>::new();
        assert_eq!(
            message.try_set_payload(RubbishPayloadIterator::new()),
            Ok(())
        );
        assert_eq!(
            message,
            Sysex8([
                0x501E_0000,
                0x0102_0304,
                0x0506_0708,
                0x090A_0B0C,
                0x502E_000D,
                0x0E0F_1011,
                0x1213_1415,
                0x1617_1819,
                0x502E_001A,
                0x1B1C_1D1E,
                0x1F20_2122,
                0x2324_2526,
                0x503C_0027,
                0x2829_2A2B,
                0x2C2D_2E2F,
                0x3031_0000,
            ]),
        );
    }

    #[test]
    fn set_and_reset_payload_decreasing() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..30);
        message.set_payload(0..20);
        assert_eq!(
            message,
            Sysex8(std::vec![
                0x501E_0000,
                0x0102_0304,
                0x0506_0708,
                0x090A_0B0C,
                0x5038_000D,
                0x0E0F_1011,
                0x1213_0000,
                0x0000_0000,
            ]),
        );
    }

    #[test]
    fn set_and_reset_payload_fixed_size_buffer() {
        let mut message = Sysex8::<[u32; 13]>::new();
        assert_eq!(message.try_set_payload(0..30), Ok(()));
        assert_eq!(message.try_set_payload(0..20), Ok(()));
        assert_eq!(
            message.data(),
            &[
                0x501E_0000,
                0x0102_0304,
                0x0506_0708,
                0x090A_0B0C,
                0x5038_000D,
                0x0E0F_1011,
                0x1213_0000,
                0x0000_0000,
            ],
        );
    }

    #[test]
    fn insert_payload() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.insert_payload(0..10, 10);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x8, 0x9, 0x0, 0x1, 0x2, 0x3, 0x4, 0x5,
                0x6, 0x7, 0x8, 0x9, 0xA, 0xB, 0xC, 0xD, 0xE, 0xF, 0x10, 0x11, 0x12, 0x13,
            ]
        );
    }

    #[test]
    fn insert_rubbish_payload() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.insert_payload(RubbishPayloadIterator::new(), 10);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
                16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36,
                37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 10, 11, 12, 13, 14, 15, 16, 17,
                18, 19
            ]
        );
    }

    #[test]
    fn insert_rubbish_payload_front() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.insert_payload(RubbishPayloadIterator::new(), 0);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
                23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43,
                44, 45, 46, 47, 48, 49, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                17, 18, 19,
            ]
        );
    }

    #[test]
    fn insert_rubbish_payload_back() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.insert_payload(RubbishPayloadIterator::new(), 20);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 0, 1, 2, 3,
                4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
                26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46,
                47, 48, 49,
            ]
        );
    }

    #[test]
    fn set_payload_to_fixed_size_buffer_with_overflow() {
        let mut message = Sysex8::<[u32; 16]>::new();
        assert_eq!(
            message.try_set_payload(0..60),
            Err(crate::error::BufferOverflow)
        );
    }

    #[test]
    fn default_constructed_message() {
        assert_eq!(
            Sysex8::<std::vec::Vec<u32>>::new(),
            Sysex8(std::vec![0x5001_0000, 0x0, 0x0, 0x0,])
        );
    }

    #[test]
    fn payload_of_empty_message() {
        let message = Sysex8::<std::vec::Vec<u32>>::new();
        let payload = message.payload().collect::<std::vec::Vec<u8>>();
        assert_eq!(payload, std::vec::Vec::<u8>::new());
    }

    #[test]
    fn packets() {
        use crate::Packets;

        let message = Sysex8::try_from(
            &[
                0x501E_0000,
                0x0102_0304,
                0x0506_0708,
                0x090A_0B0C,
                0x502E_000D,
                0x0E0F_1011,
                0x1213_1415,
                0x1617_1819,
                0x502E_001A,
                0x1B1C_1D1E,
                0x1F20_2122,
                0x2324_2526,
                0x503C_0027,
                0x2829_2A2B,
                0x2C2D_2E2F,
                0x3031_0000,
            ][..],
        )
        .unwrap();

        let mut packets = message.packets();
        assert_eq!(
            &*packets.next().unwrap(),
            &[0x501E_0000, 0x0102_0304, 0x0506_0708, 0x090A_0B0C,][..]
        );
        assert_eq!(
            &*packets.next().unwrap(),
            &[0x502E_000D, 0x0E0F_1011, 0x1213_1415, 0x1617_1819,][..]
        );
        assert_eq!(
            &*packets.next().unwrap(),
            &[0x502E_001A, 0x1B1C_1D1E, 0x1F20_2122, 0x2324_2526,][..]
        );
        assert_eq!(
            &*packets.next().unwrap(),
            &[0x503C_0027, 0x2829_2A2B, 0x2C2D_2E2F, 0x3031_0000,][..]
        );
        assert_eq!(packets.next(), None);
    }

    #[test]
    fn packets_empty() {
        use crate::Packets;

        let message = Sysex8::<[u32; 4]>::new();
        let mut packets = message.packets();
        assert_eq!(&*packets.next().unwrap(), &[0x5001_0000, 0x0, 0x0, 0x0][..]);
        assert_eq!(packets.next(), None);
    }

    #[test]
    fn reformat_empty_packet_is_noop() {
        let mut message = Sysex8(std::vec![
            0x5001_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
        ]);
        message.compact();
        assert_eq!(
            message.data(),
            &[0x5001_BB00, 0x0000_0000, 0x0000_0000, 0x0000_0000,]
        );
    }

    #[test]
    fn reformat_complete_packet_is_noop() {
        let mut message = Sysex8(std::vec![
            0x5003_BB00,
            0x0100_0000,
            0x0000_0000,
            0x0000_0000,
        ]);
        message.compact();
        assert_eq!(
            message.data(),
            &[0x5003_BB00, 0x0100_0000, 0x0000_0000, 0x0000_0000,]
        );
    }

    #[test]
    fn reformat_two_empty_packets_to_one_empty_packet() {
        let mut message = Sysex8(std::vec![
            0x5011_BB00,
            0x0100_0000,
            0x0000_0000,
            0x0000_0000,
            0x5031_BB00,
            0x0100_0000,
            0x0000_0000,
            0x0000_0000,
        ]);
        message.compact();
        // NOTE: the unused bytes are reserved, and are zeroed (M2-104-UM §7.8).
        assert_eq!(
            message.data(),
            &[0x5001_BB00, 0x0000_0000, 0x0000_0000, 0x0000_0000,]
        );
    }

    #[test]
    fn empty_packet_is_compact() {
        assert!(sysex_ump::is_compact::<Sysex8Layout, _>(Words::new(
            &&[0x5001_BB00_u32, 0x0000_0000, 0x0000_0000, 0x0000_0000,][..]
        )))
    }

    #[test]
    fn two_empty_packets_are_not_compact() {
        assert!(!sysex_ump::is_compact::<Sysex8Layout, _>(Words::new(
            &&[
                0x5011_BB00_u32,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x5031_BB00_u32,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
            ][..]
        )))
    }

    #[test]
    fn non_full_complete_message_is_compact() {
        assert!(sysex_ump::is_compact::<Sysex8Layout, _>(Words::new(
            &&[0x5002_BB00_u32, 0x0000_0000, 0x0000_0000, 0x0000_0000,][..]
        )))
    }

    #[test]
    fn two_full_packets_is_compact() {
        assert!(sysex_ump::is_compact::<Sysex8Layout, _>(Words::new(
            &&[
                0x501E_BB00_u32,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x503E_BB00_u32,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
            ][..]
        )))
    }

    #[test]
    fn non_full_start_is_not_compact() {
        assert!(!sysex_ump::is_compact::<Sysex8Layout, _>(Words::new(
            &&[
                0x5012_BB00_u32,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x503E_BB00_u32,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
            ][..]
        )))
    }

    #[test]
    fn compact_non_contiguous_payload() {
        let mut message = Sysex8(std::vec![
            0x5412_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x5423_BB01,
            0x0200_0000,
            0x0000_0000,
            0x0000_0000,
            // empty
            0x5421_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            // empty
            0x5421_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x5424_BB03,
            0x0405_0000,
            0x0000_0000,
            0x0000_0000,
            0x5425_BB06,
            0x0708_0900,
            0x0000_0000,
            0x0000_0000,
            // empty
            0x5421_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x5426_BB0A,
            0x0B0C_0D0E,
            0x0000_0000,
            0x0000_0000,
            // empty
            0x5421_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            // empty
            0x5421_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            // empty
            0x5421_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x5427_BB0F,
            0x1011_1213,
            0x1400_0000,
            0x0000_0000,
            0x5428_BB15,
            0x1617_1819,
            0x1A1B_0000,
            0x0000_0000,
            0x5429_BB1C,
            0x1D1E_1F20,
            0x2122_2300,
            0x0000_0000,
            0x542A_BB24,
            0x2526_2728,
            0x292A_2B2C,
            0x0000_0000,
            0x5436_BB2D,
            0x2E2F_3031,
            0x0000_0000,
            0x0000_0000,
        ]);
        message.compact();
        assert_eq!(
            message.data(),
            &[
                0x541E_BB00,
                0x0102_0304,
                0x0506_0708,
                0x090A_0B0C,
                0x542E_BB0D,
                0x0E0F_1011,
                0x1213_1415,
                0x1617_1819,
                0x542E_BB1A,
                0x1B1C_1D1E,
                0x1F20_2122,
                0x2324_2526,
                0x543C_BB27,
                0x2829_2A2B,
                0x2C2D_2E2F,
                0x3031_0000,
            ]
        );
    }

    #[test]
    fn set_byte_non_compact_payload() {
        let mut message = Sysex8(std::vec![
            // empty
            0x5411_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x5422_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x5423_BB01,
            0x0200_0000,
            0x0000_0000,
            0x0000_0000,
            // empty
            0x5421_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            // empty
            0x5421_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x5424_BB03,
            0x0405_0000,
            0x0000_0000,
            0x0000_0000,
            0x5425_BB06,
            0x0708_0900,
            0x0000_0000,
            0x0000_0000,
            0x5426_BB0A,
            0x0B0C_0D0E,
            0x0000_0000,
            0x0000_0000,
            0x5427_BB0F,
            0x1011_1213,
            0x1400_0000,
            0x0000_0000,
            0x5428_BB15,
            0x1617_1819,
            0x1A1B_0000,
            0x0000_0000,
            0x5429_BB1C,
            0x1D1E_1F20,
            0x2122_2300,
            0x0000_0000,
            0x542A_BB24,
            0x2526_2728,
            0x292A_2B2C,
            0x0000_0000,
            0x5436_BB2D,
            0x2E2F_3031,
            0x0000_0000,
            0x0000_0000,
        ]);
        message.set_byte(0xFF, 0);
        message.set_byte(0xFE, 10);
        message.set_byte(0xFD, 20);
        message.set_byte(0xFC, 30);

        let payload = message.payload().collect::<std::vec::Vec<u8>>();
        assert_eq!(payload[0], 0xFF);
        assert_eq!(payload[10], 0xFE);
        assert_eq!(payload[20], 0xFD);
        assert_eq!(payload[30], 0xFC);
    }

    #[test]
    fn append_byte() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        for i in 0u8..20 {
            message.append_byte(i);
        }
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 0, 1, 2, 3,
                4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
            ],
        );
    }

    #[test]
    fn append_payload() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.append_payload(0..20);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 0, 1, 2, 3,
                4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
            ],
        );
    }

    #[test]
    fn try_append_payload() {
        let mut message = Sysex8::<[u32; 16]>::new();
        message.try_set_payload(0..20).unwrap();
        message.try_append_payload(0..20).unwrap();
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 0, 1, 2, 3,
                4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
            ],
        );
    }

    #[test]
    fn try_append_payload_fail() {
        let mut message = Sysex8::<[u32; 15]>::new();
        message.try_set_payload(0..20).unwrap();
        assert_eq!(
            message.try_append_payload(0..20),
            Err(crate::error::BufferOverflow)
        );
        // NOTE: on overflow the payload is left empty
        assert_eq!(message.data(), &[0x5001_0000, 0x0, 0x0, 0x0]);
    }

    #[test]
    fn fill_and_empty_payload_then_payload_size_should_be_zero() {
        let mut message = Sysex8::<[u32; 16]>::new();
        message.try_set_payload(0..40).unwrap();
        message.try_set_payload(core::iter::empty()).unwrap();
        assert_eq!(message.payload_size(), 0);
    }

    #[test]
    fn splice_payload_inserted_data_exceeds_replaced() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.splice_payload(core::iter::repeat_n(0x6_u8, 10), 5..10);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0, 1, 2, 3, 4, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 10, 11, 12, 13, 14, 15, 16, 17, 18,
                19,
            ],
        );
    }

    #[test]
    fn splice_payload_inserted_data_less_than_replaced() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.splice_payload(core::iter::repeat_n(0x6_u8, 3), 5..10);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![0, 1, 2, 3, 4, 6, 6, 6, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,],
        );
    }

    #[test]
    fn splice_payload_inserted_data_equal_in_length_to_replaced() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.splice_payload(core::iter::repeat_n(0x6_u8, 5), 5..10);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![0, 1, 2, 3, 4, 6, 6, 6, 6, 6, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,],
        );
    }

    #[test]
    fn splice_rubbish_payload() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.splice_payload(RubbishPayloadIterator::new(), 5..10);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0, 1, 2, 3, 4, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
                19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39,
                40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
            ],
        );
    }

    #[test]
    fn splice_rubbish_payload_at_the_end() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.splice_payload(RubbishPayloadIterator::new(), 15..20);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
                11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
                32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
            ],
        );
    }

    #[test]
    fn splice_rubbish_payload_at_the_start() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.splice_payload(RubbishPayloadIterator::new(), 0..5);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
                23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43,
                44, 45, 46, 47, 48, 49, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
            ],
        );
    }

    #[test]
    fn set_stream_id() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..20);
        message.set_stream_id(0xBB);
        assert_eq!(
            message.data(),
            &[
                0x501E_BB00,
                0x0102_0304,
                0x0506_0708,
                0x090A_0B0C,
                0x5038_BB0D,
                0x0E0F_1011,
                0x1213_0000,
                0x0000_0000,
            ]
        );
    }

    #[test]
    fn shrinking_payload_zeroes_unused_bytes_of_complete_packet() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(1..10);
        message.set_payload(1..3);
        assert_eq!(message.data(), &[0x5003_0001, 0x0200_0000, 0x0, 0x0]);
    }

    const UMP_30_BYTE_PAYLOAD: [u32; 12] = [
        0x541E_BB00,
        0x0102_0304,
        0x0506_0708,
        0x090A_0B0C,
        0x542E_BB0D,
        0x0E0F_1011,
        0x1213_1415,
        0x1617_1819,
        0x5435_BB1A,
        0x1B1C_1D00,
        0x0000_0000,
        0x0000_0000,
    ];

    #[test]
    fn payload_nth_to_start_of_next_packet() {
        let message = Sysex8::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.nth(13), Some(0x0D));
        assert_eq!(payload.len(), 16);
    }

    #[test]
    fn payload_nth_from_offset_to_start_of_next_packet() {
        let message = Sysex8::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.next(), Some(0x00));
        assert_eq!(payload.nth(12), Some(0x0D));
        assert_eq!(payload.len(), 16);
    }

    #[test]
    fn payload_over_exhaustive_nth_then_nth() {
        let message = Sysex8::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.nth(30), None);
        assert_eq!(payload.nth(1), None);
        assert_eq!(payload.len(), 0);
    }

    #[test]
    fn payload_next_after_exhaustive_nth() {
        let message = Sysex8::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.nth(29), Some(0x1D));
        assert_eq!(payload.next(), None);
        assert_eq!(payload.len(), 0);
    }

    #[test]
    fn payload_size_hint() {
        let message = Sysex8::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.size_hint(), (30, Some(30)));
        payload.nth(4);
        assert_eq!(payload.size_hint(), (25, Some(25)));
    }

    #[test]
    fn payload_count() {
        let message = Sysex8::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        payload.nth(4);
        assert_eq!(payload.count(), 25);
    }

    #[test]
    fn debug() {
        let message = Sysex8::<std::vec::Vec<u32>>::new();
        assert_eq!(
            std::format!("{message:?}"),
            "Sysex8([0x50010000, 0x00000000, 0x00000000, 0x00000000])"
        );
    }

    #[test]
    fn append_payload_to_message_with_short_continue_packet() {
        let buffer = [
            0x501E_0000_u32,
            0x0102_0304,
            0x0506_0708,
            0x090A_0B0C,
            0x5023_000D,
            0x0E00_0000,
            0x0000_0000,
            0x0000_0000,
            0x5032_000F,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
        ];
        use crate::traits::RebufferInto;
        let mut message: Sysex8<std::vec::Vec<u32>> =
            Sysex8::try_from(&buffer[..]).unwrap().rebuffer_into();
        message.insert_payload(16..18, 16);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            (0..18).collect::<std::vec::Vec<u8>>(),
        );
    }

    #[test]
    fn payload_nth_across_packets_to_start_of_packet() {
        let message = Sysex8::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.nth(26), Some(0x1A));
        assert_eq!(payload.len(), 3);
    }

    #[test]
    fn growing_payload_keeps_stream_id_in_new_packets() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_stream_id(0xBB);
        message.set_payload(0..20);
        assert_eq!(
            message.data(),
            &[
                0x501E_BB00,
                0x0102_0304,
                0x0506_0708,
                0x090A_0B0C,
                0x5038_BB0D,
                0x0E0F_1011,
                0x1213_0000,
                0x0000_0000,
            ]
        );
        assert_eq!(
            Sysex8::try_from(message.data()).map(|m| m.stream_id()),
            Ok(0xBB)
        );
    }

    #[test]
    fn splice_payload_inclusive_range() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..5);
        message.splice_payload([0xA, 0xB].into_iter(), 1..=3);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![0, 0xA, 0xB, 4]
        );
    }

    #[test]
    fn splice_payload_excluded_start_bound() {
        use core::ops::Bound;
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..5);
        message.splice_payload(
            [0xA, 0xB].into_iter(),
            (Bound::Excluded(1), Bound::Excluded(4)),
        );
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            std::vec![0, 1, 0xA, 0xB, 4]
        );
    }

    #[test]
    #[should_panic(expected = "after the payload")]
    fn splice_payload_range_past_the_end() {
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..5);
        message.splice_payload(core::iter::empty(), 3..6);
    }

    #[test]
    #[should_panic(expected = "after its end")]
    fn splice_payload_range_start_after_end() {
        use core::ops::Bound;
        let mut message = Sysex8::<std::vec::Vec<u32>>::new();
        message.set_payload(0..5);
        message.splice_payload(
            core::iter::empty(),
            (Bound::Included(3), Bound::Excluded(2)),
        );
    }

    #[test]
    fn try_from_slice_followed_by_other_data() {
        assert_eq!(
            Sysex8::try_from(&[0x5001_0000, 0x0, 0x0, 0x0, 0x40FF_FFFF, 0xFFFF_FFFF][..])
                .map(|message| message.data().len()),
            Ok(4),
        );
    }

    const ABORTED_MESSAGE: [u32; 8] = [
        0x541E_BB00,
        0x0102_0304,
        0x0506_0708,
        0x090A_0B0C,
        0x543F_BB00,
        0x0000_0000,
        0x0000_0000,
        0x0000_0000,
    ];

    #[test]
    fn try_from_aborted_message() {
        let message = Sysex8::try_from(&ABORTED_MESSAGE[..]).unwrap();
        assert!(message.is_aborted());
        assert_eq!(message.data(), &ABORTED_MESSAGE[..]);
    }

    #[test]
    fn aborted_message_payload_is_the_data_before_the_abort() {
        let message = Sysex8::try_from(&ABORTED_MESSAGE[..]).unwrap();
        assert_eq!(message.payload_size(), 13);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u8>>(),
            (0..13).collect::<std::vec::Vec<u8>>(),
        );
    }

    #[test]
    fn complete_message_is_not_aborted() {
        let message = Sysex8::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        assert!(!message.is_aborted());
    }

    #[test]
    fn end_packet_with_only_a_stream_id_is_not_aborted() {
        // NOTE: # of bytes 0x1 ends a message whose earlier data is valid (M2-104-UM §7.8.1)
        let buffer = [
            0x541E_BB00,
            0x0102_0304,
            0x0506_0708,
            0x090A_0B0C,
            0x5431_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
        ];
        let message = Sysex8::try_from(&buffer[..]).unwrap();
        assert!(!message.is_aborted());
        assert_eq!(message.payload_size(), 13);
    }

    #[test]
    fn try_from_abort_in_start_packet() {
        let buffer = [
            0x541F_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x5432_BB00,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
        ];
        assert_eq!(
            Sysex8::try_from(&buffer[..]),
            Err(crate::error::InvalidData(
                ERR_INVALID_NUMBER_OF_PAYLOAD_BYTES
            )),
        );
    }

    #[test]
    fn try_from_abort_in_complete_packet() {
        assert_eq!(
            Sysex8::try_from(&[0x540F_BB00, 0x0, 0x0, 0x0][..]),
            Err(crate::error::InvalidData(
                ERR_INVALID_NUMBER_OF_PAYLOAD_BYTES
            )),
        );
    }

    #[test]
    fn try_from_abort_with_data() {
        let mut buffer = ABORTED_MESSAGE;
        buffer[5] = 0x0100_0000;
        assert_eq!(
            Sysex8::try_from(&buffer[..]),
            Err(crate::error::InvalidData(
                ERR_INVALID_NUMBER_OF_PAYLOAD_BYTES
            )),
        );
    }

    #[test]
    fn try_from_oversized_buffer() {
        let message =
            Sysex8::try_from(&[0x5002_BB01, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0, 0x0][..]).unwrap();
        assert_eq!(message.data(), &[0x5002_BB01, 0x0, 0x0, 0x0]);
    }

    #[test]
    fn editing_the_payload_clears_the_abort() {
        use crate::traits::RebufferInto;
        let mut message: Sysex8<std::vec::Vec<u32>> = Sysex8::try_from(&ABORTED_MESSAGE[..])
            .unwrap()
            .rebuffer_into();
        message.append_payload(13..15);
        assert!(!message.is_aborted());
        assert_eq!(
            message.data(),
            &[
                0x541E_BB00,
                0x0102_0304,
                0x0506_0708,
                0x090A_0B0C,
                0x5433_BB0D,
                0x0E00_0000,
                0x0000_0000,
                0x0000_0000,
            ]
        );
    }

    #[test]
    fn set_byte_keeps_the_abort() {
        use crate::traits::RebufferInto;
        let mut message: Sysex8<std::vec::Vec<u32>> = Sysex8::try_from(&ABORTED_MESSAGE[..])
            .unwrap()
            .rebuffer_into();
        message.set_byte(0xFF, 0);
        assert!(message.is_aborted());
        assert_eq!(message.payload().next(), Some(0xFF));
    }
}
