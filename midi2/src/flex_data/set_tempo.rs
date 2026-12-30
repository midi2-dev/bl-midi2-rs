#[cfg(test)]
mod tests {
    use crate::flex_data::SetTempo;
    use crate::{traits::Grouped, ux::u4};
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        let mut message = SetTempo::<[u32; 4]>::new();
        message.set_group(u4::new(0x7));
        message.set_number_of_10_nanosecond_units_per_quarter_note(0xF751FE05);
        assert_eq!(message, SetTempo([0xD710_0000, 0xF751_FE05, 0x0, 0x0,]),);
    }

    #[test]
    fn number_of_10_nanosecond_units_per_quarter_note() {
        assert_eq!(
            SetTempo::try_from(&[0xD710_0000, 0xF751_FE05, 0x0, 0x0][..])
                .unwrap()
                .number_of_10_nanosecond_units_per_quarter_note(),
            0xF751FE05,
        );
    }
}
