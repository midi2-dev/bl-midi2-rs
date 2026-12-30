#![doc = include_str!("channel_voice1/README.md")]

mod channel_pressure;
mod control_change;
mod generated;
mod key_pressure;
mod note_off;
mod note_on;
mod packet;
mod pitch_bend;
mod program_change;

pub use generated::*;
pub use packet::Packet;

pub(crate) const UMP_MESSAGE_TYPE: u8 = 0x2;

#[cfg(test)]
mod test {
    use super::*;
    use crate::{
        ux::*, ArrayRebufferInto, Channeled, Data, FromBytes, FromUmp, Grouped, Packets,
        RebufferInto, TryFromBytes, TryFromUmp, TryRebufferInto,
    };
    use pretty_assertions::assert_eq;

    static_assertions::assert_impl_all!(ChannelVoice1<&[u32]>: Clone);
    static_assertions::assert_impl_all!(ChannelVoice1<&[u32]>: Copy);

    #[test]
    fn channel() {
        assert_eq!(
            ChannelVoice1::try_from(&[0x2FD6_0900_u32][..])
                .unwrap()
                .channel(),
            u4::new(0x6),
        );
    }

    #[test]
    fn channel_bytes() {
        assert_eq!(
            ChannelVoice1::try_from(&[0xD6_u8, 0x09_u8][..])
                .unwrap()
                .channel(),
            u4::new(0x6),
        );
    }

    #[test]
    fn group() {
        assert_eq!(
            ChannelVoice1::try_from(&[0x2FD6_0900_u32][..])
                .unwrap()
                .group(),
            u4::new(0xF),
        );
    }

    #[test]
    fn from_bytes() {
        let buffer = [0xD6_u8, 0x09_u8];
        let borrowed = ChannelVoice1::try_from(&buffer[..]).unwrap();
        let owned = ChannelVoice1::<std::vec::Vec<u32>>::from_bytes(borrowed);
        assert_eq!(owned.data(), &[0x20D6_0900]);
    }

    #[test]
    fn from_ump() {
        let buffer = [0x20D6_0900_u32];
        let borrowed = ChannelVoice1::try_from(&buffer[..]).unwrap();
        let owned = ChannelVoice1::<std::vec::Vec<u8>>::from_ump(borrowed);
        assert_eq!(owned.data(), &[0xD6, 0x09]);
    }

    #[test]
    fn try_from_bytes() {
        let buffer = [0xD6_u8, 0x09_u8];
        let borrowed = ChannelVoice1::try_from(&buffer[..]).unwrap();
        let owned = ChannelVoice1::<[u32; 5]>::try_from_bytes(borrowed).unwrap();
        assert_eq!(owned.data(), &[0x20D6_0900]);
    }

    #[test]
    fn try_from_ump() {
        let buffer = [0x20D6_0900_u32];
        let borrowed = ChannelVoice1::try_from(&buffer[..]).unwrap();
        let owned = ChannelVoice1::<[u8; 3]>::try_from_ump(borrowed).unwrap();
        assert_eq!(owned.data(), &[0xD6, 0x09]);
    }

    #[test]
    fn copy() {
        let buffer = [0x20D6_0900_u32];
        let borrowed = ChannelVoice1::try_from(&buffer[..]).unwrap();
        let copied = borrowed;
        assert_eq!(borrowed.data(), copied.data());
    }

    #[test]
    fn rebuffer_into() {
        let message: ChannelVoice1<std::vec::Vec<u32>> =
            ChannelVoice1::try_from(&[0x2FD6_0900_u32][..])
                .unwrap()
                .rebuffer_into();
        assert_eq!(message.data(), &[0x2FD6_0900]);
    }

    #[test]
    fn try_rebuffer_into() {
        let message: ChannelVoice1<[u32; 4]> = ChannelVoice1::try_from(&[0x2FD6_0900_u32][..])
            .unwrap()
            .try_rebuffer_into()
            .unwrap();
        assert_eq!(message.data(), &[0x2FD6_0900]);
    }

    #[test]
    fn packets() {
        let message = ChannelVoice1::try_from(&[0x2FD6_0900_u32][..]).unwrap();
        let mut packets = message.packets();
        assert_eq!(&*packets.next().unwrap(), &[0x2FD6_0900_u32][..]);
        assert_eq!(packets.next(), None);
    }

    #[test]
    fn rebuffer_from_array() {
        let borrowed = ChannelVoice1::try_from(&[0x2FD6_0900_u32][..]).unwrap();
        let _owned: ChannelVoice1<[u32; 4]> = borrowed.array_rebuffer_into();
    }

    #[test]
    fn rebuffer_from_array_small() {
        let borrowed = ChannelVoice1::try_from(&[0x2FD6_0900_u32][..]).unwrap();
        let _owned: ChannelVoice1<[u32; 1]> = borrowed.array_rebuffer_into();
    }

    #[test]
    fn rebuffer_from_array_bytes() {
        let borrowed = ChannelVoice1::try_from(&[0xD6_u8, 0x09_u8][..]).unwrap();
        let _owned: ChannelVoice1<[u8; 3]> = borrowed.array_rebuffer_into();
    }
}
