#[cfg(test)]
mod tests {
    use crate::channel_voice2::ChannelPitchBend;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        use crate::traits::{Channeled, Grouped};

        let mut message = ChannelPitchBend::<[u32; 4]>::new();
        message.set_group(u4::new(0xB));
        message.set_channel(u4::new(0x9));
        message.set_pitch_bend_data(0x08306AF8);

        assert_eq!(
            message,
            ChannelPitchBend([0x4BE9_0000, 0x0830_6AF8, 0x0, 0x0]),
        );
    }

    #[test]
    fn pitch_bend_data() {
        assert_eq!(
            ChannelPitchBend::try_from(&[0x4BE9_0000, 0x0830_6AF8][..])
                .unwrap()
                .pitch_bend_data(),
            0x0830_6AF8,
        );
    }
}
