#[cfg(test)]
mod tests {
    use crate::ump_stream::{Direction, FunctionBlockInfo, Midi1Port, UiHint};
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        let mut message = FunctionBlockInfo::<[u32; 4]>::new();
        message.set_active(true);
        message.set_function_block_number(u7::new(0x11));
        message.set_first_group(u4::new(0xD));
        message.set_number_of_groups_spanned(0x8);
        message.set_midi_ci_version(0x1);
        message.set_max_number_of_midi_ci_streams(0x20);
        message.set_ui_hint(UiHint::SenderReceiver);
        message.set_midi1_port(Some(Midi1Port::DontRestrictBandwidth));
        message.set_direction(Direction::Output);

        assert_eq!(
            message,
            FunctionBlockInfo([0xF011_9136, 0x0D08_0120, 0x0, 0x0,])
        )
    }

    #[test]
    fn active() {
        assert_eq!(
            FunctionBlockInfo::try_from(&[0xF011_9136, 0x0D08_0120, 0x0, 0x0][..])
                .unwrap()
                .active(),
            true
        );
    }

    #[test]
    fn function_block_number() {
        assert_eq!(
            FunctionBlockInfo::try_from(&[0xF011_9136, 0x0D08_0120, 0x0, 0x0][..])
                .unwrap()
                .function_block_number(),
            u7::new(0x11),
        );
    }

    #[test]
    fn first_group() {
        assert_eq!(
            FunctionBlockInfo::try_from(&[0xF011_9136, 0x0D08_0120, 0x0, 0x0][..])
                .unwrap()
                .first_group(),
            u4::new(0xD),
        );
    }

    #[test]
    fn number_of_groups_spanned() {
        assert_eq!(
            FunctionBlockInfo::try_from(&[0xF011_9136, 0x0D08_0120, 0x0, 0x0][..])
                .unwrap()
                .number_of_groups_spanned(),
            0x8,
        );
    }

    #[test]
    fn midi_ci_version() {
        assert_eq!(
            FunctionBlockInfo::try_from(&[0xF011_9136, 0x0D08_0120, 0x0, 0x0][..])
                .unwrap()
                .midi_ci_version(),
            0x1,
        );
    }

    #[test]
    fn max_number_of_midi_ci_streams() {
        assert_eq!(
            FunctionBlockInfo::try_from(&[0xF011_9136, 0x0D08_0120, 0x0, 0x0][..])
                .unwrap()
                .max_number_of_midi_ci_streams(),
            0x20,
        );
    }

    #[test]
    fn ui_hint() {
        assert_eq!(
            FunctionBlockInfo::try_from(&[0xF011_9136, 0x0D08_0120, 0x0, 0x0][..])
                .unwrap()
                .ui_hint(),
            UiHint::SenderReceiver,
        );
    }

    #[test]
    fn midi1_port() {
        assert_eq!(
            FunctionBlockInfo::try_from(&[0xF011_9136, 0x0D08_0120, 0x0, 0x0][..])
                .unwrap()
                .midi1_port(),
            Some(Midi1Port::DontRestrictBandwidth),
        );
    }

    #[test]
    fn direction() {
        assert_eq!(
            FunctionBlockInfo::try_from(&[0xF011_9136, 0x0D08_0120, 0x0, 0x0][..])
                .unwrap()
                .direction(),
            Direction::Output,
        );
    }
}
