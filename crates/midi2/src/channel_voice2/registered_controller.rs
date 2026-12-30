#[cfg(test)]
mod tests {
    use crate::channel_voice2::RegisteredController;
    use crate::traits::Data;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        use crate::traits::{Channeled, Grouped};

        let mut message = RegisteredController::<[u32; 4]>::new();
        message.set_group(u4::new(0xA));
        message.set_channel(u4::new(0xB));
        message.set_bank(u7::new(0x7D));
        message.set_index(u7::new(0x64));
        message.set_controller_data(0x46845E00);

        assert_eq!(
            message,
            RegisteredController([0x4A2B_7D64, 0x46845E00, 0x0, 0x0]),
        );
    }

    #[test]
    pub fn bank() {
        assert_eq!(
            RegisteredController::try_from(&[0x4A2B_7D64, 0x46845E00][..])
                .unwrap()
                .bank(),
            u7::new(0x7D),
        );
    }

    #[test]
    pub fn index() {
        assert_eq!(
            RegisteredController::try_from(&[0x4A2B_7D64, 0x46845E00][..])
                .unwrap()
                .index(),
            u7::new(0x64),
        );
    }

    #[test]
    pub fn controller_data() {
        assert_eq!(
            RegisteredController::try_from(&[0x4A2B_7D64, 0x46845E00][..])
                .unwrap()
                .controller_data(),
            0x46845E00,
        );
    }

    #[test]
    pub fn data() {
        assert_eq!(
            RegisteredController::try_from(&[0x4A2B_7D64, 0x46845E00][..])
                .unwrap()
                .data(),
            &[0x4A2B_7D64, 0x46845E00],
        );
    }
}
