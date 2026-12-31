//! Mixed Data Set messages (M2-104-UM §7.9).
//!
//! A chunk is a [`MixedDataSetHeader`] UMP and the [`MixedDataSetPayload`] UMPs its
//! [`number_of_valid_bytes`](MixedDataSetHeader::number_of_valid_bytes) requires. The last
//! payload UMP is zero padded; the header's MDS ID ties chunks together. Other UMPs may be
//! interspersed between these packets.
#![allow(clippy::new_without_default)]

use crate::{
    buffer::{BufferDefault, BufferMut, BufferResize, Ump},
    detail::BitOps,
    error::{BufferOverflow, InvalidData},
    ux::u4,
};

pub(crate) const UMP_MESSAGE_TYPE: u8 = 0x5;
pub(crate) const HEADER_STATUS: u8 = 0x8;
pub(crate) const PAYLOAD_STATUS: u8 = 0x9;
/// The number of payload bytes in one Mixed Data Set Payload UMP.
pub const PAYLOAD_BYTES: usize = 14;
const WORDS: usize = 4;
const HEADER_BYTES: u16 = 16;
const TYPE_BITS: u32 = (UMP_MESSAGE_TYPE as u32) << 28;
const HEADER_NEW: u32 = TYPE_BITS | ((HEADER_STATUS as u32) << 20) | HEADER_BYTES as u32;
const PAYLOAD_NEW: u32 = TYPE_BITS | ((PAYLOAD_STATUS as u32) << 20);
const ERR_INVALID_STATUS: &str = "Invalid Mixed Data Set status";
const ERR_INVALID_VALID_BYTES: &str = "Invalid number of valid bytes in Mixed Data Set chunk";
const ERR_INVALID_CHUNK_NUMBER: &str = "Number of this chunk exceeds number of chunks";

/// A Mixed Data Set Header UMP (status 0x8): the start of one chunk.
#[derive(PartialEq, Eq, Clone, Copy)]
pub struct MixedDataSetHeader<B: Ump>(pub(crate) B);

/// A Mixed Data Set Payload UMP (status 0x9): up to 14 bytes of a chunk.
#[derive(PartialEq, Eq, Clone, Copy)]
pub struct MixedDataSetPayload<B: Ump>(pub(crate) B);

macro_rules! low_u16 {
    ($get:ident, $set:ident, $word:expr) => {
        pub fn $get(&self) -> u16 {
            self.0.buffer()[$word] as u16
        }
        pub fn $set(&mut self, value: u16)
        where
            B: BufferMut,
        {
            let word = &mut self.0.buffer_mut()[$word];
            *word = (*word & 0xFFFF_0000) | u32::from(value);
        }
    };
}
macro_rules! high_u16 {
    ($get:ident, $set:ident, $word:expr) => {
        pub fn $get(&self) -> u16 {
            (self.0.buffer()[$word] >> 16) as u16
        }
        pub fn $set(&mut self, value: u16)
        where
            B: BufferMut,
        {
            let word = &mut self.0.buffer_mut()[$word];
            *word = (*word & 0x0000_FFFF) | (u32::from(value) << 16);
        }
    };
}

impl<B: Ump> MixedDataSetHeader<B> {
    pub fn mds_id(&self) -> u4 {
        self.0.buffer()[0].nibble(3)
    }
    pub fn set_mds_id(&mut self, value: u4)
    where
        B: BufferMut,
    {
        self.0.buffer_mut()[0].set_nibble(3, value);
    }
    low_u16!(number_of_valid_bytes, set_number_of_valid_bytes, 0);
    high_u16!(number_of_chunks, set_number_of_chunks, 1);
    low_u16!(number_of_this_chunk, set_number_of_this_chunk, 1);
    high_u16!(manufacturer_id, set_manufacturer_id, 2);
    low_u16!(device_id, set_device_id, 2);
    high_u16!(sub_id1, set_sub_id1, 3);
    low_u16!(sub_id2, set_sub_id2, 3);
    /// Whether this chunk ends the set: its number matches the count, or it is zero.
    pub fn is_last_chunk(&self) -> bool {
        let this = self.number_of_this_chunk();
        this == 0 || this == self.number_of_chunks()
    }
}

