#[cfg(test)]
mod tests {
    use crate::channel_voice2::{controller, RegisteredPerNoteController};
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        use crate::traits::{Channeled, Grouped};

        let mut message = RegisteredPerNoteController::<[u32; 4]>::new();
        message.set_group(u4::new(0x4));
        message.set_channel(u4::new(0x5));
        message.set_note_number(u7::new(0x6C));
        message.set_controller(controller::Controller::Volume(0xE1E35E92));

        assert_eq!(
            message,
            RegisteredPerNoteController([0x4405_6C07, 0xE1E35E92, 0x0, 0x0,]),
        );
    }

    #[test]
    fn note_number() {
        assert_eq!(
            RegisteredPerNoteController::try_from(&[0x4405_6C07, 0xE1E35E92][..])
                .unwrap()
                .note_number(),
            u7::new(0x6C),
        );
    }

    #[test]
    fn controller() {
        assert_eq!(
            RegisteredPerNoteController::try_from(&[0x4405_6C07, 0xE1E35E92][..])
                .unwrap()
                .controller(),
            controller::Controller::Volume(0xE1E35E92),
        );
    }
}
