#[cfg(test)]
mod tests {
    use crate::flex_data::SetMetronome;
    use crate::{traits::Grouped, ux::u4};
    use pretty_assertions::assert_eq;

    #[test]
    fn setters() {
        let mut message = SetMetronome::<[u32; 4]>::new();
        message.set_group(u4::new(0x1));
        message.set_number_of_clocks_per_primary_click(0x9B);
        message.set_bar_accent1(0x4A);
        message.set_bar_accent2(0xFE);
        message.set_bar_accent3(0x56);
        message.set_number_of_subdivision_clicks1(0xB8);
        message.set_number_of_subdivision_clicks2(0x1B);
        assert_eq!(
            message,
            SetMetronome([0xD110_0002, 0x9B4A_FE56, 0xB81B_0000, 0x0,]),
        );
    }

    #[test]
    fn number_of_clocks_per_primary_click() {
        assert_eq!(
            SetMetronome::try_from(&[0xD110_0002, 0x9B4A_FE56, 0xB81B_0000, 0x0][..])
                .unwrap()
                .number_of_clocks_per_primary_click(),
            0x9B,
        );
    }

    #[test]
    fn bar_accent1() {
        assert_eq!(
            SetMetronome::try_from(&[0xD110_0002, 0x9B4A_FE56, 0xB81B_0000, 0x0][..])
                .unwrap()
                .bar_accent1(),
            0x4A,
        );
    }

    #[test]
    fn bar_accent2() {
        assert_eq!(
            SetMetronome::try_from(&[0xD110_0002, 0x9B4A_FE56, 0xB81B_0000, 0x0][..])
                .unwrap()
                .bar_accent2(),
            0xFE,
        );
    }

    #[test]
    fn bar_accent3() {
        assert_eq!(
            SetMetronome::try_from(&[0xD110_0002, 0x9B4A_FE56, 0xB81B_0000, 0x0][..])
                .unwrap()
                .bar_accent3(),
            0x56,
        );
    }

    #[test]
    fn number_of_subdivision_clicks1() {
        assert_eq!(
            SetMetronome::try_from(&[0xD110_0002, 0x9B4A_FE56, 0xB81B_0000, 0x0][..])
                .unwrap()
                .number_of_subdivision_clicks1(),
            0xB8,
        );
    }

    #[test]
    fn number_of_subdivision_clicks2() {
        assert_eq!(
            SetMetronome::try_from(&[0xD110_0002, 0x9B4A_FE56, 0xB81B_0000, 0x0][..])
                .unwrap()
                .number_of_subdivision_clicks2(),
            0x1B,
        );
    }
}
