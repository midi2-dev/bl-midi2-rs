#[cfg(test)]
mod tests {
    use crate::channel_voice2::ProgramChange;
    use crate::traits::Data;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        use crate::traits::{Channeled, Grouped};

        let mut message = ProgramChange::<[u32; 4]>::new();
        message.set_group(u4::new(0xF));
        message.set_channel(u4::new(0xE));
        message.set_program(u7::new(0x75));
        message.set_bank(Some(u14::new(0x1F5E)));

        assert_eq!(message, ProgramChange([0x4FCE_0001, 0x7500_3E5E, 0x0, 0x0]),);
    }

    #[test]
    fn builder_no_bank() {
        use crate::traits::{Channeled, Grouped};

        let mut message = ProgramChange::<[u32; 4]>::new();
        message.set_group(u4::new(0xF));
        message.set_channel(u4::new(0xE));
        message.set_program(u7::new(0x75));

        assert_eq!(message, ProgramChange([0x4FCE_0000, 0x7500_0000, 0x0, 0x0]),);
    }

    #[test]
    fn program() {
        assert_eq!(
            ProgramChange::try_from(&[0x4FCE_0001, 0x7500_3E5E][..])
                .unwrap()
                .program(),
            u7::new(0x75),
        )
    }

    #[test]
    fn bank() {
        assert_eq!(
            ProgramChange::try_from(&[0x4FCE_0001, 0x7500_3E5E][..])
                .unwrap()
                .bank(),
            Some(u14::new(0x1F5E)),
        )
    }

    #[test]
    fn bank_msb_is_in_byte_2() {
        let mut message = ProgramChange::<[u32; 2]>::new();
        message.set_bank(Some(u14::new(0x7F << 7)));
        assert_eq!(message.data()[1], 0x0000_7F00);
    }

    #[test]
    fn no_bank() {
        assert_eq!(
            ProgramChange::try_from(&[0x4FCE_0000, 0x7500_0000][..])
                .unwrap()
                .bank(),
            None,
        )
    }

    #[test]
    fn rebuffer_mut_slice_to_slice() {
        use crate::RebufferInto;
        let mut buffer = [0x0; 4];
        let mut mut_slice_message = ProgramChange::try_new_with_buffer(&mut buffer[..]).unwrap();
        mut_slice_message.set_program(u7::new(0x4F));
        let slice_message: ProgramChange<&[u32]> = mut_slice_message.rebuffer_into();
        assert_eq!(slice_message.data(), &[0x40C0_0000, 0x4F00_0000][..]);
    }
}
