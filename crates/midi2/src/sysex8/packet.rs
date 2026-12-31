use crate::{
    detail::sysex_ump::{self, Sysex8Layout},
    error, sysex8,
};

#[derive(Eq, PartialEq, Clone)]
pub struct Packet(pub(crate) [u32; 4]);

impl core::fmt::Debug for Packet {
    fn fmt(&self, fmt: &mut core::fmt::Formatter) -> core::fmt::Result {
        crate::detail::debug::fmt_units(fmt, "Packet", &self.0[..])
    }
}

impl<'a> core::convert::TryFrom<&'a [u32]> for Packet {
    type Error = error::InvalidData;
    fn try_from(data: &'a [u32]) -> Result<Self, Self::Error> {
        if data.len() < 4 {
            return Err(error::InvalidData(
                crate::detail::common_err_strings::ERR_SLICE_TOO_SHORT,
            ));
        }

        use crate::detail::BitOps;
        if u8::from(data[0].nibble(0)) != sysex8::UMP_MESSAGE_TYPE {
            return Err(error::InvalidData(
                crate::detail::common_err_strings::ERR_INCORRECT_UMP_MESSAGE_TYPE,
            ));
        }

        validate_packet(data)?;

        Ok(Packet({
            let mut buffer = [0x0; 4];
            let sz = 4.min(data.len());
            buffer[..sz].copy_from_slice(&data[..sz]);
            buffer
        }))
    }
}

impl core::ops::Deref for Packet {
    type Target = [u32];
    fn deref(&self) -> &Self::Target {
        &self.0[..]
    }
}

