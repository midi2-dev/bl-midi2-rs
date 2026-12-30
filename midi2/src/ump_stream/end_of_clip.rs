#[cfg(test)]
mod tests {
    use crate::ump_stream::EndOfClip;
    use pretty_assertions::assert_eq;

    #[test]
    fn setters() {
        assert_eq!(
            EndOfClip::<[u32; 4]>::new(),
            EndOfClip([0xF021_0000, 0x0, 0x0, 0x0])
        );
    }

    #[test]
    fn from_data() {
        assert_eq!(
            EndOfClip::try_from(&[0xF021_0000, 0x0, 0x0, 0x0][..]),
            Ok(EndOfClip(&[0xF021_0000, 0x0, 0x0, 0x0][..]))
        );
    }
}