impl<B: Ump> MixedDataSetPayload<B> {
    pub fn mds_id(&self) -> u4 {
        self.0.buffer()[0].nibble(3)
    }
    pub fn set_mds_id(&mut self, value: u4)
    where
        B: BufferMut,
    {
        self.0.buffer_mut()[0].set_nibble(3, value);
    }
    /// The 14 payload bytes, including the zero padding at the end of a chunk.
    pub fn payload(&self) -> [u8; PAYLOAD_BYTES] {
        let mut payload = [0; PAYLOAD_BYTES];
        let word = self.0.buffer()[0];
        payload[0] = (word >> 8) as u8;
        payload[1] = word as u8;
        for (i, word) in self.0.buffer()[1..WORDS].iter().enumerate() {
            payload[2 + 4 * i..6 + 4 * i].copy_from_slice(&word.to_be_bytes());
        }
        payload
    }
    /// Sets the 14 payload bytes. The caller zero pads the end of a chunk's last payload.
    pub fn set_payload(&mut self, payload: [u8; PAYLOAD_BYTES])
    where
        B: BufferMut,
    {
        let words = &mut self.0.buffer_mut()[..WORDS];
        words[0] = (words[0] & 0xFFFF_0000) | (u32::from(payload[0]) << 8) | u32::from(payload[1]);
        for (i, word) in words[1..].iter_mut().enumerate() {
            let start = 2 + 4 * i;
            *word = u32::from_be_bytes(payload[start..start + 4].try_into().unwrap());
        }
    }
}

fn reset<B: Ump + BufferMut>(buffer: &mut B, word0: u32) {
    let words = &mut buffer.buffer_mut()[..WORDS];
    words.fill(0);
    words[0] = word0;
}

fn validate_header(buffer: &[u32]) -> Result<(), InvalidData> {
    let valid = buffer[0] as u16;
    // Every payload UMP counts its first two bytes, so one valid byte cannot be a payload.
    if valid < HEADER_BYTES || valid % 16 == 1 {
        return Err(InvalidData(ERR_INVALID_VALID_BYTES));
    }
    let chunks = (buffer[1] >> 16) as u16;
    if chunks != 0 && buffer[1] as u16 > chunks {
        return Err(InvalidData(ERR_INVALID_CHUNK_NUMBER));
    }
    Ok(())
}
macro_rules! impl_common {
    ($name:ident, $status:ident, $validate:expr) => {
        impl<B: Ump> crate::traits::Data<B> for $name<B> {
            fn data(&self) -> &[B::Unit] {
                &self.0.buffer()[..WORDS]
            }
        }
        impl<B: Ump> crate::traits::MinSize<B> for $name<B> {
            const MIN_SIZE: usize = WORDS;
        }
        impl<B: Ump> crate::traits::Grouped<B> for $name<B> {
            fn group(&self) -> u4 {
                self.0.buffer()[0].nibble(1)
            }
            fn set_group(&mut self, group: u4)
            where
                B: BufferMut,
            {
                self.0.buffer_mut()[0].set_nibble(1, group);
            }
        }
        impl<'a> core::convert::TryFrom<&'a [u32]> for $name<&'a [u32]> {
            type Error = InvalidData;
            fn try_from(buffer: &'a [u32]) -> Result<Self, Self::Error> {
                if buffer.len() < WORDS {
                    return Err(InvalidData(
                        crate::detail::common_err_strings::ERR_SLICE_TOO_SHORT,
                    ));
                }
                if u8::from(buffer[0].nibble(0)) != UMP_MESSAGE_TYPE {
                    return Err(InvalidData(
                        crate::detail::common_err_strings::ERR_INCORRECT_UMP_MESSAGE_TYPE,
                    ));
                }
                if u8::from(buffer[0].nibble(2)) != $status {
                    return Err(InvalidData(ERR_INVALID_STATUS));
                }
                $validate(buffer)?;
                Ok($name(buffer))
            }
        }
        impl<B: Ump> crate::Packets for $name<B> {
            fn packets(&self) -> crate::PacketsIterator<'_> {
                crate::PacketsIterator(crate::traits::Data::data(self).chunks_exact(WORDS))
            }
        }
        impl<B: Ump> core::fmt::Debug for $name<B> {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                crate::detail::debug::fmt_units(f, stringify!($name), self.0.buffer())
            }
        }
    };
}

