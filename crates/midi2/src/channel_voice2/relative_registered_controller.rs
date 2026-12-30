#[cfg(test)]
mod tests {
    use crate::channel_voice2::RelativeRegisteredController;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        use crate::traits::{Channeled, Grouped};

        let mut message = RelativeRegisteredController::<[u32; 4]>::new();
        message.set_group(u4::new(0x1));
        message.set_channel(u4::new(0xE));
        message.set_bank(u7::new(0x45));
        message.set_index(u7::new(0x02));
        message.set_controller_data(0xAF525908);

        assert_eq!(
            message,
            RelativeRegisteredController([0x414E_4502, 0xAF525908, 0x0, 0x0,]),
        );
    }

    #[test]
    pub fn bank() {
        assert_eq!(
            RelativeRegisteredController::try_from(&[0x414E_4502, 0xAF525908][..])
                .unwrap()
                .bank(),
            u7::new(0x45),
        );
    }

    #[test]
    pub fn index() {
        assert_eq!(
            RelativeRegisteredController::try_from(&[0x414E_4502, 0xAF525908][..])
                .unwrap()
                .index(),
            u7::new(0x02),
        );
    }

    #[test]
    pub fn controller_data() {
        assert_eq!(
            RelativeRegisteredController::try_from(&[0x414E_4502, 0xAF525908][..])
                .unwrap()
                .controller_data(),
            0xAF525908,
        );
    }
}
