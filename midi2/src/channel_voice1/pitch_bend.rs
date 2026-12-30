#[cfg(test)]
mod tests {
    use crate::channel_voice1::PitchBend;
    use crate::{
        traits::{Channeled, Grouped},
        ux::*,
    };
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        let mut message = PitchBend::<[u32; 4]>::new();
        message.set_group(u4::new(0x1));
        message.set_channel(u4::new(0xE));
        message.set_bend(u14::new(0x147));
        assert_eq!(message, PitchBend([0x21EE_4702, 0x0, 0x0, 0x0]));
    }

    #[test]
    fn group() {
        assert_eq!(
            PitchBend::try_from(&[0x21EE_4702_u32][..]).unwrap().group(),
            u4::new(0x1),
        );
    }

    #[test]
    fn channel() {
        assert_eq!(
            PitchBend::try_from(&[0x21EE_4702_u32][..])
                .unwrap()
                .channel(),
            u4::new(0xE),
        );
    }

    #[test]
    fn bend() {
        assert_eq!(
            PitchBend::try_from(&[0x21EE_4702_u32][..]).unwrap().bend(),
            u14::new(0x147)
        );
    }
}
