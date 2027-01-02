#![doc = include_str!("sysex7/README.md")]

use crate::{
    buffer::{
        Buffer, BufferDefault, BufferMut, BufferResize, BufferTryResize, Bytes, SpecialiseU32,
        SpecialiseU8, Ump, UnitPrivate, UNIT_ID_U32, UNIT_ID_U8,
    },
    detail::{
        helpers as message_helpers,
        property::{Property, ReadProperty, WriteProperty},
        sysex_splice,
        sysex_ump::{self, Sysex7Layout},
        units,
        words::{Words, WordsMut},
        BitOps,
    },
    error::{BufferOverflow, InvalidData},
    traits::{MinSize, Size, Sysex, SysexInternal, SysexTryResizeError},
    ux::{u4, u7},
};

mod generated;
mod packet;

pub use generated::*;
pub use packet::Packet;

pub(crate) const UMP_MESSAGE_TYPE: u8 = 0x3;

const ERR_NO_BEGIN_BYTE: &str = "Sysex messages should begin 0xF0";
const ERR_NO_END_BYTE: &str = "Sysex messages should end 0xF7";
const ERR_INVALID_PAYLOAD_BYTE: &str = "Sysex payload bytes should be 7 bit";
const ERR_INVALID_PACKET_SIZE: &str = "Size field can not exceed 6";

const START_BYTE: u8 = 0xF0;
const END_BYTE: u8 = 0xF7;

// ***********************************************************************
// properties

struct Sysex7BytesBeginByte;

impl<B: Buffer> Property<B> for Sysex7BytesBeginByte {
    type Type = ();
}

impl<'a, B: Buffer> ReadProperty<'a, B> for Sysex7BytesBeginByte {
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        match <B::Unit as UnitPrivate>::UNIT_ID {
            UNIT_ID_U8 if buffer.specialise_u8()[0] != START_BYTE => {
                Err(InvalidData(ERR_NO_BEGIN_BYTE))
            }
            UNIT_ID_U8 | UNIT_ID_U32 => Ok(()),
            _ => unreachable!(),
        }
    }
    fn read(_buffer: &'a B) -> Self::Type {}
}

impl<B: Buffer + BufferMut> WriteProperty<B> for Sysex7BytesBeginByte {
    fn write(buffer: &mut B, _: Self::Type) {
        if <B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U8 {
            buffer.specialise_u8_mut()[0] = START_BYTE;
        }
    }
    fn validate(_v: &Self::Type) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {}
}

struct Sysex7BytesEndByte;

impl<B: Buffer> Property<B> for Sysex7BytesEndByte {
    type Type = ();
}

impl<'a, B: Buffer> ReadProperty<'a, B> for Sysex7BytesEndByte {
    fn read(_buffer: &'a B) -> Self::Type {}
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        match <B::Unit as UnitPrivate>::UNIT_ID {
            UNIT_ID_U8 if !buffer.specialise_u8().contains(&END_BYTE) => {
                Err(InvalidData(ERR_NO_END_BYTE))
            }
            UNIT_ID_U8 => Ok(()),
            UNIT_ID_U32 => Ok(()),
            _ => unreachable!(),
        }
    }
}

impl<B: Buffer + BufferMut> WriteProperty<B> for Sysex7BytesEndByte {
    fn write(buffer: &mut B, _: Self::Type) {
        if <B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U8 {
            // NOTE: only written to a new message, which has an empty payload
            buffer.specialise_u8_mut()[1] = END_BYTE;
        }
    }
    fn validate(_v: &Self::Type) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {}
}

struct ConsistentStatuses;

impl<B: Buffer> Property<B> for ConsistentStatuses {
    type Type = ();
}

impl<'a, B: Buffer> ReadProperty<'a, B> for ConsistentStatuses {
    fn read(_buffer: &'a B) -> Self::Type {}
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        if <B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U32 {
            message_helpers::validate_sysex_group_statuses(
                buffer.specialise_u32(),
                |p| u8::from(p[0].nibble(2)) == 0x0,
                |p| u8::from(p[0].nibble(2)) == 0x1,
                |p| u8::from(p[0].nibble(2)) == 0x2,
                |p| u8::from(p[0].nibble(2)) == 0x3,
                2,
                u4::new(UMP_MESSAGE_TYPE),
            )?;
        }
        Ok(())
    }
}

impl<B: Buffer + BufferMut> WriteProperty<B> for ConsistentStatuses {
    fn write(_: &mut B, _: Self::Type) {}
    fn validate(_v: &Self::Type) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {}
}

struct ValidPacketSizes;

impl<B: Buffer> Property<B> for ValidPacketSizes {
    type Type = ();
}

impl<'a, B: Buffer> ReadProperty<'a, B> for ValidPacketSizes {
    fn read(_buffer: &'a B) -> Self::Type {}
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        if <B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U32
            && buffer
                .specialise_u32()
                .packets(2)
                .take_while(|p| u8::from(p[0].nibble(0)) == UMP_MESSAGE_TYPE)
                .any(|p| u8::from(p[0].nibble(3)) > 6)
        {
            Err(InvalidData(ERR_INVALID_PACKET_SIZE))
        } else {
            Ok(())
        }
    }
}

impl<B: Buffer + BufferMut> WriteProperty<B> for ValidPacketSizes {
    fn write(_buffer: &mut B, _v: Self::Type) {}
    fn validate(_v: &Self::Type) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {}
}

/// Every payload byte is 7 bit: its high bit is zero (M2-104-UM §7.7).
///
/// NOTE: validated after the end byte, packet statuses and packet sizes, which bound the
/// payload this checks.
struct ValidPayloadBytes;

impl<B: Buffer> Property<B> for ValidPayloadBytes {
    type Type = ();
}

impl<'a, B: Buffer> ReadProperty<'a, B> for ValidPayloadBytes {
    fn read(_buffer: &'a B) -> Self::Type {}
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        let is_7_bit = |octet: u8| octet & 0x80 == 0;
        let valid = match <B::Unit as UnitPrivate>::UNIT_ID {
            UNIT_ID_U8 => {
                let bytes = buffer.specialise_u8();
                let end = bytes
                    .iter()
                    .position(|b| *b == END_BYTE)
                    .expect("The end byte is validated first");
                bytes[1..end].iter().copied().all(is_7_bit)
            }
            UNIT_ID_U32 => {
                let words = buffer.specialise_u32();
                let message_packets = words
                    .packets(2)
                    .take_while(|packet| u8::from(packet[0].nibble(0)) == UMP_MESSAGE_TYPE)
                    .count();
                sysex_ump::payload_octets::<Sysex7Layout, _>(words.prefix(message_packets * 2))
                    .all(is_7_bit)
            }
            _ => unreachable!(),
        };
        if valid {
            Ok(())
        } else {
            Err(InvalidData(ERR_INVALID_PAYLOAD_BYTE))
        }
    }
}

impl<B: Buffer + BufferMut> WriteProperty<B> for ValidPayloadBytes {
    fn write(_buffer: &mut B, _v: Self::Type) {}
    fn validate(_v: &Self::Type) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {}
}

struct GroupProperty;

impl<B: Buffer> Property<B> for GroupProperty {
    type Type = u4;
}

impl<'a, B: Buffer> ReadProperty<'a, B> for GroupProperty {
    fn read(buffer: &'a B) -> Self::Type {
        if <B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U32 {
            buffer.specialise_u32().get(0).nibble(1)
        } else {
            Default::default()
        }
    }
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        if <B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U32 {
            message_helpers::sysex_group_consistent_groups(
                buffer.specialise_u32(),
                2,
                u4::new(UMP_MESSAGE_TYPE),
            )
        } else {
            Ok(())
        }
    }
}

impl<B: Buffer + BufferMut> WriteProperty<B> for GroupProperty {
    fn write(buffer: &mut B, group: Self::Type) {
        if <B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U32 {
            message_helpers::set_packet_groups(
                buffer.specialise_u32_mut(),
                2,
                u4::new(UMP_MESSAGE_TYPE),
                group,
            );
        }
    }
    fn validate(_v: &Self::Type) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {
        Default::default()
    }
}

#[allow(dead_code)]
struct SysexPayloadPlaceholder;

impl<B: Buffer> Property<B> for SysexPayloadPlaceholder {
    type Type = ();
}

// ***********************************************************************
// conversions between bytes and UMP

