#[cfg(test)]
mod tests {
    use crate::channel_voice2::RelativeAssignableController;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        use crate::traits::{Channeled, Grouped};

        let mut message = RelativeAssignableController::<[u32; 4]>::new();
        message.set_group(u4::new(0x3));
        message.set_channel(u4::new(0x1));
        message.set_bank(u7::new(0x24));
        message.set_index(u7::new(0x52));
        message.set_controller_data(0x898874E4);

        assert_eq!(
            message,
            RelativeAssignableController([0x4351_2452, 0x898874E4, 0x0, 0x0,]),
        );
    }

    #[test]
    pub fn bank() {
        assert_eq!(
            RelativeAssignableController::try_from(&[0x4351_2452, 0x898874E4][..])
                .unwrap()
                .bank(),
            u7::new(0x24),
        );
    }

    #[test]
    pub fn index() {
        assert_eq!(
            RelativeAssignableController::try_from(&[0x4351_2452, 0x898874E4][..])
                .unwrap()
                .index(),
            u7::new(0x52),
        );
    }

    #[test]
    pub fn controller_data() {
        assert_eq!(
            RelativeAssignableController::try_from(&[0x4351_2452, 0x898874E4][..])
                .unwrap()
                .controller_data(),
            0x898874E4,
        );
    }
}
