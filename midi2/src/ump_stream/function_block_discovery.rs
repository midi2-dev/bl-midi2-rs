#[cfg(test)]
mod tests {
    use crate::traits::Data;
    use crate::ump_stream::FunctionBlockDiscovery;
    use pretty_assertions::assert_eq;

    #[test]
    fn setters() {
        let mut message = FunctionBlockDiscovery::<[u32; 4]>::new();
        message.set_function_block_number(0x09);
        message.set_requesting_function_block_info(true);
        message.set_requesting_function_block_name(true);
        assert_eq!(
            message,
            FunctionBlockDiscovery([0xF010_0903, 0x0, 0x0, 0x0])
        );
    }

    #[test]
    fn function_block_number() {
        assert_eq!(
            FunctionBlockDiscovery::try_from(&[0xF010_0903, 0x0, 0x0, 0x0][..])
                .unwrap()
                .function_block_number(),
            0x09,
        );
    }

    #[test]
    fn requesting_function_block_info() {
        assert_eq!(
            FunctionBlockDiscovery::try_from(&[0xF010_0903, 0x0, 0x0, 0x0][..])
                .unwrap()
                .requesting_function_block_info(),
            true
        );
    }

    #[test]
    fn info_filter_is_bit_0() {
        let mut message = FunctionBlockDiscovery::<[u32; 4]>::new();
        message.set_requesting_function_block_info(true);
        assert_eq!(message.data()[0] & 0xFF, 0b01);
    }

    #[test]
    fn name_filter_is_bit_1() {
        let mut message = FunctionBlockDiscovery::<[u32; 4]>::new();
        message.set_requesting_function_block_name(true);
        assert_eq!(message.data()[0] & 0xFF, 0b10);
    }

    #[test]
    fn new_is_four_words() {
        use crate::traits::Data;
        let message = FunctionBlockDiscovery::<std::vec::Vec<u32>>::new();
        assert_eq!(message.data(), &[0xF010_0000, 0x0, 0x0, 0x0]);
    }

    #[test]
    fn one_word_slice_is_too_short() {
        assert!(FunctionBlockDiscovery::try_from(&[0xF010_0903][..]).is_err());
    }

    #[test]
    fn requesting_function_block_name() {
        assert_eq!(
            FunctionBlockDiscovery::try_from(&[0xF010_0903, 0x0, 0x0, 0x0][..])
                .unwrap()
                .requesting_function_block_name(),
            true
        );
    }
}
