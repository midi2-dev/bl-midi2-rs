#[cfg(test)]
mod tests {
    use crate::channel_voice2::ControlChange;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn setters() {
        use crate::traits::{Channeled, Grouped};
        let mut message = ControlChange::<[u32; 4]>::new();
        message.set_group(u4::new(0x3));
        message.set_channel(u4::new(0x9));
        message.set_control(u7::new(0x30));
        message.set_control_change_data(0x2468_1012);

        assert_eq!(message, ControlChange([0x43B9_3000, 0x2468_1012, 0x0, 0x0]));
    }

    #[test]
    fn control() {
        assert_eq!(
            ControlChange::try_from(&[0x43B9_3000, 0x2468_1012][..])
                .unwrap()
                .control(),
            u7::new(0x30),
        );
    }

    #[test]
    fn control_change_data() {
        assert_eq!(
            ControlChange::try_from(&[0x43B9_3000, 0x2468_1012][..])
                .unwrap()
                .control_change_data(),
            0x2468_1012,
        );
    }
}