impl crate::Grouped<[u32; 4]> for Packet {
    fn group(&self) -> crate::ux::u4 {
        use crate::detail::BitOps;
        self.0[0].nibble(1)
    }
    fn set_group(&mut self, group: crate::ux::u4)
    where
        [u32; 4]: crate::buffer::BufferMut,
    {
        use crate::detail::BitOps;
        self.0[0].set_nibble(1, group);
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum PreviousDataValidity {
    Valid,
    Invalid,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum Status {
    Complete,
    Start,
    Continue,
    End,
    UnexpectedEnd(PreviousDataValidity),
}

fn status_from_data(data: &[u32]) -> Result<Status, error::InvalidData> {
    use crate::detail::BitOps;
    use PreviousDataValidity::*;
    use Status::*;
    match u8::from(data[0].nibble(2)) {
        0x0 => Ok(Complete),
        0x1 => Ok(Start),
        0x2 => Ok(Continue),
        0x3 => {
            if data[0].octet(3) == 0 && data[1..4].iter().all(|b| *b == 0x0) {
                // unexpected end
                match u8::from(data[0].nibble(3)) {
                    0x1 => Ok(UnexpectedEnd(Valid)),
                    0xF => Ok(UnexpectedEnd(Invalid)),
                    _ => Ok(End),
                }
            } else {
                Ok(End)
            }
        }
        _ => Err(error::InvalidData("Invalid SysEx8 status byte")),
    }
}

/// Check the status and # of bytes fields of the packet starting at `data[0]`, and return
/// its status.
pub fn validate_packet(data: &[u32]) -> Result<Status, error::InvalidData> {
    let status = status_from_data(data)?;
    validate_number_of_bytes(data, &status)?;
    Ok(status)
}

/// Check the packet's # of bytes field: 1 to 14, or 0xF in an unexpected end packet.
fn validate_number_of_bytes(data: &[u32], status: &Status) -> Result<(), error::InvalidData> {
    use crate::detail::BitOps;
    match (u8::from(data[0].nibble(3)), status) {
        (1..=14, _) | (0xF, Status::UnexpectedEnd(PreviousDataValidity::Invalid)) => Ok(()),
        _ => Err(error::InvalidData(
            sysex8::ERR_INVALID_NUMBER_OF_PAYLOAD_BYTES,
        )),
    }
}

impl Packet {
    pub fn status(&self) -> Status {
        status_from_data(&self.0[..]).unwrap()
    }
    pub fn stream_id(&self) -> u8 {
        sysex8::stream_id_from_packet(&self.0[..])
    }
    pub fn payload(&self) -> sysex_ump::PacketPayload<'_, Sysex8Layout> {
        sysex_ump::PacketPayload::new(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construction() {
        assert!(
            Packet::try_from(&[0x5001_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000,][..]).is_ok()
        );
    }

    #[test]
    fn construction_long_slice() {
        assert!(
            Packet::try_from(&[0x5001_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000, 0x0][..])
                .is_ok()
        );
    }

    #[test]
    fn construction_short_slice() {
        assert_eq!(
            Packet::try_from(&[0x5001_0000, 0x0000_0000, 0x0000_0000][..]),
            Err(error::InvalidData(
                crate::detail::common_err_strings::ERR_SLICE_TOO_SHORT
            )),
        );
    }

    #[test]
    fn construction_incorrect_ump_type() {
        assert_eq!(
            Packet::try_from(&[0x0001_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000][..]),
            Err(error::InvalidData(
                crate::detail::common_err_strings::ERR_INCORRECT_UMP_MESSAGE_TYPE
            )),
        );
    }

    #[test]
    fn complete() {
        assert_eq!(
            Packet::try_from(&[0x5001_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000,][..])
                .unwrap()
                .status(),
            Status::Complete,
        );
    }

    #[test]
    fn start() {
        assert_eq!(
            Packet::try_from(&[0x5011_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000,][..])
                .unwrap()
                .status(),
            Status::Start,
        );
    }

    #[test]
    fn cont() {
        assert_eq!(
            Packet::try_from(&[0x5021_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000,][..])
                .unwrap()
                .status(),
            Status::Continue,
        );
    }

    #[test]
    fn end() {
        assert_eq!(
            Packet::try_from(&[0x5032_0001, 0x0000_0000, 0x0000_0000, 0x0000_0000,][..])
                .unwrap()
                .status(),
            Status::End,
        );
    }

    #[test]
    fn unexpected_end_valid_data() {
        assert_eq!(
            Packet::try_from(&[0x5031_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000,][..])
                .unwrap()
                .status(),
            Status::UnexpectedEnd(PreviousDataValidity::Valid),
        );
    }

    #[test]
    fn unexpected_end_invalid_data() {
        assert_eq!(
            Packet::try_from(&[0x503F_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000,][..])
                .unwrap()
                .status(),
            Status::UnexpectedEnd(PreviousDataValidity::Invalid),
        );
    }

    #[test]
    fn stream_id() {
        assert_eq!(
            Packet::try_from(&[0x5001_0100, 0x0000_0000, 0x0000_0000, 0x0000_0000,][..])
                .unwrap()
                .stream_id(),
            0x1,
        );
    }

    #[test]
    fn group() {
        use crate::Grouped;

        assert_eq!(
            Packet::try_from(&[0x5A01_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000,][..])
                .unwrap()
                .group(),
            crate::num::u4::new(0xA),
        );
    }

    #[test]
    fn payload_empty() {
        assert_eq!(
            Packet::try_from(&[0x5001_0000, 0x0000_0000, 0x0000_0000, 0x0000_0000][..])
                .unwrap()
                .payload()
                .collect::<std::vec::Vec<u8>>(),
            std::vec::Vec::<u8>::new(),
        );
    }

    #[test]
    fn payload_one_item() {
        assert_eq!(
            Packet::try_from(&[0x5002_0001, 0x0000_0000, 0x0000_0000, 0x0000_0000][..])
                .unwrap()
                .payload()
                .collect::<std::vec::Vec<u8>>(),
            std::vec![0x01,]
        );
    }

    #[test]
    fn payload_two_items() {
        assert_eq!(
            Packet::try_from(&[0x5003_0001, 0x0200_0000, 0x0000_0000, 0x0000_0000][..])
                .unwrap()
                .payload()
                .collect::<std::vec::Vec<u8>>(),
            std::vec![0x01, 0x02,]
        );
    }

    #[test]
    fn payload_full() {
        assert_eq!(
            Packet::try_from(&[0x500E_0001, 0x0203_0405, 0x0607_0809, 0x0A0B_0C0D][..])
                .unwrap()
                .payload()
                .collect::<std::vec::Vec<u8>>(),
            std::vec![
                0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D,
            ]
        );
    }

    #[test]
    #[allow(clippy::iter_nth_zero)]
    fn payload_nth_0() {
        assert_eq!(
            Packet::try_from(&[0x500E_0001, 0x0203_0405, 0x0607_0809, 0x0A0B_0C0D][..])
                .unwrap()
                .payload()
                .nth(0),
            Some(0x01),
        );
    }

    #[test]
    fn payload_nth_1() {
        assert_eq!(
            Packet::try_from(&[0x500E_0001, 0x0203_0405, 0x0607_0809, 0x0A0B_0C0D][..])
                .unwrap()
                .payload()
                .nth(1),
            Some(0x02),
        );
    }

    #[test]
    fn payload_nth_5() {
        assert_eq!(
            Packet::try_from(&[0x500E_0001, 0x0203_0405, 0x0607_0809, 0x0A0B_0C0D][..])
                .unwrap()
                .payload()
                .nth(5),
            Some(0x06),
        );
    }

    #[test]
    fn payload_nth_8() {
        assert_eq!(
            Packet::try_from(&[0x500E_0001, 0x0203_0405, 0x0607_0809, 0x0A0B_0C0D][..])
                .unwrap()
                .payload()
                .nth(8),
            Some(0x09),
        );
    }

    #[test]
    fn payload_nth_11() {
        assert_eq!(
            Packet::try_from(&[0x500E_0001, 0x0203_0405, 0x0607_0809, 0x0A0B_0C0D][..])
                .unwrap()
                .payload()
                .nth(11),
            Some(0x0C),
        );
    }

    #[test]
    fn payload_nth_12() {
        assert_eq!(
            Packet::try_from(&[0x500E_0001, 0x0203_0405, 0x0607_0809, 0x0A0B_0C0D][..])
                .unwrap()
                .payload()
                .nth(12),
            Some(0x0D),
        );
    }

    #[test]
    fn payload_nth_13() {
        assert_eq!(
            Packet::try_from(&[0x500E_0001, 0x0203_0405, 0x0607_0809, 0x0A0B_0C0D][..])
                .unwrap()
                .payload()
                .nth(13),
            None,
        );
    }

    #[test]
    fn payload_nth_13_followed_by_next_should_return_none() {
        let buffer = [0x500E_0001, 0x0203_0405, 0x0607_0809, 0x0A0B_0C0D];
        let message = Packet::try_from(&buffer[..]).unwrap();
        let mut iter = message.payload();
        assert_eq!(iter.nth(13), None);
        assert_eq!(iter.next(), None);
    }

    #[test]
    fn payload_call_next_and_the_iterator_length_should_be_one_fewer() {
        let buffer = [0x500E_0001, 0x0203_0405, 0x0607_0809, 0x0A0B_0C0D];
        let message = Packet::try_from(&buffer[..]).unwrap();
        let mut iter = message.payload();
        assert_eq!(iter.len(), 13);
        iter.next();
        assert_eq!(iter.len(), 12);
    }

    #[test]
    #[allow(clippy::iter_nth_zero)]
    fn payload_nth_then_next_returns_the_following_byte() {
        let buffer = [0x5004_0001, 0x0203_0000, 0x0, 0x0];
        let message = Packet::try_from(&buffer[..]).unwrap();
        let mut iter = message.payload();
        assert_eq!(iter.nth(0), Some(0x01));
        assert_eq!(iter.next(), Some(0x02));
        assert_eq!(iter.len(), 1);
    }

    #[test]
    fn payload_over_exhaustive_nth_should_leave_iter_length_0() {
        let buffer = [0x5004_0001, 0x0203_0000, 0x0, 0x0];
        let message = Packet::try_from(&buffer[..]).unwrap();
        let mut iter = message.payload();
        assert_eq!(iter.nth(5), None);
        assert_eq!(iter.len(), 0);
    }

    #[test]
    fn unexpected_end_invalid_data_has_empty_payload() {
        let buffer = [0x503F_0000, 0x0, 0x0, 0x0];
        let message = Packet::try_from(&buffer[..]).unwrap();
        assert_eq!(message.payload().count(), 0);
        assert_eq!(message.payload().next(), None);
    }

    #[test]
    fn construction_zero_number_of_bytes() {
        assert!(Packet::try_from(&[0x5000_0000, 0x0, 0x0, 0x0][..]).is_err());
    }

    #[test]
    fn construction_number_of_bytes_0xf_with_data() {
        assert!(Packet::try_from(&[0x503F_0001, 0x0, 0x0, 0x0][..]).is_err());
    }

    #[test]
    fn construction_number_of_bytes_0xf_with_trailing_data() {
        assert!(Packet::try_from(&[0x503F_0000, 0x0100_0000, 0x0, 0x0][..]).is_err());
    }

    #[test]
    fn construction_number_of_bytes_0xf_in_start_packet() {
        assert!(Packet::try_from(&[0x501F_0000, 0x0, 0x0, 0x0][..]).is_err());
    }

    #[test]
    fn stream_id_non_trivial() {
        let packet = Packet::try_from(&[0x5001_BB00, 0x0, 0x0, 0x0][..]).unwrap();
        assert_eq!(packet.stream_id(), 0xBB);
    }

    #[test]
    fn debug() {
        let packet = Packet::try_from(&[0x5001_BB00, 0x0, 0x0, 0x0][..]).unwrap();
        assert_eq!(
            std::format!("{packet:?}"),
            "Packet([0x5001BB00, 0x00000000, 0x00000000, 0x00000000])"
        );
    }

    #[test]
    fn set_group() {
        use crate::Grouped;
        let mut packet = Packet::try_from(&[0x5401_BB00, 0x0, 0x0, 0x0][..]).unwrap();
        packet.set_group(crate::ux::u4::new(0xA));
        assert_eq!(&*packet, &[0x5A01_BB00, 0x0, 0x0, 0x0][..]);
    }

    #[test]
    fn payload_size_hint_and_count() {
        let buffer = [0x5004_0001, 0x0203_0000, 0x0, 0x0];
        let message = Packet::try_from(&buffer[..]).unwrap();
        let mut iter = message.payload();
        assert_eq!(iter.size_hint(), (3, Some(3)));
        iter.next();
        assert_eq!(iter.size_hint(), (2, Some(2)));
        assert_eq!(iter.count(), 2);
    }
}
