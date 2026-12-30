#[cfg(test)]
mod tests {
    use crate::system_common::SongPositionPointer;
    use crate::traits::Data;
    use crate::{traits::Grouped, ux::*};
    use pretty_assertions::assert_eq;

    #[test]
    fn data_bytes_include_the_msb() {
        let mut message = SongPositionPointer::<[u8; 3]>::new();
        message.set_position(u14::new(0x367D));
        assert_eq!(message.data(), &[0xF2, 0x7D, 0x6C]);
    }

    #[test]
    fn two_bytes_is_too_short() {
        assert!(SongPositionPointer::try_from(&[0xF2_u8, 0x7D][..]).is_err());
    }

    #[test]
    fn setters() {
        let mut message = SongPositionPointer::<[u32; 4]>::new();
        message.set_group(u4::new(0xA));
        message.set_position(u14::new(0x367D));
        assert_eq!(message, SongPositionPointer([0x1AF2_7D6C, 0x0, 0x0, 0x0]),);
    }

    #[test]
    fn setters_bytes() {
        let mut message = SongPositionPointer::<[u8; 3]>::new();
        message.set_position(u14::new(0x367D));
        assert_eq!(message, SongPositionPointer([0xF2, 0x7D, 0x6C]),);
    }

    #[test]
    fn group() {
        assert_eq!(
            SongPositionPointer::try_from(&[0x1AF2_7D6C_u32][..])
                .unwrap()
                .group(),
            u4::new(0xA),
        );
    }

    #[test]
    fn position() {
        assert_eq!(
            SongPositionPointer::try_from(&[0x1AF2_7D6C_u32][..])
                .unwrap()
                .position(),
            u14::new(0x367D),
        );
    }

    #[test]
    fn position_bytes() {
        assert_eq!(
            SongPositionPointer::try_from(&[0xF2_u8, 0x7D, 0x6C][..])
                .unwrap()
                .position(),
            u14::new(0x367D),
        );
    }

    #[test]
    fn packets() {
        use crate::Packets;

        let message = SongPositionPointer::try_from(&[0x1AF2_7D6C][..]).unwrap();

        let mut packets = message.packets();
        assert_eq!(&*packets.next().unwrap(), &[0x1AF2_7D6C][..]);
        assert_eq!(packets.next(), None);
    }
}
