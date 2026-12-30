#[cfg(test)]
mod tests {
    use crate::ump_stream::ProductInstanceId;
    use pretty_assertions::assert_eq;

    #[test]
    fn set_id() {
        let mut message = ProductInstanceId::<std::vec::Vec<u32>>::new();
        message.set_id("PianoPulse");
        assert_eq!(
            message,
            ProductInstanceId(std::vec![
                0xF004_5069,
                0x616E_6F50,
                0x756C_7365,
                0x0000_0000
            ]),
        )
    }

    #[test]
    #[cfg(feature = "std")]
    fn id() {
        assert_eq!(
            ProductInstanceId::try_from(&[0xF004_5069, 0x616E_6F50, 0x756C_7365, 0x0000_0000,][..])
                .unwrap()
                .id(),
            "PianoPulse",
        )
    }
}
