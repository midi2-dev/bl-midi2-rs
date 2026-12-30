#[cfg(test)]
mod tests {
    use crate::ump_stream::EndpointDiscovery;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        let mut message = EndpointDiscovery::<[u32; 4]>::new();
        message.set_ump_version_major(0x1);
        message.set_ump_version_minor(0x1);
        message.set_request_endpoint_info(true);
        message.set_request_device_identity(true);
        message.set_request_endpoint_name(true);
        message.set_request_product_instance_id(true);
        message.set_request_stream_configuration(true);
        assert_eq!(
            message,
            EndpointDiscovery([0xF000_0101, 0x0000_001F, 0x0, 0x0]),
        );
    }

    #[test]
    fn ump_version_major() {
        assert_eq!(
            EndpointDiscovery::try_from(&[0xF000_0101, 0x0000_001F, 0x0, 0x0][..])
                .unwrap()
                .ump_version_major(),
            0x1,
        );
    }

    #[test]
    fn ump_version_minor() {
        assert_eq!(
            EndpointDiscovery::try_from(&[0xF000_0101, 0x0000_001F, 0x0, 0x0][..])
                .unwrap()
                .ump_version_minor(),
            0x1,
        );
    }

    #[test]
    fn request_endpoint_info() {
        assert_eq!(
            EndpointDiscovery::try_from(&[0xF000_0101, 0x0000_001F, 0x0, 0x0][..])
                .unwrap()
                .request_endpoint_info(),
            true,
        );
    }

    #[test]
    fn request_device_identity() {
        assert_eq!(
            EndpointDiscovery::try_from(&[0xF000_0101, 0x0000_001F, 0x0, 0x0][..])
                .unwrap()
                .request_device_identity(),
            true,
        );
    }

    #[test]
    fn request_endpoint_name() {
        assert_eq!(
            EndpointDiscovery::try_from(&[0xF000_0101, 0x0000_001F, 0x0, 0x0][..])
                .unwrap()
                .request_endpoint_name(),
            true,
        );
    }

    #[test]
    fn request_product_instance_id() {
        assert_eq!(
            EndpointDiscovery::try_from(&[0xF000_0101, 0x0000_001F, 0x0, 0x0][..])
                .unwrap()
                .request_product_instance_id(),
            true,
        );
    }

    #[test]
    fn request_stream_configuration() {
        assert_eq!(
            EndpointDiscovery::try_from(&[0xF000_0101, 0x0000_001F, 0x0, 0x0][..])
                .unwrap()
                .request_stream_configuration(),
            true,
        );
    }
}
