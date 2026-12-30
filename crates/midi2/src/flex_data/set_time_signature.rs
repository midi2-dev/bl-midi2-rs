#[cfg(test)]
mod tests {
    use crate::flex_data::SetTimeSignature;
    use crate::{flex_data::FlexDataMessage, traits::Grouped, ux::u4};
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        let mut message = SetTimeSignature::<[u32; 4]>::new();
        message.set_group(u4::new(0xA));
        message.set_numerator(0xCD);
        message.set_denominator(0x90);
        message.set_number_of_32nd_notes(0x7E);
        assert_eq!(
            message,
            SetTimeSignature([0xDA10_0001, 0xCD90_7E00, 0x0, 0x0,]),
        );
    }

    #[test]
    fn numerator() {
        assert_eq!(
            SetTimeSignature::try_from(&[0xDA10_0001, 0xCD90_7E00, 0x0, 0x0][..])
                .unwrap()
                .numerator(),
            0xCD,
        );
    }

    #[test]
    fn denominator() {
        assert_eq!(
            SetTimeSignature::try_from(&[0xDA10_0001, 0xCD90_7E00, 0x0, 0x0][..])
                .unwrap()
                .denominator(),
            0x90,
        );
    }

    #[test]
    fn number_of_32nd_notes() {
        assert_eq!(
            SetTimeSignature::try_from(&[0xDA10_0001, 0xCD90_7E00, 0x0, 0x0][..])
                .unwrap()
                .number_of_32nd_notes(),
            0x7E,
        );
    }

    #[test]
    fn bank() {
        assert_eq!(
            SetTimeSignature::try_from(&[0xDA10_0001, 0xCD90_7E00, 0x0, 0x0][..])
                .unwrap()
                .bank(),
            crate::flex_data::Bank::SetupAndPerformance,
        );
    }

    #[test]
    fn status() {
        assert_eq!(
            SetTimeSignature::try_from(&[0xDA10_0001, 0xCD90_7E00, 0x0, 0x0][..])
                .unwrap()
                .status(),
            0x01,
        );
    }
}
