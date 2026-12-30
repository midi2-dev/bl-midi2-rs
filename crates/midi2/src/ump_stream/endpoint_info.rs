#[cfg(test)]
mod tests {
    use crate::ump_stream::EndpointInfo;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        let mut message = EndpointInfo::<[u32; 4]>::new();
        message.set_ump_version_major(0x1);
        message.set_ump_version_minor(0x1);
        message.set_static_function_blocks(true);
        message.set_number_of_function_blocks(u7::new(0x20));
        message.set_supports_midi2_protocol(true);
        message.set_supports_midi1_protocol(true);
        message.set_supports_sending_jr_timestamps(true);
        message.set_supports_receiving_jr_timestamps(true);

        assert_eq!(
            message,
            EndpointInfo([
                0xF001_0101,
                0b1010_0000_0000_0000_0000_0011_0000_0011,
                0x0,
                0x0
            ])
        );
    }

    #[test]
    fn ump_version_major() {
        assert_eq!(
            EndpointInfo::try_from(
                &[
                    0xF001_0101,
                    0b1010_0000_0000_0000_0000_0011_0000_0011,
                    0x0,
                    0x0
                ][..]
            )
            .unwrap()
            .ump_version_major(),
            0x1,
        );
    }

    #[test]
    fn ump_version_minor() {
        assert_eq!(
            EndpointInfo::try_from(
                &[
                    0xF001_0101,
                    0b1010_0000_0000_0000_0000_0011_0000_0011,
                    0x0,
                    0x0
                ][..]
            )
            .unwrap()
            .ump_version_minor(),
            0x1,
        );
    }

    #[test]
    fn static_function_blocks() {
        assert_eq!(
            EndpointInfo::try_from(
                &[
                    0xF001_0101,
                    0b1010_0000_0000_0000_0000_0011_0000_0011,
                    0x0,
                    0x0
                ][..]
            )
            .unwrap()
            .static_function_blocks(),
            true,
        );
    }

    #[test]
    fn number_of_function_blocks() {
        assert_eq!(
            EndpointInfo::try_from(
                &[
                    0xF001_0101,
                    0b1010_0000_0000_0000_0000_0011_0000_0011,
                    0x0,
                    0x0
                ][..]
            )
            .unwrap()
            .number_of_function_blocks(),
            u7::new(0x20),
        );
    }

    #[test]
    fn supports_midi2_protocol() {
        assert_eq!(
            EndpointInfo::try_from(
                &[
                    0xF001_0101,
                    0b1010_0000_0000_0000_0000_0011_0000_0011,
                    0x0,
                    0x0
                ][..]
            )
            .unwrap()
            .supports_midi2_protocol(),
            true,
        );
    }

    #[test]
    fn supports_midi1_protocol() {
        assert_eq!(
            EndpointInfo::try_from(
                &[
                    0xF001_0101,
                    0b1010_0000_0000_0000_0000_0011_0000_0011,
                    0x0,
                    0x0
                ][..]
            )
            .unwrap()
            .supports_midi1_protocol(),
            true,
        );
    }

    #[test]
    fn supports_sending_jr_timestamps() {
        assert_eq!(
            EndpointInfo::try_from(
                &[
                    0xF001_0101,
                    0b1010_0000_0000_0000_0000_0011_0000_0011,
                    0x0,
                    0x0
                ][..]
            )
            .unwrap()
            .supports_sending_jr_timestamps(),
            true,
        );
    }

    #[test]
    fn supports_receiving_jr_timestamps() {
        assert_eq!(
            EndpointInfo::try_from(
                &[
                    0xF001_0101,
                    0b1010_0000_0000_0000_0000_0011_0000_0011,
                    0x0,
                    0x0
                ][..]
            )
            .unwrap()
            .supports_receiving_jr_timestamps(),
            true,
        );
    }
}
