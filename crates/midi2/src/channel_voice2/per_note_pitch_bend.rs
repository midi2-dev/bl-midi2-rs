#[cfg(test)]
mod tests {
    use crate::channel_voice2::PerNotePitchBend;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        use crate::traits::{Channeled, Grouped};

        let mut message = PerNotePitchBend::<[u32; 4]>::new();
        message.set_group(u4::new(0x9));
        message.set_channel(u4::new(0x2));
        message.set_note_number(u7::new(0x76));
        message.set_pitch_bend_data(0x2AD74672);

        assert_eq!(
            message,
            PerNotePitchBend([0x4962_7600, 0x2AD74672, 0x0, 0x0]),
        );
    }

    #[test]
    fn note_number() {
        assert_eq!(
            PerNotePitchBend::try_from(&[0x4962_7600, 0x2AD74672][..])
                .unwrap()
                .note_number(),
            u7::new(0x76),
        );
    }

    #[test]
    fn pitch_bend_data() {
        assert_eq!(
            PerNotePitchBend::try_from(&[0x4962_7600, 0x2AD74672][..])
                .unwrap()
                .pitch_bend_data(),
            0x2AD74672,
        );
    }
}