macro_rules! impl_constructors {
    ($name:ident, $word0:expr) => {
        impl<B: Ump + BufferMut + BufferDefault + BufferResize> $name<B> {
            /// Creates a message in a new resizable buffer.
            pub fn new() -> Self {
                let mut buffer = <B as BufferDefault>::default();
                buffer.resize(WORDS);
                reset(&mut buffer, $word0);
                Self(buffer)
            }
        }
        impl<const SIZE: usize> $name<[u32; SIZE]> {
            /// Creates a message in an array; fails to compile for `SIZE` below 4.
            pub fn new() -> Self {
                let _valid = <Self as crate::traits::ArraySizeValid<SIZE, [u32; SIZE]>>::VALID;
                let mut buffer = [0u32; SIZE];
                reset(&mut buffer, $word0);
                Self(buffer)
            }
        }
    };
}

impl_common!(MixedDataSetHeader, HEADER_STATUS, validate_header);
impl_common!(MixedDataSetPayload, PAYLOAD_STATUS, |_| Ok(()));
impl_constructors!(MixedDataSetHeader, HEADER_NEW);
impl_constructors!(MixedDataSetPayload, PAYLOAD_NEW);

/// A Mixed Data Set UMP: a header or a payload.
#[derive(derive_more::From, Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MixedDataSet<B: Ump> {
    /// A Mixed Data Set Header UMP (status 0x8).
    MixedDataSetHeader(MixedDataSetHeader<B>),
    /// A Mixed Data Set Payload UMP (status 0x9).
    MixedDataSetPayload(MixedDataSetPayload<B>),
}

impl<B: Ump> crate::traits::Data<B> for MixedDataSet<B> {
    fn data(&self) -> &[B::Unit] {
        match self {
            Self::MixedDataSetHeader(m) => crate::traits::Data::data(m),
            Self::MixedDataSetPayload(m) => crate::traits::Data::data(m),
        }
    }
}
impl<B: Ump> crate::Packets for MixedDataSet<B> {
    fn packets(&self) -> crate::PacketsIterator<'_> {
        match self {
            Self::MixedDataSetHeader(m) => crate::Packets::packets(m),
            Self::MixedDataSetPayload(m) => crate::Packets::packets(m),
        }
    }
}
impl<B: Ump> core::ops::Deref for MixedDataSet<B> {
    type Target = [u32];
    fn deref(&self) -> &[u32] {
        crate::traits::Data::data(self)
    }
}

