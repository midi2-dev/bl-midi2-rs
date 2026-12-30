mod generated;
mod packet;

pub use generated::*;
pub use packet::Packet;

pub(crate) const UMP_MESSAGE_TYPE: u8 = 0x0;

#[cfg(test)]
mod timestamp_tests {
    use super::*;
    use crate::traits::{Data, RebufferInto};
    use pretty_assertions::assert_eq;

    #[test]
    fn from_data() {
        assert_eq!(
            Timestamp::try_from(&[0x0020_1234][..]),
            Ok(Timestamp(&[0x0020_1234][..]))
        );
    }

    #[test]
    fn time_data() {
        assert_eq!(
            Timestamp::try_from(&[0x0020_1234][..]).unwrap().time_data(),
            0x1234,
        );
    }

    #[test]
    fn new() {
        let message = Timestamp::<std::vec::Vec<u32>>::new();
        assert_eq!(message, Timestamp(std::vec![0x0020_0000]));
    }

    #[test]
    fn try_new() {
        let message = Timestamp::<[u32; 1]>::try_new();
        assert_eq!(message, Ok(Timestamp([0x0020_0000])));
    }

    #[test]
    fn try_new_fail() {
        let message = Timestamp::<[u32; 0]>::try_new();
        assert_eq!(message, Err(crate::error::BufferOverflow));
    }

    #[test]
    fn new_arr() {
        let message = Timestamp::<[u32; 4]>::new();
        assert_eq!(message, Timestamp([0x0020_0000, 0x0, 0x0, 0x0]));
    }

    #[test]
    fn rebuffer_into() {
        let message = Timestamp::<[u32; 4]>::new();
        let rebuffered: Timestamp<std::vec::Vec<u32>> = message.rebuffer_into();
        assert_eq!(rebuffered.data(), Timestamp(std::vec![0x0020_0000]).data());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn from_data() {
        assert_eq!(
            Utility::try_from(&[0x0010_1234][..]),
            Ok(Utility::Clock(Clock::try_from(&[0x0010_1234][..]).unwrap()))
        );
    }

    #[test]
    fn packets() {
        use crate::Packets;

        let message = Utility::try_from(&[0x0010_1234][..]).unwrap();

        let mut packets = message.packets();
        assert_eq!(&*packets.next().unwrap(), &[0x0010_1234][..]);
        assert_eq!(packets.next(), None);
    }

    #[test]
    fn rebuffer_from() {
        use crate::ArrayRebufferFrom;

        let message = Utility::try_from(&[0x0010_1234][..]).unwrap();
        let _ = Utility::<[u32; 1]>::array_rebuffer_from(message);
    }

    #[test]
    fn delta_clock_stamp_try_from() {
        DeltaClockstamp::try_from(&[0x0040_0000][..]).unwrap();
    }

    #[test]
    fn delta_clock_stamp_u20() {
        use crate::ux::u20;

        let dc = DeltaClockstamp::try_from(&[0x004A_BCDE][..]).unwrap();
        assert_eq!(dc.time_data(), u20::new(0xABCDE));

        let buffer: [u32; 4] = [0, 0, 0, 0];
        let mut dc = DeltaClockstamp::try_new_with_buffer(buffer).unwrap();
        dc.set_time_data(u20::new(0x1_2345));
        assert_eq!(dc.time_data(), u20::new(0x1_2345));
    }

    #[test]
    fn delta_clock_stamp_tpq_try_from() {
        DeltaClockstampTpq::try_from(&[0x0030_0000][..]).unwrap();
    }

    #[test]
    fn time_stamp_try_from() {
        Timestamp::try_from(&[0x0020_0000][..]).unwrap();
    }
}
