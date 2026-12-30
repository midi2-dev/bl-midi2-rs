#[cfg(test)]
mod tests {
    use crate::system_common::SongSelect;
    use crate::{traits::Grouped, ux::*};
    use pretty_assertions::assert_eq;

    #[test]
    fn setter() {
        let mut message = SongSelect::<[u32; 4]>::new();
        message.set_group(u4::new(0xA));
        message.set_song(u7::new(0x4F));
        assert_eq!(message, SongSelect([0x1AF3_4F00, 0x0, 0x0, 0x0]),);
    }

    #[test]
    fn setters_bytes() {
        let mut message = SongSelect::<[u8; 3]>::new();
        message.set_song(u7::new(0x4F));
        assert_eq!(message, SongSelect([0xF3, 0x4F, 0x0]),);
    }

    #[test]
    fn group() {
        assert_eq!(
            SongSelect::try_from(&[0x1AF3_4F00_u32][..])
                .unwrap()
                .group(),
            u4::new(0xA),
        );
    }

    #[test]
    fn song() {
        assert_eq!(
            SongSelect::try_from(&[0x1AF3_4F00_u32][..]).unwrap().song(),
            u7::new(0x4F),
        );
    }

    #[test]
    fn song_bytes() {
        assert_eq!(
            SongSelect::try_from(&[0xF3_u8, 0x4F][..]).unwrap().song(),
            u7::new(0x4F),
        )
    }
}
