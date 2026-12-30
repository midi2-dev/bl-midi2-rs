#[cfg(test)]
mod tests {
    use crate::ump_stream::StreamConfigurationRequest;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        let mut message = StreamConfigurationRequest::<[u32; 4]>::new();
        message.set_protocol(0x2);
        message.set_receive_jr_timestamps(true);
        message.set_send_jr_timestamps(true);
        assert_eq!(
            message,
            StreamConfigurationRequest([0xF005_0203, 0x0, 0x0, 0x0,]),
        );
    }

    #[test]
    fn protocol() {
        assert_eq!(
            StreamConfigurationRequest::try_from(&[0xF005_0203, 0x0, 0x0, 0x0][..])
                .unwrap()
                .protocol(),
            0x2
        );
    }

    #[test]
    fn receive_jr_timestamps() {
        assert_eq!(
            StreamConfigurationRequest::try_from(&[0xF005_0203, 0x0, 0x0, 0x0][..])
                .unwrap()
                .receive_jr_timestamps(),
            true
        );
    }

    #[test]
    fn send_jr_timestamps() {
        assert_eq!(
            StreamConfigurationRequest::try_from(&[0xF005_0203, 0x0, 0x0, 0x0][..])
                .unwrap()
                .send_jr_timestamps(),
            true
        );
    }
}
