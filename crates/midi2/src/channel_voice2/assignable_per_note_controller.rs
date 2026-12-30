#[cfg(test)]
mod tests {
    use crate::channel_voice2::AssignablePerNoteController;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        use crate::traits::{Channeled, Grouped};

        let mut message = AssignablePerNoteController::<[u32; 4]>::new();
        message.set_group(u4::new(0x2));
        message.set_channel(u4::new(0x4));
        message.set_note_number(u7::new(0x6F));
        message.set_index(0xB1);
        message.set_controller_data(0x46105EE5);

        assert_eq!(
            message,
            AssignablePerNoteController([0x4214_6FB1, 0x46105EE5, 0x0, 0x0,]),
        );
    }

    #[test]
    fn group() {
        use crate::traits::Grouped;
        assert_eq!(
            AssignablePerNoteController::try_from(&[0x4214_6FB1, 0x46105EE5][..])
                .unwrap()
                .group(),
            u4::new(0x2),
        );
    }

    #[test]
    fn channel() {
        use crate::traits::Channeled;
        assert_eq!(
            AssignablePerNoteController::try_from(&[0x4214_6FB1, 0x46105EE5][..])
                .unwrap()
                .channel(),
            u4::new(0x4),
        );
    }

    #[test]
    fn note_number() {
        assert_eq!(
            AssignablePerNoteController::try_from(&[0x4214_6FB1, 0x46105EE5][..])
                .unwrap()
                .note_number(),
            u7::new(0x6F),
        );
    }

    #[test]
    fn index() {
        assert_eq!(
            AssignablePerNoteController::try_from(&[0x4214_6FB1, 0x46105EE5][..])
                .unwrap()
                .index(),
            0xB1,
        );
    }

    #[test]
    fn controller_data() {
        assert_eq!(
            AssignablePerNoteController::try_from(&[0x4214_6FB1, 0x46105EE5][..])
                .unwrap()
                .controller_data(),
            0x46105EE5,
        );
    }
}
