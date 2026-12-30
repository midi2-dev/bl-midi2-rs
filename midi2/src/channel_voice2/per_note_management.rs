#[cfg(test)]
mod tests {
    use crate::channel_voice2::PerNoteManagement;
    use crate::traits::Data;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn setters() {
        use crate::traits::{Channeled, Grouped};

        let mut message = PerNoteManagement::<[u32; 4]>::new();
        message.set_group(u4::new(0xB));
        message.set_channel(u4::new(0x9));
        message.set_note_number(u7::new(0x1C));
        message.set_detach(true);
        message.set_reset(true);

        assert_eq!(message, PerNoteManagement([0x4BF9_1C03, 0x0, 0x0, 0x0]),);
    }

    #[test]
    fn note_number() {
        assert_eq!(
            PerNoteManagement::try_from(&[0x4BF9_1C03, 0x0][..])
                .unwrap()
                .note_number(),
            u7::new(0x1C),
        );
    }

    #[test]
    fn detach() {
        assert!(PerNoteManagement::try_from(&[0x4BF9_1C03, 0x0][..])
            .unwrap()
            .detach(),);
    }

    #[test]
    fn detach_is_bit_1() {
        let mut message = PerNoteManagement::<[u32; 2]>::new();
        message.set_detach(true);
        assert_eq!(message.data()[0] & 0xFF, 0b10);
    }

    #[test]
    fn reset_is_bit_0() {
        let mut message = PerNoteManagement::<[u32; 2]>::new();
        message.set_reset(true);
        assert_eq!(message.data()[0] & 0xFF, 0b01);
    }

    #[test]
    fn reset() {
        assert!(PerNoteManagement::try_from(&[0x4BF9_1C03, 0x0][..])
            .unwrap()
            .reset(),);
    }
}
