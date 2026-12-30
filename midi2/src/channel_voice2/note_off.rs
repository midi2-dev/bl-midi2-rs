#[cfg(test)]
mod tests {
    use crate::channel_voice2::{attribute::Attribute, NoteOff};
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        use crate::traits::{Channeled, Grouped};

        let mut message = NoteOff::<[u32; 4]>::new();
        message.set_group(u4::new(0x2));
        message.set_channel(u4::new(0x4));
        message.set_note_number(u7::new(0x4E));
        message.set_velocity(0x9DE6);
        message.set_attribute(Some(Attribute::ManufacturerSpecific(0xCC6E)));

        assert_eq!(message, NoteOff([0x4284_4E01, 0x9DE6_CC6E, 0x0, 0x0]),);
    }

    #[test]
    fn builder_no_attribute() {
        use crate::traits::{Channeled, Grouped};

        let mut message = NoteOff::<[u32; 4]>::new();
        message.set_group(u4::new(0x2));
        message.set_channel(u4::new(0x4));
        message.set_note_number(u7::new(0x4E));
        message.set_velocity(0x9DE6);

        assert_eq!(message, NoteOff([0x4284_4E00, 0x9DE6_0000, 0x0, 0x0]),);
    }

    #[test]
    fn note_number() {
        assert_eq!(
            NoteOff::try_from(&[0x4284_4E01, 0x9DE6_CC6E][..])
                .unwrap()
                .note_number(),
            u7::new(0x4E),
        );
    }

    #[test]
    fn volocity() {
        assert_eq!(
            NoteOff::try_from(&[0x4284_4E01, 0x9DE6_CC6E][..])
                .unwrap()
                .velocity(),
            0x9DE6,
        );
    }

    #[test]
    fn attribute() {
        assert_eq!(
            NoteOff::try_from(&[0x4284_4E01, 0x9DE6_CC6E][..])
                .unwrap()
                .attribute(),
            Some(Attribute::ManufacturerSpecific(0xCC6E)),
        );
    }
}