impl<A: Bytes, B: Ump + BufferMut + BufferDefault + BufferResize>
    crate::traits::FromBytes<Sysex7<A>> for Sysex7<B>
{
    fn from_bytes(other: Sysex7<A>) -> Self {
        convert(&other, resize, set_payload).expect("Resizable buffers don't overflow")
    }
}

impl<A: Ump, B: Bytes + BufferMut + BufferDefault + BufferResize> crate::traits::FromUmp<Sysex7<A>>
    for Sysex7<B>
{
    fn from_ump(other: Sysex7<A>) -> Self {
        convert(&other, resize, set_payload).expect("Resizable buffers don't overflow")
    }
}

impl<A: Bytes, B: Ump + BufferMut + BufferDefault + BufferTryResize>
    crate::traits::TryFromBytes<Sysex7<A>> for Sysex7<B>
{
    fn try_from_bytes(other: Sysex7<A>) -> Result<Self, BufferOverflow> {
        convert(&other, B::try_resize, |message, payload| {
            message.try_set_payload(payload)
        })
    }
}

impl<A: Ump, B: Bytes + BufferMut + BufferDefault + BufferTryResize>
    crate::traits::TryFromUmp<Sysex7<A>> for Sysex7<B>
{
    fn try_from_ump(other: Sysex7<A>) -> Result<Self, BufferOverflow> {
        convert(&other, B::try_resize, |message, payload| {
            message.try_set_payload(payload)
        })
    }
}

/// `other` in a new message of buffer type `B`, sized by `resize` and with its payload
/// written by `set_payload`.
fn convert<A, B, R, S>(
    other: &Sysex7<A>,
    resize: R,
    set_payload: S,
) -> Result<Sysex7<B>, BufferOverflow>
where
    A: Buffer,
    B: Buffer + BufferMut + BufferDefault,
    R: Fn(&mut B, usize) -> Result<(), BufferOverflow>,
    S: Fn(&mut Sysex7<B>, PayloadIterator<'_, A>) -> Result<(), BufferOverflow>,
{
    let mut buffer = B::default();
    resize(&mut buffer, <Sysex7<B> as MinSize<B>>::MIN_SIZE)?;
    write_properties(&other.0, &mut buffer);
    let mut message = Sysex7(buffer);
    set_payload(&mut message, other.payload())?;
    Ok(message)
}

/// Resize a resizable buffer, as [`convert`] takes it.
fn resize<B: BufferResize>(buffer: &mut B, size: usize) -> Result<(), BufferOverflow> {
    buffer.resize(size);
    Ok(())
}

/// Set the payload of a message with a resizable buffer, as [`convert`] takes it.
fn set_payload<A: Buffer, B: Buffer + BufferMut + BufferResize>(
    message: &mut Sysex7<B>,
    payload: PayloadIterator<'_, A>,
) -> Result<(), BufferOverflow> {
    message.set_payload(payload);
    Ok(())
}

/// Write the properties of a new message to `buffer`, keeping the group of `other`.
fn write_properties<A: Buffer, B: Buffer + BufferMut>(other: &A, buffer: &mut B) {
    type MessageType =
        crate::detail::fields::Constant<crate::detail::fields::MessageTypeError, 0, 31, 28, 0x3>;
    <MessageType as WriteProperty<B>>::write(buffer, ());
    <Sysex7BytesBeginByte as WriteProperty<B>>::write(buffer, ());
    <Sysex7BytesEndByte as WriteProperty<B>>::write(buffer, ());
    <ConsistentStatuses as WriteProperty<B>>::write(buffer, ());
    <ValidPacketSizes as WriteProperty<B>>::write(buffer, ());
    <GroupProperty as WriteProperty<B>>::write(
        buffer,
        <GroupProperty as ReadProperty<A>>::read(other),
    );
}
// ***********************************************************************
// trait impls

impl<B: Buffer> Size<B> for Sysex7<B> {
    fn size(&self) -> usize {
        match <B::Unit as UnitPrivate>::UNIT_ID {
            UNIT_ID_U8 => {
                self.0
                    .specialise_u8()
                    .iter()
                    .position(|b| *b == END_BYTE)
                    .expect("Message is in an invalid state. No end byte.")
                    + 1
            }
            UNIT_ID_U32 => {
                self.0
                    .specialise_u32()
                    .packets(2)
                    .position(|p| {
                        let status: u8 = p[0].nibble(2).into();
                        status == 0x0 || status == 0x3
                    })
                    .expect("Message is in an invalid state. Couldn't find end packet.")
                    * 2
                    + 2
            }
            _ => unreachable!(),
        }
    }
}

impl<B: Buffer> Sysex7<B> {
    /// The payload bytes of a bytes message.
    fn payload_bytes(&self) -> &[u8] {
        let data = &self.0.specialise_u8()[..self.size()];
        &data[1..data.len() - 1]
    }

    /// The words of a UMP message, up to the end of its last packet.
    fn message_words(&self) -> Words<'_, B> {
        self.0.specialise_u32().prefix(self.size())
    }

    /// The words of a UMP message, up to the end of its last packet.
    fn message_words_mut(&mut self) -> WordsMut<'_, B>
    where
        B: BufferMut,
    {
        let size = self.size();
        self.0.specialise_u32_mut().prefix(size)
    }
}

impl<B: Buffer> Sysex<B> for Sysex7<B> {
    type Byte = u7;
    type PayloadIterator<'a>
        = PayloadIterator<'a, B>
    where
        B::Unit: 'a,
        Self: 'a;

    fn payload<'a>(&'a self) -> Self::PayloadIterator<'a>
    where
        B::Unit: 'a,
    {
        PayloadIterator(match <B::Unit as UnitPrivate>::UNIT_ID {
            UNIT_ID_U8 => Inner::Bytes(self.payload_bytes().iter()),
            UNIT_ID_U32 => Inner::Ump(sysex_ump::Payload::new(self.message_words())),
            _ => unreachable!(),
        })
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
        match <B::Unit as UnitPrivate>::UNIT_ID {
            UNIT_ID_U8 => self.payload_bytes().len(),
            UNIT_ID_U32 => sysex_ump::payload_len::<Sysex7Layout, _>(self.message_words()),
            _ => unreachable!(),
        }
    }

    fn set_byte(&mut self, byte: u7, index: usize)
    where
        B: BufferMut,
    {
        match <B::Unit as UnitPrivate>::UNIT_ID {
            UNIT_ID_U8 => {
                let payload_size = self.payload_size();
                assert!(
                    index < payload_size,
                    "Payload index {index} out of bounds of {payload_size} bytes"
                );
                self.write_byte(index, byte);
            }
            UNIT_ID_U32 => {
                sysex_ump::set_byte::<Sysex7Layout, _>(self.message_words_mut(), index, byte);
            }
            _ => unreachable!(),
        }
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

impl<B: Buffer> SysexInternal<B> for Sysex7<B> {
    fn compact(&mut self)
    where
        B: BufferMut,
    {
        // NOTE: a bytes message is always compact
        if <B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U32 {
            sysex_ump::compact::<Sysex7Layout, _>(self.message_words_mut());
        }
    }

    fn resize(&mut self, payload_size: usize)
    where
        B: BufferMut + BufferResize,
    {
        match <B::Unit as UnitPrivate>::UNIT_ID {
            UNIT_ID_U8 => {
                let old_payload_size = self.payload_size();
                self.0.resize(payload_size + 2);
                move_end_byte(self.0.specialise_u8_mut(), old_payload_size, payload_size);
            }
            UNIT_ID_U32 => {
                self.0
                    .resize(sysex_ump::words_for_payload::<Sysex7Layout>(payload_size));
                sysex_ump::fit_payload::<Sysex7Layout, _>(
                    self.0.specialise_u32_mut(),
                    payload_size,
                    Ok(()),
                )
                .expect("The buffer was resized to fit");
            }
            _ => unreachable!(),
        }
    }

    fn try_resize(&mut self, payload_size: usize) -> Result<(), SysexTryResizeError>
    where
        B: BufferMut + BufferTryResize,
    {
        match <B::Unit as UnitPrivate>::UNIT_ID {
            UNIT_ID_U8 => {
                let old_payload_size = self.payload_size();
                let result = self
                    .0
                    .try_resize(payload_size + 2)
                    .map_err(|_| SysexTryResizeError(units::len(&self.0).saturating_sub(2)));
                let new_payload_size = match result {
                    Ok(()) => payload_size,
                    Err(SysexTryResizeError(capacity)) => capacity,
                };
                move_end_byte(
                    self.0.specialise_u8_mut(),
                    old_payload_size,
                    new_payload_size,
                );
                result
            }
            UNIT_ID_U32 => {
                let resized = self
                    .0
                    .try_resize(sysex_ump::words_for_payload::<Sysex7Layout>(payload_size));
                sysex_ump::fit_payload::<Sysex7Layout, _>(
                    self.0.specialise_u32_mut(),
                    payload_size,
                    resized,
                )
            }
            _ => unreachable!(),
        }
    }

    fn byte(&self, index: usize) -> u7 {
        match <B::Unit as UnitPrivate>::UNIT_ID {
            UNIT_ID_U8 => u7::new(self.0.specialise_u8()[index + 1]),
            UNIT_ID_U32 => sysex_ump::compact_byte::<Sysex7Layout, _>(self.message_words(), index),
            _ => unreachable!(),
        }
    }

    fn write_byte(&mut self, index: usize, byte: u7)
    where
        B: BufferMut,
    {
        match <B::Unit as UnitPrivate>::UNIT_ID {
            UNIT_ID_U8 => self.0.specialise_u8_mut()[index + 1] = byte.into(),
            UNIT_ID_U32 => sysex_ump::write_compact_byte::<Sysex7Layout, _>(
                &mut self.message_words_mut(),
                index,
                byte,
            ),
            _ => unreachable!(),
        }
    }
}

/// Move the end byte of a bytes message from after `old_payload_size` payload bytes to after
/// `payload_size`.
fn move_end_byte(bytes: &mut [u8], old_payload_size: usize, payload_size: usize) {
    // NOTE: shrinking the buffer might already have removed the old end byte
    if let Some(old_end) = bytes.get_mut(old_payload_size + 1) {
        *old_end = 0;
    }
    bytes[payload_size + 1] = END_BYTE;
}

// ***********************************************************************
// payload iterator

/// An iterator over the payload bytes of a [Sysex7] message.
///
/// # In a [Bytes] message
///
/// Payload bytes are contiguous in the message buffer, so
/// [nth](PayloadIterator::nth) has complexity O(1).
///
/// # In a [Ump] message
///
/// Payload bytes are spread across the message's packets, so
/// [nth](PayloadIterator::nth) has complexity O(n), where n is the number of packets it skips.
pub struct PayloadIterator<'a, B>(Inner<'a, B>);