impl<A: Ump, B: Ump + crate::buffer::FromBuffer<A>> crate::traits::RebufferFrom<MixedDataSet<A>>
    for MixedDataSet<B>
{
    fn rebuffer_from(other: MixedDataSet<A>) -> Self {
        match other {
            MixedDataSet::MixedDataSetHeader(m) => Self::MixedDataSetHeader(MixedDataSetHeader(
                <B as crate::buffer::FromBuffer<A>>::from_buffer(m.0),
            )),
            MixedDataSet::MixedDataSetPayload(m) => {
                Self::MixedDataSetPayload(MixedDataSetPayload(<B as crate::buffer::FromBuffer<
                    A,
                >>::from_buffer(m.0)))
            }
        }
    }
}
impl<A: Ump, B: Ump + crate::buffer::TryFromBuffer<A>>
    crate::traits::TryRebufferFrom<MixedDataSet<A>> for MixedDataSet<B>
{
    fn try_rebuffer_from(other: MixedDataSet<A>) -> Result<Self, BufferOverflow> {
        Ok(match other {
            MixedDataSet::MixedDataSetHeader(m) => {
                Self::MixedDataSetHeader(MixedDataSetHeader(<B as crate::buffer::TryFromBuffer<
                    A,
                >>::try_from_buffer(
                    m.0
                )?))
            }
            MixedDataSet::MixedDataSetPayload(m) => Self::MixedDataSetPayload(MixedDataSetPayload(
                <B as crate::buffer::TryFromBuffer<A>>::try_from_buffer(m.0)?,
            )),
        })
    }
}
impl<'a> core::convert::TryFrom<&'a [u32]> for MixedDataSet<&'a [u32]> {
    type Error = InvalidData;
    fn try_from(buffer: &'a [u32]) -> Result<Self, Self::Error> {
        if buffer.is_empty() {
            return Err(InvalidData(
                crate::detail::common_err_strings::ERR_SLICE_TOO_SHORT,
            ));
        }
        match u8::from(buffer[0].nibble(2)) {
            HEADER_STATUS => Ok(Self::MixedDataSetHeader(MixedDataSetHeader::try_from(
                buffer,
            )?)),
            PAYLOAD_STATUS => Ok(Self::MixedDataSetPayload(MixedDataSetPayload::try_from(
                buffer,
            )?)),
            _ => Err(InvalidData(ERR_INVALID_STATUS)),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::traits::{Data, Grouped, RebufferInto};
    use crate::{Packets, UmpMessage};
    use pretty_assertions::assert_eq;

    fn full_header() -> MixedDataSetHeader<[u32; 4]> {
        let mut header = MixedDataSetHeader::<[u32; 4]>::new();
        header.set_group(u4::new(4));
        header.set_mds_id(u4::new(0xA));
        header.set_number_of_valid_bytes(0x0120);
        header.set_number_of_chunks(3);
        header.set_number_of_this_chunk(1);
        header.set_manufacturer_id(0x007E);
        header.set_device_id(0xFFFF);
        header.set_sub_id1(0x0001);
        header.set_sub_id2(0x0002);
        header
    }

    #[test]
    fn header_round_trip_and_accessors() {
        let header = full_header();
        let parsed = MixedDataSetHeader::try_from(header.data()).unwrap();
        assert_eq!(parsed.data(), header.data());
        let expected = [0x548A_0120, 0x0003_0001, 0x007E_FFFF, 0x0001_0002];
        assert_eq!(header.data(), &expected);
        let expected = "MixedDataSetHeader([0x548A0120, 0x00030001, 0x007EFFFF, 0x00010002])";
        assert_eq!(std::format!("{header:?}"), expected);
        assert_eq!(parsed.group(), u4::new(4));
        assert_eq!(parsed.mds_id(), u4::new(0xA));
        assert_eq!(parsed.number_of_valid_bytes(), 0x0120);
        assert_eq!(parsed.number_of_chunks(), 3);
        assert_eq!(parsed.number_of_this_chunk(), 1);
        assert_eq!(parsed.manufacturer_id(), 0x007E);
        assert_eq!(parsed.device_id(), 0xFFFF);
        assert_eq!(parsed.sub_id1(), 0x0001);
        assert_eq!(parsed.sub_id2(), 0x0002);
        assert!(!parsed.is_last_chunk());
    }

    #[test]
    fn payload_bytes_and_layout() {
        for len in 0..=PAYLOAD_BYTES {
            let mut bytes = [0u8; PAYLOAD_BYTES];
            for (i, byte) in bytes.iter_mut().take(len).enumerate() {
                *byte = i as u8;
            }
            let mut payload = MixedDataSetPayload::<[u32; 4]>::new();
            payload.set_mds_id(u4::new(0xA));
            payload.set_payload(bytes);
            assert_eq!((payload.mds_id(), payload.payload()), (u4::new(0xA), bytes));
            let parsed = MixedDataSetPayload::try_from(payload.data()).unwrap();
            assert_eq!(parsed.data(), payload.data());
        }
        let mut payload = MixedDataSetPayload::<[u32; 4]>::new();
        payload.set_group(u4::new(4));
        payload.set_mds_id(u4::new(0xA));
        payload.set_payload(core::array::from_fn(|i| i as u8));
        let expected = [0x549A_0001, 0x0203_0405, 0x0607_0809, 0x0A0B_0C0D];
        assert_eq!(payload.data(), &expected);
    }

    #[test]
    fn header_boundaries() {
        for valid in [16u16, 18, 34, u16::MAX] {
            let words = [0x5080_0000 | u32::from(valid), 0, 0, 0];
            assert!(MixedDataSetHeader::try_from(&words[..]).is_ok());
        }
        for valid in [0u16, 15, 17, 33] {
            let words = [0x5080_0000 | u32::from(valid), 0, 0, 0];
            assert!(MixedDataSetHeader::try_from(&words[..]).is_err());
        }
        for (counts, last) in [(0x0003_0003u32, true), (0x0000_0005, false)] {
            let words = [0x5080_0010, counts, 0, 0];
            let header = MixedDataSetHeader::try_from(&words[..]).unwrap();
            assert_eq!(header.is_last_chunk(), last);
        }
    }

    #[test]
    fn rejects_invalid_packets() {
        use crate::detail::common_err_strings::{
            ERR_INCORRECT_UMP_MESSAGE_TYPE, ERR_SLICE_TOO_SHORT,
        };
        let header_cases: [(&[u32], &str); 5] = [
            (&[0x5080_0010, 0, 0], ERR_SLICE_TOO_SHORT),
            (&[0xD080_0010, 0, 0, 0], ERR_INCORRECT_UMP_MESSAGE_TYPE),
            (&[0x5090_0000, 0, 0, 0], ERR_INVALID_STATUS),
            (&[0x5080_0011, 0, 0, 0], ERR_INVALID_VALID_BYTES),
            (&[0x5080_0010, 0x0003_0004, 0, 0], ERR_INVALID_CHUNK_NUMBER),
        ];
        for (words, error) in header_cases {
            assert_eq!(MixedDataSetHeader::try_from(words), Err(InvalidData(error)));
        }
        let payload_cases: [(&[u32], &str); 3] = [
            (&[0x5090_0000, 0, 0], ERR_SLICE_TOO_SHORT),
            (&[0xD090_0000, 0, 0, 0], ERR_INCORRECT_UMP_MESSAGE_TYPE),
            (&[0x5080_0010, 0, 0, 0], ERR_INVALID_STATUS),
        ];
        for (words, error) in payload_cases {
            assert_eq!(
                MixedDataSetPayload::try_from(words),
                Err(InvalidData(error))
            );
        }
    }

    #[test]
    fn group_and_ump_message_dispatch() {
        let header = full_header();
        let group = MixedDataSet::try_from(header.data()).unwrap();
        assert!(matches!(group, MixedDataSet::MixedDataSetHeader(_)));
        assert_eq!(group.data(), header.data());
        let mut packets = header.packets();
        assert_eq!(&*packets.next().unwrap(), header.data());
        let owned: MixedDataSet<std::vec::Vec<u32>> = group.rebuffer_into();
        assert_eq!(owned.data(), group.data());
        let payload = [0x5090_0000, 0, 0, 0];
        assert!(matches!(
            UmpMessage::try_from(header.data()).unwrap(),
            UmpMessage::MixedDataSet(MixedDataSet::MixedDataSetHeader(_))
        ));
        assert!(matches!(
            UmpMessage::try_from(&payload[..]).unwrap(),
            UmpMessage::MixedDataSet(MixedDataSet::MixedDataSetPayload(_))
        ));
    }
}
