#[cfg(test)]
mod tests {
    use crate::channel_voice1::NoteOn;
    use crate::{
        traits::{Channeled, Grouped},
        ux::*,
    };
    use pretty_assertions::assert_eq;

    static_assertions::assert_impl_all!(NoteOn<&[u32]>: Clone);
    static_assertions::assert_impl_all!(NoteOn<&[u32]>: Copy);

    #[test]
    fn setters() {
        let mut message = NoteOn::<[u32; 4]>::new();
        message.set_group(u4::new(0xD));
        message.set_channel(u4::new(0xE));
        message.set_note_number(u7::new(0x75));
        message.set_velocity(u7::new(0x3D));
        assert_eq!(message, NoteOn([0x2D9E_753D, 0x0, 0x0, 0x0]));
    }

    #[test]
    fn setters_bytes() {
        let mut message = NoteOn::<[u8; 3]>::new();

        message.set_channel(u4::new(0xE));
        message.set_note_number(u7::new(0x75));
        message.set_velocity(u7::new(0x3D));

        assert_eq!(message, NoteOn([0x9E, 0x75, 0x3D]));
    }

    #[test]
    fn group() {
        assert_eq!(
            NoteOn::try_from(&[0x2D9E_753D_u32][..]).unwrap().group(),
            u4::new(0xD),
        );
    }

    #[test]
    fn channel() {
        assert_eq!(
            NoteOn::try_from(&[0x2D9E_753D_u32][..]).unwrap().channel(),
            u4::new(0xE),
        );
    }

    #[test]
    fn note() {
        assert_eq!(
            NoteOn::try_from(&[0x2D9E_753D_u32][..])
                .unwrap()
                .note_number(),
            u7::new(0x75),
        );
    }

    #[test]
    fn velocity() {
        assert_eq!(
            NoteOn::try_from(&[0x2D9E_753D_u32][..]).unwrap().velocity(),
            u7::new(0x3D),
        );
    }
}
