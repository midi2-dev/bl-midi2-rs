#[cfg(test)]
mod tests {
    use crate::ump_stream::DeviceIdentity;
    use crate::ux::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        let mut message = DeviceIdentity::<[u32; 4]>::new();
        message.set_device_manufacturer([u7::new(0x0F), u7::new(0x33), u7::new(0x28)]);
        message.set_device_family(u14::new(0xF4A));
        message.set_device_family_model_number(u14::new(0x3818));
        message.set_software_version([u7::new(0x43), u7::new(0x54), u7::new(0x32), u7::new(0x1)]);
        assert_eq!(
            message,
            DeviceIdentity([0xF002_0000, 0x000f_3328, 0x4A1E_1870, 0x4354_3201,]),
        );
    }

    #[test]
    fn device_manufacturer() {
        assert_eq!(
            DeviceIdentity::try_from(&[0xF002_0000, 0x000F_3328, 0x4A1E_1870, 0x4354_3201][..])
                .unwrap()
                .device_manufacturer(),
            [u7::new(0x0F), u7::new(0x33), u7::new(0x28)],
        );
    }

    #[test]
    fn device_family() {
        assert_eq!(
            DeviceIdentity::try_from(&[0xF002_0000, 0x000F_3328, 0x4A1E_1870, 0x4354_3201][..])
                .unwrap()
                .device_family(),
            u14::new(0xF4A),
        );
    }

    #[test]
    fn device_family_model_number() {
        assert_eq!(
            DeviceIdentity::try_from(&[0xF002_0000, 0x000F_3328, 0x4A1E_1870, 0x4354_3201][..])
                .unwrap()
                .device_family_model_number(),
            u14::new(0x3818),
        );
    }

    #[test]
    fn software_version() {
        assert_eq!(
            DeviceIdentity::try_from(&[0xF002_0000, 0x000F_3328, 0x4A1E_1870, 0x4354_3201][..])
                .unwrap()
                .software_version(),
            [u7::new(0x43), u7::new(0x54), u7::new(0x32), u7::new(0x1)],
        );
    }

    #[test]
    fn packets() {
        use crate::Packets;

        let message =
            DeviceIdentity::try_from(&[0xF002_0000, 0x000F_3328, 0x4A1E_1870, 0x4354_3201][..])
                .unwrap();
        let mut packets = message.packets();

        assert_eq!(
            &*packets.next().unwrap(),
            &[0xF002_0000, 0x000F_3328, 0x4A1E_1870, 0x4354_3201][..],
        );
        assert_eq!(packets.next(), None);
    }
}