enum Inner<'a, B> {
    Bytes(core::slice::Iter<'a, u8>),
    Ump(sysex_ump::Payload<'a, Sysex7Layout, B>),
}

impl<B> Clone for PayloadIterator<'_, B> {
    fn clone(&self) -> Self {
        PayloadIterator(match &self.0 {
            Inner::Bytes(bytes) => Inner::Bytes(bytes.clone()),
            Inner::Ump(payload) => Inner::Ump(payload.clone()),
        })
    }
}

impl<B: Buffer> core::fmt::Debug for PayloadIterator<'_, B> {
    fn fmt(&self, fmt: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match &self.0 {
            Inner::Bytes(bytes) => fmt.debug_tuple("PayloadIterator").field(bytes).finish(),
            Inner::Ump(payload) => fmt.debug_tuple("PayloadIterator").field(payload).finish(),
        }
    }
}

impl<B: Buffer> Iterator for PayloadIterator<'_, B> {
    type Item = u7;

    fn next(&mut self) -> Option<Self::Item> {
        match &mut self.0 {
            Inner::Bytes(bytes) => bytes.next().copied().map(u7::new),
            Inner::Ump(payload) => payload.next(),
        }
    }

    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        match &mut self.0 {
            Inner::Bytes(bytes) => bytes.nth(n).copied().map(u7::new),
            Inner::Ump(payload) => payload.nth(n),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }

    fn count(self) -> usize {
        self.len()
    }
}

impl<B: Buffer> ExactSizeIterator for PayloadIterator<'_, B> {
    fn len(&self) -> usize {
        match &self.0 {
            Inner::Bytes(bytes) => bytes.len(),
            Inner::Ump(payload) => payload.len(),
        }
    }
}

