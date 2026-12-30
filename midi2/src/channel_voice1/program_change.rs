#[cfg(test)]
mod tests {
    use crate::channel_voice1::ProgramChange;
    use crate::{
        traits::{Channeled, Grouped},
        ux::*,
    };
    use pretty_assertions::assert_eq;

    #[test]
    fn builder() {
        let mut message = ProgramChange::<[u32; 4]>::new();
        message.set_group(u4::new(0x4));
        message.set_channel(u4::new(0x7));
        message.set_program(u7::new(0x63));
        assert_eq!(message, ProgramChange([0x24C7_6300, 0x0, 0x0, 0x0]));
    }
}
