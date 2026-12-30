#![doc = include_str!("system_common/README.md")]

pub(crate) const UMP_MESSAGE_TYPE: u8 = 0x1;

mod generated;
mod packet;
mod song_position_pointer;
mod song_select;
mod time_code;

pub use generated::*;
pub use packet::Packet;

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn tune_request_one_byte_is_a_whole_message() {
        assert!(TuneRequest::try_from(&[0xF6_u8][..]).is_ok());
    }

    #[test]
    fn tune_request_data_bytes_are_one_byte() {
        use crate::Data;
        let message = TuneRequest::<[u8; 3]>::new();
        assert_eq!(message.data(), &[0xF6]);
    }

    #[test]
    fn timing_clock_bytes_data() {
        use crate::Data;
        assert_eq!(
            TimingClock::try_from(&[0xF8_u8][..]).unwrap().data(),
            &[0xF8_u8][..]
        );
    }

    #[test]
    fn start_bytes_data() {
        use crate::Data;
        assert_eq!(
            Start::try_from(&[0xFA_u8][..]).unwrap().data(),
            &[0xFA_u8][..]
        );
    }

    #[test]
    fn continue_bytes_data() {
        use crate::Data;
        assert_eq!(
            Continue::try_from(&[0xFB_u8][..]).unwrap().data(),
            &[0xFB_u8][..]
        );
    }

    #[test]
    fn stop_bytes_data() {
        use crate::Data;
        assert_eq!(
            Stop::try_from(&[0xFC_u8][..]).unwrap().data(),
            &[0xFC_u8][..]
        );
    }

    #[test]
    fn active_sensing_bytes_data() {
        use crate::Data;
        assert_eq!(
            ActiveSensing::try_from(&[0xFE_u8][..]).unwrap().data(),
            &[0xFE_u8][..]
        );
    }

    #[test]
    fn reset_bytes_data() {
        use crate::Data;
        assert_eq!(
            Reset::try_from(&[0xFF_u8][..]).unwrap().data(),
            &[0xFF_u8][..]
        );
    }

    #[test]
    fn from_byte_data() {
        assert_eq!(
            SystemCommon::try_from(&[0xF3_u8, 0x4D][..]),
            SongSelect::try_from(&[0xF3_u8, 0x4D][..]).map(|m| m.into())
        );
    }

    #[test]
    fn from_ump_data() {
        assert_eq!(
            SystemCommon::try_from(&[0x15F1_5F00_u32][..]),
            TimeCode::try_from(&[0x15F1_5F00_u32][..]).map(|m| m.into())
        );
    }

    #[test]
    fn packets() {
        use crate::Packets;

        let message = SystemCommon::try_from(&[0x15F1_5F00_u32][..]).unwrap();
        let mut packets = message.packets();

        assert_eq!(&*packets.next().unwrap(), &[0x15F1_5F00_u32][..]);
        assert_eq!(packets.next(), None);
    }

    #[test]
    fn rebuffer_from_array() {
        use crate::ArrayRebufferFrom;

        let message = SystemCommon::try_from(&[0x15F1_5F00_u32][..]).unwrap();
        let _ = SystemCommon::<[u32; 1]>::array_rebuffer_from(message);
    }

    #[test]
    fn rebuffer_from_array_bytes() {
        use crate::ArrayRebufferFrom;

        let message = SystemCommon::try_from(&[0xF3_u8, 0x4D][..]).unwrap();
        let _ = SystemCommon::<[u8; 3]>::array_rebuffer_from(message);
    }
}