impl<B: Buffer> core::iter::FusedIterator for PayloadIterator<'_, B> {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::Data;
    use crate::traits::{FromBytes, FromUmp, Grouped, RebufferInto};
    use pretty_assertions::assert_eq;

    #[test]
    fn new_bytes() {
        let message = Sysex7::<std::vec::Vec<u8>>::new();
        assert_eq!(message, Sysex7(std::vec![0xF0, 0xF7]));
    }

    #[test]
    fn bytes_try_new_with_buffer() {
        let mut buffer = [0x0_u8; 50];
        let message = Sysex7::try_new_with_buffer(&mut buffer[..]);
        assert_eq!(message.unwrap().data(), &[0xF0, 0xF7][..]);
    }

    #[test]
    fn bytes_try_new_with_buffer_write_payload_data() {
        let mut buffer = [0x0_u8; 50];
        let mut message = Sysex7::try_new_with_buffer(&mut buffer[..]).unwrap();
        message.try_set_payload((0..10).map(u7::new)).unwrap();
        assert_eq!(
            message.data(),
            &[0xF0, 0x0, 0x1, 0x2, 0x3, 0x4, 0x5, 0x6, 0x7, 0x8, 0x9, 0xF7][..]
        );
    }

    #[test]
    fn try_new_bytes() {
        let message = Sysex7::<[u8; 2]>::try_new().expect("Buffer is large enough");
        assert_eq!(message, Sysex7([0xF0, 0xF7]));
    }

    #[test]
    fn data_bytes() {
        let message = Sysex7::<std::vec::Vec<u8>>::new();
        assert_eq!(message.data(), &[0xF0, 0xF7]);
    }

    #[test]
    fn try_from_bytes() {
        assert_eq!(
            Sysex7::try_from(&[0xF0_u8, 0x0_u8, 0x1_u8, 0x2_u8, 0xF7_u8][..]),
            Ok(Sysex7(&[0xF0, 0x0, 0x1, 0x2, 0xF7][..])),
        )
    }

    #[test]
    fn try_from_oversized_bytes() {
        assert_eq!(
            Sysex7::try_from(&[0xF0_u8, 0x0_u8, 0x1_u8, 0x2_u8, 0xF7, 0x0][..]),
            Ok(Sysex7(&[0xF0, 0x0, 0x1, 0x2, 0xF7, 0x0][..])),
        )
    }

    #[test]
    fn data_oversized_bytes() {
        assert_eq!(
            Sysex7::try_from(&[0xF0_u8, 0x0_u8, 0x1_u8, 0x2_u8, 0xF7, 0x0][..])
                .unwrap()
                .data(),
            &[0xF0, 0x0, 0x1, 0x2, 0xF7],
        );
    }

    #[test]
    fn try_from_bytes_with_no_end_byte() {
        assert_eq!(
            Sysex7::try_from(&[0xF0_u8, 0x0_u8, 0x1_u8, 0x2_u8][..]),
            Err(crate::error::InvalidData(ERR_NO_END_BYTE))
        )
    }

    #[test]
    fn try_from_bytes_with_no_begin_byte() {
        assert_eq!(
            Sysex7::try_from(&[0x0_u8, 0x1_u8, 0x2_u8, 0xF7_u8][..]),
            Err(crate::error::InvalidData(ERR_NO_BEGIN_BYTE))
        )
    }

    #[test]
    fn new_ump() {
        let message = Sysex7::<std::vec::Vec<u32>>::new();
        assert_eq!(message, Sysex7(std::vec![0x3000_0000, 0x0000_0000,]));
    }

    #[test]
    fn data_ump() {
        let message = Sysex7::<std::vec::Vec<u32>>::new();
        assert_eq!(message.data(), &[0x3000_0000, 0x0000_0000,]);
    }

    #[test]
    fn try_from_ump() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0x3416_0001_u32,
                    0x0203_0405_u32,
                    0x3426_0607_u32,
                    0x0809_0A0B_u32,
                    0x3433_0C0D_u32,
                    0x0E00_0000_u32,
                ][..]
            ),
            Ok(Sysex7(
                &[
                    0x3416_0001_u32,
                    0x0203_0405_u32,
                    0x3426_0607_u32,
                    0x0809_0A0B_u32,
                    0x3433_0C0D_u32,
                    0x0E00_0000_u32,
                ][..]
            ))
        );
    }

    #[test]
    fn set_group_ump() {
        let mut message: Sysex7<std::vec::Vec<u32>> = Sysex7::try_from(
            &[
                0x3416_0001_u32,
                0x0203_0405_u32,
                0x3426_0607_u32,
                0x0809_0A0B_u32,
                0x3433_0C0D_u32,
                0x0E00_0000_u32,
            ][..],
        )
        .unwrap()
        .rebuffer_into();
        message.set_group(u4::new(0x5));
        assert_eq!(
            message,
            Sysex7(std::vec![
                0x3516_0001_u32,
                0x0203_0405_u32,
                0x3526_0607_u32,
                0x0809_0A0B_u32,
                0x3533_0C0D_u32,
                0x0E00_0000_u32,
            ])
        );
    }

    #[test]
    fn try_from_oversized_ump() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0x3416_0001_u32,
                    0x0203_0405_u32,
                    0x3426_0607_u32,
                    0x0809_0A0B_u32,
                    0x3433_0C0D_u32,
                    0x0E00_0000_u32,
                    0x0000_0000_u32,
                    0x0000_0000_u32,
                ][..]
            ),
            Ok(Sysex7(
                &[
                    0x3416_0001_u32,
                    0x0203_0405_u32,
                    0x3426_0607_u32,
                    0x0809_0A0B_u32,
                    0x3433_0C0D_u32,
                    0x0E00_0000_u32,
                    0x0000_0000_u32,
                    0x0000_0000_u32,
                ][..]
            ))
        );
    }

    #[test]
    fn data_oversized_ump() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0x3416_0001_u32,
                    0x0203_0405_u32,
                    0x3426_0607_u32,
                    0x0809_0A0B_u32,
                    0x3433_0C0D_u32,
                    0x0E00_0000_u32,
                    0x0000_0000_u32,
                    0x0000_0000_u32,
                ][..]
            )
            .unwrap()
            .data(),
            &[
                0x3416_0001,
                0x0203_0405,
                0x3426_0607,
                0x0809_0A0B,
                0x3433_0C0D,
                0x0E00_0000,
            ],
        );
    }

    #[test]
    fn data_odd_sized_buffer_ump() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0x3416_0001_u32,
                    0x0203_0405_u32,
                    0x3426_0607_u32,
                    0x0809_0A0B_u32,
                    0x3433_0C0D_u32,
                    0x0E00_0000_u32,
                    0x0000_0000_u32,
                ][..]
            )
            .unwrap()
            .data(),
            &[
                0x3416_0001,
                0x0203_0405,
                0x3426_0607,
                0x0809_0A0B,
                0x3433_0C0D,
                0x0E00_0000,
            ],
        );
    }

    #[test]
    fn try_from_ump_inconsistent_groups() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0x3416_0001_u32,
                    0x0203_0405_u32,
                    0x3326_0607_u32,
                    0x0809_0A0B_u32,
                    0x3433_0C0D_u32,
                    0x0E00_0000_u32,
                ][..]
            ),
            Err(crate::error::InvalidData(
                message_helpers::ERR_INCONSISTENT_GROUPS
            )),
        );
    }

    #[test]
    fn try_from_ump_incorrect_end_status() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0x3416_0001_u32,
                    0x0203_0405_u32,
                    0x3426_0607_u32,
                    0x0809_0A0B_u32,
                    0x3403_0C0D_u32,
                    0x0E00_0000_u32,
                ][..]
            ),
            Err(crate::error::InvalidData(
                message_helpers::ERR_SYSEX_EXPECTED_END
            )),
        );
    }

    #[test]
    fn try_from_ump_incorrect_complete_status() {
        assert_eq!(
            Sysex7::try_from(&[0x3416_0001_u32, 0x0203_0405_u32,][..]),
            Err(crate::error::InvalidData(
                message_helpers::ERR_SYSEX_EXPECTED_COMPLETE
            )),
        );
    }

    #[test]
    fn try_from_ump_incorrect_begin_status() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0x3406_0001_u32,
                    0x0203_0405_u32,
                    0x3426_0607_u32,
                    0x0809_0A0B_u32,
                    0x3433_0C0D_u32,
                    0x0E00_0000_u32,
                ][..]
            ),
            Err(crate::error::InvalidData(
                message_helpers::ERR_SYSEX_EXPECTED_BEGIN
            )),
        );
    }

    #[test]
    fn try_from_ump_incorrect_continue_status() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0x3416_0001_u32,
                    0x0203_0405_u32,
                    0x3456_0607_u32,
                    0x0809_0A0B_u32,
                    0x3433_0C0D_u32,
                    0x0E00_0000_u32,
                ][..]
            ),
            Err(crate::error::InvalidData(
                message_helpers::ERR_SYSEX_EXPECTED_CONTINUE
            )),
        );
    }

    #[test]
    fn try_from_ump_invalid_packet_sizes() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0x3416_0001_u32,
                    0x0203_0405_u32,
                    0x3427_0607_u32,
                    0x0809_0A0B_u32,
                    0x3433_0C0D_u32,
                    0x0E00_0000_u32,
                ][..]
            ),
            Err(crate::error::InvalidData(ERR_INVALID_PACKET_SIZE)),
        );
    }

    #[test]
    fn set_payload_bytes() {
        let mut message = Sysex7::<std::vec::Vec<u8>>::new();
        message.set_payload((0u8..20u8).map(u7::new));
        assert_eq!(
            message,
            Sysex7(std::vec![
                0xF0, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C,
                0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0xF7,
            ])
        );
    }

    #[test]
    fn try_set_payload_bytes() {
        let mut message = Sysex7::<[u8; 22]>::new();
        message.try_set_payload((0u8..20u8).map(u7::new)).unwrap();
        assert_eq!(
            message,
            Sysex7([
                0xF0, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C,
                0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0xF7,
            ])
        );
    }

    #[test]
    fn try_set_payload_bytes_fail() {
        let mut message = Sysex7::<[u8; 22]>::new();
        assert_eq!(
            message.try_set_payload((0u8..30u8).map(u7::new)),
            Err(crate::error::BufferOverflow),
        );
    }

    #[test]
    fn set_payload_ump() {
        let mut message = Sysex7::<std::vec::Vec<u32>>::new();
        message.set_payload((0u8..30u8).map(u7::new));
        assert_eq!(
            message,
            Sysex7(std::vec![
                0x3016_0001,
                0x0203_0405,
                0x3026_0607,
                0x0809_0A0B,
                0x3026_0C0D,
                0x0E0F_1011,
                0x3026_1213,
                0x1415_1617,
                0x3036_1819,
                0x1A1B_1C1D,
            ])
        );
    }

    #[test]
    fn set_rubbish_payload_ump() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex7::<std::vec::Vec<u32>>::new();
        message.set_payload(RubbishPayloadIterator::new().map(u7::new));
        assert_eq!(
            message,
            Sysex7(std::vec![
                0x3016_0001,
                0x0203_0405,
                0x3026_0607,
                0x0809_0A0B,
                0x3026_0C0D,
                0x0E0F_1011,
                0x3026_1213,
                0x1415_1617,
                0x3026_1819,
                0x1A1B_1C1D,
                0x3026_1E1F,
                0x2021_2223,
                0x3026_2425,
                0x2627_2829,
                0x3026_2A2B,
                0x2C2D_2E2F,
                0x3032_3031,
                0x0000_0000,
            ])
        );
    }

    #[test]
    fn try_set_rubbish_payload_to_fixed_size_buffer_ump() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex7::<[u32; 18]>::new();
        message
            .try_set_payload(RubbishPayloadIterator::new().map(u7::new))
            .expect("Shouldn't fail");
        assert_eq!(
            message,
            Sysex7([
                0x3016_0001,
                0x0203_0405,
                0x3026_0607,
                0x0809_0A0B,
                0x3026_0C0D,
                0x0E0F_1011,
                0x3026_1213,
                0x1415_1617,
                0x3026_1819,
                0x1A1B_1C1D,
                0x3026_1E1F,
                0x2021_2223,
                0x3026_2425,
                0x2627_2829,
                0x3026_2A2B,
                0x2C2D_2E2F,
                0x3032_3031,
                0x0000_0000,
            ])
        );
    }

    #[test]
    fn reset_smaller_payload_bytes() {
        let mut message = Sysex7::<std::vec::Vec<u8>>::new();
        message.set_payload((0u8..20u8).map(u7::new));
        message.set_payload((0u8..10).map(u7::new));
        assert_eq!(
            message,
            Sysex7(std::vec![
                0xF0, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0xF7,
            ])
        );
    }

    #[test]
    fn reset_larger_payload_bytes() {
        let mut message = Sysex7::<std::vec::Vec<u8>>::new();
        message.set_payload((0u8..20u8).map(u7::new));
        message.set_payload((0u8..30).map(u7::new));
        assert_eq!(
            message,
            Sysex7(std::vec![
                0xF0, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C,
                0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A,
                0x1B, 0x1C, 0x1D, 0xF7,
            ])
        );
    }

    #[test]
    fn set_rubbish_payload_bytes() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex7::<std::vec::Vec<u8>>::new();
        message.set_payload(RubbishPayloadIterator::new().map(u7::new));
        assert_eq!(
            message,
            Sysex7(std::vec![
                0xF0, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C,
                0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A,
                0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28,
                0x29, 0x2A, 0x2B, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0xF7,
            ])
        );
    }

    #[test]
    fn try_set_rubbish_payload_to_fixed_size_buffer() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex7::<[u8; 52]>::new();
        message
            .try_set_payload(RubbishPayloadIterator::new().map(u7::new))
            .expect("Shouldn't fail");
        assert_eq!(
            message,
            Sysex7([
                0xF0, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C,
                0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A,
                0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28,
                0x29, 0x2A, 0x2B, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0xF7,
            ])
        );
    }

    #[test]
    fn payload_bytes() {
        assert_eq!(
            std::vec![
                0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D,
                0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B,
                0x1C, 0x1D,
            ],
            Sysex7::try_from(
                &[
                    0xF0_u8, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A,
                    0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
                    0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0xF7,
                ][..]
            )
            .unwrap()
            .payload()
            .map(u8::from)
            .collect::<std::vec::Vec<u8>>()
        );
    }

    #[test]
    #[allow(clippy::iter_nth_zero)]
    fn payload_bytes_nth() {
        let buffer = [
            0xF0_u8, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C,
            0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A,
            0x1B, 0x1C, 0x1D, 0xF7,
        ];
        let message = Sysex7::try_from(&buffer[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.nth(0), Some(u7::new(0x0)));
        assert_eq!(payload.nth(4), Some(u7::new(0x5)));
        assert_eq!(payload.nth(12), Some(u7::new(0x12)));
        assert_eq!(payload.nth(10), Some(u7::new(0x1D)));
        assert_eq!(payload.nth(0), None);
    }

    #[test]
    fn payload_bytes_nth_with_empty_packets() {
        let buffer = [
            0x3010_0000_u32,
            0x0000_0000,
            0x3021_0000,
            0x0000_0000,
            0x3022_0102,
            0x0000_0000,
            0x3020_0000,
            0x0000_0000,
            0x3020_0000,
            0x0000_0000,
            0x3023_0304,
            0x0500_0000,
            0x3024_0607,
            0x0809_0000,
            0x3025_0A0B,
            0x0C0D_0E00,
            0x3026_0F10,
            0x1112_1314,
            0x3025_1516,
            0x1718_1900,
            0x3034_1A1B,
            0x1C1D_0000,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
        ];
        let message = Sysex7::try_from(&buffer[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.len(), 30);
        assert_eq!(payload.next(), Some(u7::new(0x0)));
        assert_eq!(payload.len(), 29);
        assert_eq!(payload.nth(4), Some(u7::new(0x5)));
        assert_eq!(payload.len(), 24);
        assert_eq!(payload.nth(12), Some(u7::new(0x12)));
        assert_eq!(payload.len(), 11);
        assert_eq!(payload.nth(10), Some(u7::new(0x1D)));
        assert_eq!(payload.len(), 0);
        assert_eq!(payload.next(), None);
        assert_eq!(payload.len(), 0);
    }

    #[test]
    fn payload_bytes_len() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0xF0_u8, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A,
                    0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17,
                    0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0xF7,
                ][..]
            )
            .unwrap()
            .payload()
            .len(),
            30,
        );
    }

    #[test]
    fn payload_ump() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0x3016_0001_u32,
                    0x0203_0405,
                    0x3026_0607,
                    0x0809_0A0B,
                    0x3026_0C0D,
                    0x0E0F_1011,
                    0x3026_1213,
                    0x1415_1617,
                    0x3036_1819,
                    0x1A1B_1C1D,
                ][..]
            )
            .unwrap()
            .payload()
            .map(u8::from)
            .collect::<std::vec::Vec<u8>>(),
            std::vec![
                0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D,
                0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B,
                0x1C, 0x1D,
            ],
        );
    }

    #[test]
    #[allow(clippy::iter_nth_zero)]
    fn payload_ump_nth() {
        let buffer = [
            0x3016_0001_u32,
            0x0203_0405,
            0x3026_0607,
            0x0809_0A0B,
            0x3026_0C0D,
            0x0E0F_1011,
            0x3026_1213,
            0x1415_1617,
            0x3036_1819,
            0x1A1B_1C1D,
        ];
        let message = Sysex7::try_from(&buffer[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.len(), 30);
        assert_eq!(payload.nth(0), Some(u7::new(0x0)));
        assert_eq!(payload.len(), 29);
        assert_eq!(payload.nth(4), Some(u7::new(0x5)));
        assert_eq!(payload.len(), 24);
        assert_eq!(payload.nth(12), Some(u7::new(0x12)));
        assert_eq!(payload.len(), 11);
        assert_eq!(payload.nth(10), Some(u7::new(0x1D)));
        assert_eq!(payload.len(), 0);
        assert_eq!(payload.nth(0), None);
        assert_eq!(payload.len(), 0);
    }

    #[test]
    #[allow(clippy::iter_nth_zero)]
    fn payload_ump_nth_non_contiguous_oversized() {
        let buffer = [
            0x3010_0000_u32,
            0x0000_0000,
            0x3021_0000,
            0x0000_0000,
            0x3022_0102,
            0x0000_0000,
            0x3023_0304,
            0x0500_0000,
            0x3024_0607,
            0x0809_0000,
            0x3025_0A0B,
            0x0C0D_0E00,
            0x3026_0F10,
            0x1112_1314,
            0x3025_1516,
            0x1718_1900,
            0x3034_1A1B,
            0x1C1D_0000,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
        ];
        let message = Sysex7::try_from(&buffer[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.len(), 30);
        assert_eq!(payload.nth(0), Some(u7::new(0x0)));
        assert_eq!(payload.len(), 29);
        assert_eq!(payload.nth(4), Some(u7::new(0x5)));
        assert_eq!(payload.len(), 24);
        assert_eq!(payload.nth(12), Some(u7::new(0x12)));
        assert_eq!(payload.len(), 11);
        assert_eq!(payload.nth(10), Some(u7::new(0x1D)));
        assert_eq!(payload.len(), 0);
        assert_eq!(payload.nth(0), None);
        assert_eq!(payload.len(), 0);
    }

    #[test]
    fn from_bytes() {
        let buffer = [
            0xF0_u8, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C,
            0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A,
            0x1B, 0x1C, 0x1D, 0xF7,
        ];
        let message = Sysex7::try_from(&buffer[..]).unwrap();
        assert_eq!(
            Sysex7::<std::vec::Vec<u32>>::from_bytes(message),
            Sysex7(std::vec![
                0x3016_0001,
                0x0203_0405,
                0x3026_0607,
                0x0809_0A0B,
                0x3026_0C0D,
                0x0E0F_1011,
                0x3026_1213,
                0x1415_1617,
                0x3036_1819,
                0x1A1B_1C1D,
            ])
        );
    }

    #[test]
    fn from_ump() {
        let buffer = [
            0x3016_0001_u32,
            0x0203_0405,
            0x3026_0607,
            0x0809_0A0B,
            0x3026_0C0D,
            0x0E0F_1011,
            0x3026_1213,
            0x1415_1617,
            0x3036_1819,
            0x1A1B_1C1D,
        ];
        let message = Sysex7::try_from(&buffer[..]).unwrap();
        assert_eq!(
            Sysex7::<std::vec::Vec<u8>>::from_ump(message),
            Sysex7(std::vec![
                0xF0, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C,
                0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A,
                0x1B, 0x1C, 0x1D, 0xF7,
            ])
        );
    }

    #[test]
    fn set_payload_to_fixed_size_buffer_with_overflow() {
        let mut message = Sysex7::<[u32; 8]>::new();
        assert_eq!(
            message.try_set_payload((0..30).map(u7::new)),
            Err(crate::error::BufferOverflow)
        );
    }

    #[test]
    fn empty_payload_ump() {
        assert_eq!(
            Sysex7::<std::vec::Vec<u32>>::new()
                .payload()
                .collect::<std::vec::Vec<u7>>(),
            std::vec![]
        );
    }

    #[test]
    fn packets() {
        use crate::Packets;

        let buffer = [
            0x3016_0001_u32,
            0x0203_0405,
            0x3026_0607,
            0x0809_0A0B,
            0x3026_0C0D,
            0x0E0F_1011,
            0x3026_1213,
            0x1415_1617,
            0x3036_1819,
            0x1A1B_1C1D,
        ];
        let message = Sysex7::try_from(&buffer[..]).unwrap();
        let mut packets = message.packets();

        assert_eq!(&*packets.next().unwrap(), &[0x3016_0001, 0x0203_0405,][..]);
        assert_eq!(&*packets.next().unwrap(), &[0x3026_0607, 0x0809_0A0B,][..]);
        assert_eq!(&*packets.next().unwrap(), &[0x3026_0C0D, 0x0E0F_1011,][..]);
        assert_eq!(&*packets.next().unwrap(), &[0x3026_1213, 0x1415_1617,][..]);
        assert_eq!(&*packets.next().unwrap(), &[0x3036_1819, 0x1A1B_1C1D,][..]);
        assert_eq!(packets.next(), None);
    }

    #[test]
    fn packets_empty() {
        use crate::Packets;

        let message = Sysex7::<[u32; 2]>::new();
        let mut packets = message.packets();

        assert_eq!(&*packets.next().unwrap(), &[0x3000_0000, 0x0][..]);
        assert_eq!(packets.next(), None);
    }

    #[test]
    fn empty_message_is_compact() {
        assert!(sysex_ump::is_compact::<Sysex7Layout, _>(Words::new(
            &&[0x3000_0000_u32, 0x0000_0000][..]
        )));
    }

    #[test]
    fn message_with_two_empty_packets_is_not_compact() {
        assert!(!sysex_ump::is_compact::<Sysex7Layout, _>(Words::new(
            &&[0x3010_0000_u32, 0x0000_0000, 0x3030_0000, 0x0000_0000,][..]
        )));
    }

    #[test]
    fn message_with_non_contiguous_payload_is_not_compact() {
        assert!(!sysex_ump::is_compact::<Sysex7Layout, _>(Words::new(
            &&[
                0x3010_0000_u32,
                0x0000_0000,
                0x3021_0000,
                0x0000_0000,
                0x3022_0102,
                0x0000_0000,
                0x3023_0304,
                0x0500_0000,
                0x3024_0607,
                0x0809_0000,
                0x3025_0A0B,
                0x0C0D_0E00,
                0x3026_0F10,
                0x1112_1314,
                0x3025_1516,
                0x1718_1900,
                0x3034_1A1B,
                0x1C1D_0000,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
            ][..]
        )));
    }

    #[test]
    fn message_with_empty_packets_is_not_compact() {
        assert!(!sysex_ump::is_compact::<Sysex7Layout, _>(Words::new(
            &&[
                0x3010_0000_u32,
                0x0000_0000,
                0x3021_0000,
                0x0000_0000,
                0x3022_0102,
                0x0000_0000,
                0x3020_0000,
                0x0000_0000,
                0x3020_0000,
                0x0000_0000,
                0x3023_0304,
                0x0500_0000,
                0x3024_0607,
                0x0809_0000,
                0x3025_0A0B,
                0x0C0D_0E00,
                0x3026_0F10,
                0x1112_1314,
                0x3025_1516,
                0x1718_1900,
                0x3034_1A1B,
                0x1C1D_0000,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
                0x0000_0000,
            ][..]
        )))
    }

    #[test]
    fn large_message_with_contiguous_payload_is_compact() {
        assert!(sysex_ump::is_compact::<Sysex7Layout, _>(Words::new(
            &&[
                0x3016_0001_u32,
                0x0203_0405,
                0x3026_0607,
                0x0809_0A0B,
                0x3026_0C0D,
                0x0E0F_1011,
                0x3026_1213,
                0x1415_1617,
                0x3026_1819,
                0x1A1B_1C1D,
                0x3026_1E1F,
                0x2021_2223,
                0x3026_2425,
                0x2627_2829,
                0x3026_2A2B,
                0x2C2D_2E2F,
                0x3032_3031,
                0x0000_0000,
            ][..]
        )));
    }

    #[test]
    fn compact_a_complete_message_is_no_op() {
        let mut message = Sysex7([0x3005_0102_u32, 0x0304_0500]);
        message.compact();
        assert_eq!(message.data(), &[0x3005_0102_u32, 0x0304_0500,])
    }

    #[test]
    fn message_of_two_empty_packets_compacts_down_to_one_empty_packet() {
        let mut message = Sysex7([0x3010_0000_u32, 0x0000_0000, 0x3030_0000, 0x0000_0000]);
        message.compact();
        assert_eq!(message.data(), &[0x3000_0000, 0x0000_0000]);
    }

    #[test]
    fn message_with_non_contiguous_payload_compacts_down() {
        let mut message = Sysex7(std::vec![
            0x3010_0000_u32,
            0x0000_0000,
            0x3021_0000,
            0x0000_0000,
            0x3022_0102,
            0x0000_0000,
            0x3023_0304,
            0x0500_0000,
            0x3024_0607,
            0x0809_0000,
            0x3025_0A0B,
            0x0C0D_0E00,
            0x3026_0F10,
            0x1112_1314,
            0x3025_1516,
            0x1718_1900,
            0x3024_1A1B,
            0x1C1D_0000,
            0x3023_1E1F,
            0x2000_0000,
            0x3022_2122,
            0x0000_0000,
            0x3021_2300,
            0x0000_0000,
            0x3020_0000,
            0x0000_0000,
            0x3021_2400,
            0x0000_0000,
            0x3022_2526,
            0x0000_0000,
            0x3023_2728,
            0x2900_0000,
            0x3024_2A2B,
            0x2C2D_0000,
            0x3034_2E2F,
            0x3031_0000,
        ]);
        message.compact();
        assert_eq!(
            message.data(),
            &[
                0x3016_0001,
                0x0203_0405,
                0x3026_0607,
                0x0809_0A0B,
                0x3026_0C0D,
                0x0E0F_1011,
                0x3026_1213,
                0x1415_1617,
                0x3026_1819,
                0x1A1B_1C1D,
                0x3026_1E1F,
                0x2021_2223,
                0x3026_2425,
                0x2627_2829,
                0x3026_2A2B,
                0x2C2D_2E2F,
                0x3032_3031,
                0x0000_0000,
            ]
        );
    }

    fn insert_rubbish_payload_front<U: crate::buffer::Unit>() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex7::<std::vec::Vec<U>>::new();
        message.set_payload((0u8..30u8).map(u7::new));
        message.insert_payload(RubbishPayloadIterator::new().map(ux::u7::new), 0);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u7>>(),
            [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
                23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43,
                44, 45, 46, 47, 48, 49, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16,
                17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
            ]
            .iter()
            .cloned()
            .map(ux::u7::new)
            .collect::<std::vec::Vec<u7>>()
        );
    }

    #[test]
    fn insert_rubbish_payload_front_ump() {
        insert_rubbish_payload_front::<u32>();
    }

    #[test]
    fn insert_rubbish_payload_front_bytes() {
        insert_rubbish_payload_front::<u8>();
    }

    fn insert_rubbish_payload_back<U: crate::buffer::Unit>() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex7::<std::vec::Vec<U>>::new();
        message.set_payload((0u8..30u8).map(u7::new));
        message.insert_payload(RubbishPayloadIterator::new().map(ux::u7::new), 30);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u7>>(),
            [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
                23, 24, 25, 26, 27, 28, 29, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
                16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36,
                37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
            ]
            .iter()
            .cloned()
            .map(ux::u7::new)
            .collect::<std::vec::Vec<u7>>()
        );
    }

    #[test]
    fn insert_rubbish_payload_back_ump() {
        insert_rubbish_payload_back::<u32>();
    }

    #[test]
    fn insert_rubbish_payload_back_bytes() {
        insert_rubbish_payload_back::<u8>();
    }

    fn insert_rubbish_payload_middle<U: crate::buffer::Unit>() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex7::<std::vec::Vec<U>>::new();
        message.set_payload((0u8..30u8).map(u7::new));
        message.insert_payload(RubbishPayloadIterator::new().map(ux::u7::new), 15);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u7>>(),
            [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
                11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31,
                32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 15, 16, 17,
                18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
            ]
            .iter()
            .cloned()
            .map(ux::u7::new)
            .collect::<std::vec::Vec<u7>>()
        );
    }

    #[test]
    fn insert_rubbish_payload_middle_ump() {
        insert_rubbish_payload_middle::<u32>();
    }

    #[test]
    fn insert_rubbish_payload_middle_bytes() {
        insert_rubbish_payload_middle::<u8>();
    }

    fn set_bytes<U: crate::buffer::Unit>() {
        let mut message = Sysex7::<std::vec::Vec<U>>::new();
        message.set_payload((0u8..30u8).map(u7::new));

        message.set_byte(ux::u7::new(0x7F), 4);
        message.set_byte(ux::u7::new(0x7E), 8);
        message.set_byte(ux::u7::new(0x7D), 12);
        message.set_byte(ux::u7::new(0x7C), 16);
        message.set_byte(ux::u7::new(0x7B), 17);
        message.set_byte(ux::u7::new(0x7A), 21);
        message.set_byte(ux::u7::new(0x79), 25);
        message.set_byte(ux::u7::new(0x78), 29);

        let payload = message.payload().collect::<std::vec::Vec<u7>>();

        assert_eq!(payload[4], ux::u7::new(0x7F));
        assert_eq!(payload[8], ux::u7::new(0x7E));
        assert_eq!(payload[12], ux::u7::new(0x7D));
        assert_eq!(payload[16], ux::u7::new(0x7C));
        assert_eq!(payload[17], ux::u7::new(0x7B));
        assert_eq!(payload[21], ux::u7::new(0x7A));
        assert_eq!(payload[25], ux::u7::new(0x79));
        assert_eq!(payload[29], ux::u7::new(0x78));
    }

    #[test]
    fn set_bytes_ump() {
        set_bytes::<u32>();
    }

    #[test]
    fn set_bytes_bytes() {
        set_bytes::<u8>();
    }

    fn insert_payload_front_fixed_size_buffer<const N: usize, U: crate::buffer::Unit>() {
        let mut message = Sysex7::<[U; N]>::new();
        message.try_set_payload((0u8..30u8).map(u7::new)).unwrap();
        message
            .try_insert_payload((0..20u8).map(u7::new), 0)
            .unwrap();
        let payload = message.payload().collect::<std::vec::Vec<u7>>();
        assert_eq!(
            payload,
            [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 0, 1, 2, 3,
                4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
                26, 27, 28, 29
            ]
            .iter()
            .cloned()
            .map(ux::u7::new)
            .collect::<std::vec::Vec<u7>>()
        );
    }

    #[test]
    fn insert_payload_front_fixed_size_buffer_ump() {
        insert_payload_front_fixed_size_buffer::<18, u32>();
    }

    #[test]
    fn insert_payload_front_fixed_size_buffer_bytes() {
        insert_payload_front_fixed_size_buffer::<52, u8>();
    }

    fn insert_payload_back_fixed_size_buffer<const N: usize, U: crate::buffer::Unit>() {
        let mut message = Sysex7::<[U; N]>::new();
        message.try_set_payload((0u8..30u8).map(u7::new)).unwrap();
        message
            .try_insert_payload((0..20u8).map(u7::new), 30)
            .unwrap();
        let payload = message.payload().collect::<std::vec::Vec<u7>>();
        assert_eq!(
            payload,
            [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
                23, 24, 25, 26, 27, 28, 29, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15,
                16, 17, 18, 19,
            ]
            .iter()
            .cloned()
            .map(ux::u7::new)
            .collect::<std::vec::Vec<u7>>()
        );
    }

    #[test]
    fn insert_payload_back_fixed_size_buffer_ump() {
        insert_payload_back_fixed_size_buffer::<18, u32>();
    }

    #[test]
    fn insert_payload_back_fixed_size_buffer_bytes() {
        insert_payload_back_fixed_size_buffer::<52, u8>();
    }

    fn insert_payload_middle_fixed_size_buffer<const N: usize, U: crate::buffer::Unit>() {
        let mut message = Sysex7::<[U; N]>::new();
        message.try_set_payload((0u8..30u8).map(u7::new)).unwrap();
        message
            .try_insert_payload((0..20u8).map(u7::new), 15)
            .unwrap();
        let payload = message.payload().collect::<std::vec::Vec<u7>>();
        assert_eq!(
            payload,
            [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
                11, 12, 13, 14, 15, 16, 17, 18, 19, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
                27, 28, 29,
            ]
            .iter()
            .cloned()
            .map(ux::u7::new)
            .collect::<std::vec::Vec<u7>>()
        );
    }

    #[test]
    fn insert_payload_middle_fixed_size_buffer_ump() {
        insert_payload_middle_fixed_size_buffer::<18, u32>();
    }

    #[test]
    fn insert_payload_middle_fixed_size_buffer_bytes() {
        insert_payload_middle_fixed_size_buffer::<52, u8>();
    }

    fn insert_payload_fixed_size_buffer_fail<const N: usize, U: crate::buffer::Unit>() {
        let mut message = Sysex7::<[U; N]>::new();
        message.try_set_payload((0u8..20).map(u7::new)).unwrap();
        assert_eq!(
            message.try_insert_payload((0u8..20).map(u7::new), 15),
            Err(crate::error::BufferOverflow),
        );
        // NOTE: on overflow the payload is left empty
        assert_eq!(message.payload_size(), 0);
        assert_eq!(message.data().len(), 2);
    }

    #[test]
    fn insert_payload_fixed_size_buffer_fail_ump() {
        insert_payload_fixed_size_buffer_fail::<13, u32>();
    }

    #[test]
    fn insert_payload_fixed_size_buffer_fail_bytes() {
        insert_payload_fixed_size_buffer_fail::<41, u8>();
    }

    fn append_byte<U: crate::buffer::Unit>() {
        let mut message = Sysex7::<std::vec::Vec<U>>::new();
        message.set_payload((0..20).map(u7::new));
        for i in 0u8..20 {
            message.append_byte(u7::new(i));
        }
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u7>>(),
            [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 0, 1, 2, 3,
                4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
            ]
            .iter()
            .cloned()
            .map(u7::new)
            .collect::<std::vec::Vec<u7>>(),
        );
    }

    #[test]
    fn append_byte_ump() {
        append_byte::<u32>();
    }

    #[test]
    fn append_byte_bytes() {
        append_byte::<u8>();
    }

    fn append_payload<U: crate::buffer::Unit>() {
        let mut message = Sysex7::<std::vec::Vec<U>>::new();
        message.set_payload((0..20).map(u7::new));
        message.append_payload((0..20).map(u7::new));
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u7>>(),
            [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 0, 1, 2, 3,
                4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
            ]
            .iter()
            .cloned()
            .map(u7::new)
            .collect::<std::vec::Vec<u7>>(),
        );
    }

    #[test]
    fn append_payload_ump() {
        append_payload::<u32>();
    }

    #[test]
    fn append_payload_bytes() {
        append_payload::<u8>();
    }

    fn splice_payload<U: crate::buffer::Unit>() {
        let mut message = Sysex7::<std::vec::Vec<U>>::new();
        message.set_payload((0..20).map(u7::new));
        message.splice_payload(core::iter::repeat_n(u7::new(0x7F), 30), 5..10);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u7>>(),
            [
                0, 1, 2, 3, 4, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
                127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127, 127,
                127, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
            ]
            .iter()
            .cloned()
            .map(u7::new)
            .collect::<std::vec::Vec<u7>>(),
        );
    }

    #[test]
    fn splice_payload_ump() {
        splice_payload::<u32>();
    }

    #[test]
    fn splice_payload_bytes() {
        splice_payload::<u8>();
    }

    fn splice_rubbish_payload<U: crate::buffer::Unit>() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex7::<std::vec::Vec<U>>::new();
        message.set_payload((0..20).map(u7::new));
        message.splice_payload(RubbishPayloadIterator::new().map(u7::new), 7..16);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u7>>(),
            [
                0, 1, 2, 3, 4, 5, 6, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,
                18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38,
                39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 16, 17, 18, 19,
            ]
            .iter()
            .cloned()
            .map(u7::new)
            .collect::<std::vec::Vec<u7>>(),
        );
    }

    #[test]
    fn splice_rubbish_payload_ump() {
        splice_rubbish_payload::<u32>();
    }

    #[test]
    fn splice_rubbish_payload_bytes() {
        splice_rubbish_payload::<u8>();
    }

    fn splice_rubbish_payload_front<U: crate::buffer::Unit>() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex7::<std::vec::Vec<U>>::new();
        message.set_payload((0..20).map(u7::new));
        message.splice_payload(RubbishPayloadIterator::new().map(u7::new), 0..2);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u7>>(),
            [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
                23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43,
                44, 45, 46, 47, 48, 49, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
                19,
            ]
            .iter()
            .cloned()
            .map(u7::new)
            .collect::<std::vec::Vec<u7>>(),
        );
    }

    #[test]
    fn splice_rubbish_payload_front_ump() {
        splice_rubbish_payload_front::<u32>();
    }

    #[test]
    fn splice_rubbish_payload_front_bytes() {
        splice_rubbish_payload_front::<u8>();
    }

    fn splice_rubbish_payload_end<U: crate::buffer::Unit>() {
        use crate::detail::test_support::rubbish_payload_iterator::RubbishPayloadIterator;
        let mut message = Sysex7::<std::vec::Vec<U>>::new();
        message.set_payload((0..20).map(u7::new));
        message.splice_payload(RubbishPayloadIterator::new().map(u7::new), 19..20);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u7>>(),
            [
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 0, 1, 2, 3, 4, 5,
                6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
                28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48,
                49,
            ]
            .iter()
            .cloned()
            .map(u7::new)
            .collect::<std::vec::Vec<u7>>(),
        );
    }

    #[test]
    fn splice_rubbish_payload_end_ump() {
        splice_rubbish_payload_end::<u32>();
    }

    #[test]
    fn splice_rubbish_payload_end_bytes() {
        splice_rubbish_payload_end::<u8>();
    }

    #[test]
    fn message_with_short_second_packet_is_not_compact() {
        assert!(!sysex_ump::is_compact::<Sysex7Layout, _>(Words::new(
            &&[
                0x3016_0001_u32,
                0x0203_0405,
                0x3022_0607,
                0x0000_0000,
                0x3026_0809,
                0x0A0B_0C0D,
                0x3031_0E00,
                0x0000_0000,
            ][..]
        )));
    }

    #[test]
    fn try_from_bytes_with_non_7_bit_payload_byte() {
        assert_eq!(
            Sysex7::try_from(&[0xF0_u8, 0x80, 0xF7][..]),
            Err(crate::error::InvalidData(ERR_INVALID_PAYLOAD_BYTE)),
        );
    }

    #[test]
    fn shrinking_payload_zeroes_unused_bytes_of_complete_packet() {
        let mut message = Sysex7::<std::vec::Vec<u32>>::new();
        message.set_payload((0..6).map(u7::new));
        message.set_payload((0..2).map(u7::new));
        assert_eq!(message.data(), &[0x3002_0001, 0x0000_0000]);
    }

    #[test]
    fn set_payload_in_dirty_buffer_clears_high_bits() {
        let mut buffer = [0xFFFF_FFFF_u32; 4];
        let mut message = Sysex7::try_new_with_buffer(&mut buffer[..]).unwrap();
        message.try_set_payload((0..8).map(u7::new)).unwrap();
        assert_eq!(
            message.data(),
            &[0x3016_0001, 0x0203_0405, 0x3032_0607, 0x0000_0000]
        );
    }

    #[test]
    fn append_payload_to_message_with_short_continue_packet() {
        let buffer = [
            0x3016_0001_u32,
            0x0203_0405,
            0x3022_0607,
            0x0000_0000,
            0x3026_0809,
            0x0A0B_0C0D,
            0x3031_0E00,
            0x0000_0000,
        ];
        let mut message: Sysex7<std::vec::Vec<u32>> =
            Sysex7::try_from(&buffer[..]).unwrap().rebuffer_into();
        message.insert_payload((15..17).map(u7::new), 15);
        assert_eq!(
            message.payload().collect::<std::vec::Vec<u7>>(),
            (0..17).map(u7::new).collect::<std::vec::Vec<u7>>(),
        );
    }

    const UMP_30_BYTE_PAYLOAD: [u32; 10] = [
        0x3416_0001,
        0x0203_0405,
        0x3426_0607,
        0x0809_0A0B,
        0x3426_0C0D,
        0x0E0F_1011,
        0x3426_1213,
        0x1415_1617,
        0x3436_1819,
        0x1A1B_1C1D,
    ];

    #[test]
    fn group_ump() {
        let message = Sysex7::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        assert_eq!(message.group(), u4::new(0x4));
    }

    #[test]
    fn payload_ump_nth_to_start_of_next_packet() {
        let message = Sysex7::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.nth(6), Some(u7::new(0x6)));
        assert_eq!(payload.len(), 23);
    }

    #[test]
    fn payload_ump_nth_from_offset_to_start_of_next_packet() {
        let message = Sysex7::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.next(), Some(u7::new(0x0)));
        assert_eq!(payload.nth(5), Some(u7::new(0x6)));
        assert_eq!(payload.len(), 23);
    }

    #[test]
    fn payload_ump_over_exhaustive_nth_then_nth() {
        let message = Sysex7::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.nth(30), None);
        assert_eq!(payload.nth(1), None);
        assert_eq!(payload.len(), 0);
    }

    #[test]
    fn payload_ump_size_hint() {
        let message = Sysex7::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.size_hint(), (30, Some(30)));
        payload.nth(4);
        assert_eq!(payload.size_hint(), (25, Some(25)));
    }

    #[test]
    fn payload_ump_count() {
        let message = Sysex7::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        payload.nth(4);
        assert_eq!(payload.count(), 25);
    }

    #[test]
    fn payload_bytes_size_hint_and_count() {
        let buffer = [0xF0_u8, 0x0, 0x1, 0x2, 0xF7];
        let message = Sysex7::try_from(&buffer[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.size_hint(), (3, Some(3)));
        payload.next();
        assert_eq!(payload.size_hint(), (2, Some(2)));
        assert_eq!(payload.count(), 2);
    }

    #[test]
    fn debug_ump() {
        let message = Sysex7::try_from(&[0x3402_0001_u32, 0x0000_0000][..]).unwrap();
        assert_eq!(
            std::format!("{message:?}"),
            "Sysex7([0x34020001, 0x00000000])"
        );
    }

    #[test]
    fn debug_bytes() {
        let message = Sysex7::try_from(&[0xF0_u8, 0x01, 0xF7][..]).unwrap();
        assert_eq!(std::format!("{message:?}"), "Sysex7([0xF0, 0x01, 0xF7])");
    }

    #[test]
    fn payload_ump_nth_across_packets_to_start_of_packet() {
        let message = Sysex7::try_from(&UMP_30_BYTE_PAYLOAD[..]).unwrap();
        let mut payload = message.payload();
        assert_eq!(payload.nth(12), Some(u7::new(0x0C)));
        assert_eq!(payload.len(), 17);
    }

    #[test]
    fn try_from_ump_with_non_7_bit_payload_byte() {
        assert_eq!(
            Sysex7::try_from(&[0x3002_0180_u32, 0x0000_0000][..]),
            Err(crate::error::InvalidData(ERR_INVALID_PAYLOAD_BYTE)),
        );
    }

    #[test]
    fn try_from_ump_with_non_7_bit_payload_byte_in_later_packet() {
        assert_eq!(
            Sysex7::try_from(
                &[
                    0x3016_0001_u32,
                    0x0203_0405,
                    0x3026_0607,
                    0x0809_0A0B,
                    0x3033_0C0D,
                    0x8E00_0000,
                ][..]
            ),
            Err(crate::error::InvalidData(ERR_INVALID_PAYLOAD_BYTE)),
        );
    }

    #[test]
    fn try_from_ump_with_7_bit_payload_bytes_followed_by_other_data() {
        assert_eq!(
            Sysex7::try_from(&[0x3002_017F_u32, 0x0000_0000, 0x40FF_FFFF, 0xFFFF_FFFF][..])
                .map(|message| message.data().len()),
            Ok(2),
        );
    }
}
