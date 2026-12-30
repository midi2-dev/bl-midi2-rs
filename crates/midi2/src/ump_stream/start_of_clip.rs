#[cfg(test)]
mod tests {
    use crate::ump_stream::StartOfClip;
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        assert_eq!(
            StartOfClip::<[u32; 4]>::new(),
            StartOfClip([0xF020_0000, 0x0, 0x0, 0x0]),
        );
    }

    #[test]
    fn from_data() {
        assert_eq!(
            StartOfClip::try_from(&[0xF020_0000, 0x0, 0x0, 0x0][..]),
            Ok(StartOfClip(&[0xF020_0000, 0x0, 0x0, 0x0][..])),
        );
    }
}
