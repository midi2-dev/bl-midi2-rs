#[cfg(test)]
mod tests {
    use crate::channel_voice1::KeyPressure;
    use crate::{
        traits::{Channeled, Grouped},
        ux::*,
    };
    use pretty_assertions::assert_eq;

    #[test]
    fn setters() {
        let mut message = KeyPressure::<[u32; 4]>::new();
        message.set_group(u4::new(0xA));
        message.set_channel(u4::new(0x3));
        message.set_note_number(u7::new(0x7F));
        message.set_pressure(u7::new(0x5C));
        assert_eq!(message, KeyPressure([0x2AA3_7F5C, 0x0, 0x0, 0x0]));
    }

    #[test]
    fn group() {
        assert_eq!(
            KeyPressure::try_from(&[0x2AA3_7F5C_u32][..])
                .unwrap()
                .group(),
            u4::new(0xA),
        );
    }

    #[test]
    fn channel() {
        assert_eq!(
            KeyPressure::try_from(&[0x2AA3_7F5C_u32][..])
                .unwrap()
                .channel(),
            u4::new(0x3),
        );
    }

    #[test]
    fn note_number() {
        assert_eq!(
            KeyPressure::try_from(&[0x2AA3_7F5C_u32][..])
                .unwrap()
                .note_number(),
            u7::new(0x7F),
        );
    }

    #[test]
    fn pressure() {
        assert_eq!(
            KeyPressure::try_from(&[0x2AA3_7F5C_u32][..])
                .unwrap()
                .pressure(),
            u7::new(0x5C),
        );
    }
}
