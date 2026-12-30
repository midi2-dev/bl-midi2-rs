#[cfg(test)]
mod tests {
    use crate::channel_voice2::KeyPressure;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        use crate::traits::{Channeled, Grouped};

        let mut message = KeyPressure::<[u32; 4]>::new();
        message.set_group(u4::new(0xB));
        message.set_channel(u4::new(0xC));
        message.set_note_number(u7::new(0x59));
        message.set_key_pressure_data(0xC0B83064);
        assert_eq!(message, KeyPressure([0x4BAC_5900, 0xC0B83064, 0x0, 0x0]),);
    }

    #[test]
    fn note_number() {
        assert_eq!(
            KeyPressure::try_from(&[0x4BAC_5900, 0xC0B83064][..])
                .unwrap()
                .note_number(),
            u7::new(0x59),
        );
    }

    #[test]
    fn key_pressure_data() {
        assert_eq!(
            KeyPressure::try_from(&[0x4BAC_5900, 0xC0B83064][..])
                .unwrap()
                .key_pressure_data(),
            0xC0B83064,
        );
    }
}
