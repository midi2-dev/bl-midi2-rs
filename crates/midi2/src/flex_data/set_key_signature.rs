use crate::{
    detail::BitOps,
    ux::{u3, u4},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharpsFlats {
    Flats(u3),
    Sharps(u3),
    NonStandard,
}

impl core::default::Default for SharpsFlats {
    /// Default is SharpsFlats::Sharps(0)
    fn default() -> Self {
        SharpsFlats::Sharps(ux::u3::default())
    }
}

pub struct SharpsFlatsProperty;

impl<B: crate::buffer::Ump> crate::detail::property::Property<B> for SharpsFlatsProperty {
    type Type = SharpsFlats;
}

impl<'a, B: crate::buffer::Ump> crate::detail::property::ReadProperty<'a, B>
    for SharpsFlatsProperty
{
    fn read(buffer: &'a B) -> Self::Type {
        use SharpsFlats::*;
        match u8::from(crate::detail::words::Words::new(buffer).get(1).nibble(0)) {
            v @ 0x0..=0x7 => Sharps(u3::new(v)),
            v @ 0x9..=0xF => Flats(u3::new(!(v - 1) & 0b0111)),
            0x8 => NonStandard,
            _ => unreachable!(),
        }
    }
    fn validate(_buffer: &B) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
}

impl<B: crate::buffer::Ump + crate::buffer::BufferMut> crate::detail::property::WriteProperty<B>
    for SharpsFlatsProperty
{
    fn write(buffer: &mut B, v: Self::Type) {
        crate::detail::words::WordsMut::new(buffer)
            .get_mut(1)
            .set_nibble(
                0,
                match v {
                    SharpsFlats::Sharps(v) => u4::from(v),
                    // NOTE: a 4-bit two's complement negation, so `Flats(0)` encodes as 0.
                    SharpsFlats::Flats(v) => u4::new(16_u8.wrapping_sub(u8::from(v)) & 0b0000_1111),
                    SharpsFlats::NonStandard => u4::new(0x8),
                },
            );
    }
    fn validate(_: &Self::Type) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {
        Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flex_data::SetKeySignature;
    use crate::traits::Data;
    use crate::traits::Grouped;
    use pretty_assertions::assert_eq;

    #[test]
    fn setters() {
        let mut message = SetKeySignature::<[u32; 4]>::new();
        message.set_group(u4::new(0x4));
        message.set_tonic(crate::flex_data::Tonic::D);
        message.set_sharps_flats(SharpsFlats::Sharps(u3::new(5)));
        assert_eq!(
            message,
            SetKeySignature([0xD410_0005, 0x5400_0000, 0x0, 0x0,]),
        );
    }

    #[test]
    fn set_flats() {
        let mut message = SetKeySignature::<[u32; 4]>::new();
        message.set_group(u4::new(0x4));
        message.set_tonic(crate::flex_data::Tonic::D);
        message.set_sharps_flats(SharpsFlats::Flats(u3::new(5)));
        assert_eq!(
            message,
            SetKeySignature([0xD410_0005, 0xB400_0000, 0x0, 0x0,]),
        );
    }

    #[test]
    fn set_zero_flats() {
        let mut message = SetKeySignature::<[u32; 4]>::new();
        message.set_sharps_flats(SharpsFlats::Flats(u3::new(0)));
        assert_eq!(message.data()[1], 0x0300_0000);
    }

    #[test]
    fn set_seven_flats() {
        let mut message = SetKeySignature::<[u32; 4]>::new();
        message.set_sharps_flats(SharpsFlats::Flats(u3::new(7)));
        assert_eq!(message.data()[1], 0x9300_0000);
    }

    #[test]
    fn builder_non_standard() {
        let mut message = SetKeySignature::<[u32; 4]>::new();
        message.set_group(u4::new(0x4));
        message.set_tonic(crate::flex_data::Tonic::NonStandard);
        message.set_sharps_flats(SharpsFlats::NonStandard);
        assert_eq!(
            message,
            SetKeySignature([0xD410_0005, 0x8000_0000, 0x0, 0x0,]),
        );
    }

    #[test]
    fn builder_channel() {
        let mut message = SetKeySignature::<[u32; 4]>::new();
        message.set_group(u4::new(0x4));
        message.set_tonic(crate::flex_data::Tonic::NonStandard);
        message.set_sharps_flats(SharpsFlats::NonStandard);
        message.set_optional_channel(Some(u4::new(0xD)));
        assert_eq!(
            message,
            SetKeySignature([0xD40D_0005, 0x8000_0000, 0x0, 0x0,]),
        );
    }

    #[test]
    fn tonic() {
        assert_eq!(
            SetKeySignature::try_from(&[0xD410_0005, 0x5400_0000, 0x0, 0x0][..])
                .unwrap()
                .tonic(),
            crate::flex_data::Tonic::D,
        );
    }

    #[test]
    fn sharps_flats() {
        assert_eq!(
            SetKeySignature::try_from(&[0xD410_0005, 0x5400_0000, 0x0, 0x0][..])
                .unwrap()
                .sharps_flats(),
            SharpsFlats::Sharps(u3::new(5)),
        );
    }

    #[test]
    fn sharps_flats_with_flats() {
        assert_eq!(
            SetKeySignature::try_from(&[0xD410_0005, 0xB400_0000, 0x0, 0x0][..])
                .unwrap()
                .sharps_flats(),
            SharpsFlats::Flats(u3::new(5)),
        );
    }

    #[test]
    fn sharps_flats_non_standard() {
        assert_eq!(
            SetKeySignature::try_from(&[0xD410_0005, 0x8000_0000, 0x0, 0x0][..])
                .unwrap()
                .sharps_flats(),
            SharpsFlats::NonStandard,
        );
    }

    #[test]
    fn channel() {
        assert_eq!(
            SetKeySignature::try_from(&[0xD40D_0005, 0x8000_0000, 0x0, 0x0][..])
                .unwrap()
                .optional_channel(),
            Some(u4::new(0xD)),
        );
    }

    #[test]
    fn no_channel() {
        assert_eq!(
            SetKeySignature::try_from(&[0xD410_0005, 0x8000_0000, 0x0, 0x0][..])
                .unwrap()
                .optional_channel(),
            None,
        );
    }
}
