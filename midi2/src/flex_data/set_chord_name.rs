use crate::{
    flex_data::generated::{BassSharpsFlats, SharpsFlats},
    ux::u4,
};

/// An alteration of a chord or its bass note: a degree added, subtracted,
/// raised or lowered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alteration {
    Add(u4),
    Subtract(u4),
    Raise(u4),
    Lower(u4),
}

impl crate::detail::fields::FieldUnion for Option<Alteration> {
    fn from_parts(tag: u32, degree: u32) -> Result<Self, crate::error::InvalidData> {
        use Alteration::*;
        let degree = u4::new((degree & 0xF) as u8);
        match tag {
            0x0 => Ok(None),
            0x1 => Ok(Some(Add(degree))),
            0x2 => Ok(Some(Subtract(degree))),
            0x3 => Ok(Some(Raise(degree))),
            0x4 => Ok(Some(Lower(degree))),
            _ => Err(crate::error::InvalidData(
                "Couldn't interpret alteration field",
            )),
        }
    }

    fn to_parts(self) -> (u32, u32) {
        use Alteration::*;
        match self {
            None => (0x0, 0x0),
            Some(Add(degree)) => (0x1, degree.into()),
            Some(Subtract(degree)) => (0x2, degree.into()),
            Some(Raise(degree)) => (0x3, degree.into()),
            Some(Lower(degree)) => (0x4, degree.into()),
        }
    }
}

impl From<SharpsFlats> for BassSharpsFlats {
    fn from(value: SharpsFlats) -> Self {
        match value {
            SharpsFlats::DoubleSharp => BassSharpsFlats::DoubleSharp,
            SharpsFlats::Sharp => BassSharpsFlats::Sharp,
            SharpsFlats::Natural => BassSharpsFlats::Natural,
            SharpsFlats::Flat => BassSharpsFlats::Flat,
            SharpsFlats::DoubleFlat => BassSharpsFlats::DoubleFlat,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flex_data::{
        generated::{ChordType, Tonic},
        SetChordName,
    };
    use crate::traits::Data;
    use crate::traits::Grouped;
    use pretty_assertions::assert_eq;

    #[test]
    fn bass_same_as_chord_tonic() {
        // NOTE: "B flat minor" from M2-104-UM Figure 76.
        let message =
            SetChordName::try_from(&[0xD010_0006, 0xF207_0000, 0x0000_0000, 0x8000_0000][..])
                .unwrap();
        assert_eq!(
            message.bass_sharps_flats(),
            BassSharpsFlats::SameAsChordTonic
        );
        assert_eq!(message.bass_note(), Tonic::NonStandard);
    }

    #[test]
    fn set_bass_same_as_chord_tonic() {
        let mut message = SetChordName::<[u32; 4]>::new();
        message.set_bass_sharps_flats(BassSharpsFlats::SameAsChordTonic);
        assert_eq!(message.data()[3] & 0xF000_0000, 0x8000_0000);
    }

    #[test]
    fn same_as_chord_tonic_is_invalid_for_the_tonic() {
        assert!(SetChordName::try_from(&[0xD010_0006, 0x8300_0000, 0x0, 0x0][..]).is_err());
    }

    #[test]
    fn seventh_suspended_4th_chord_type() {
        let message = SetChordName::try_from(&[0xD010_0006, 0x031B_0000, 0x0, 0x0][..]).unwrap();
        assert_eq!(message.chord_type(), ChordType::SeventhSuspended4th);
    }

    #[test]
    fn set_seventh_suspended_4th_chord_type() {
        let mut message = SetChordName::<[u32; 4]>::new();
        message.set_chord_type(ChordType::SeventhSuspended4th);
        assert_eq!(message.data()[1] & 0x00FF_0000, 0x001B_0000);
    }

    #[test]
    fn setters() {
        let mut message = SetChordName::<[u32; 4]>::new();
        message.set_group(u4::new(0x7));
        message.set_optional_channel(Some(u4::new(0xB)));
        message.set_tonic_sharps_flats(SharpsFlats::Flat);
        message.set_tonic(Tonic::G);
        message.set_chord_type(ChordType::Major7th);
        message.set_chord_alteration1(Some(Alteration::Raise(u4::new(0x5))));
        message.set_chord_alteration2(Some(Alteration::Add(u4::new(0x9))));
        message.set_chord_alteration3(Some(Alteration::Lower(u4::new(0xB))));
        message.set_chord_alteration4(None);
        message.set_bass_sharps_flats(BassSharpsFlats::Sharp);
        message.set_bass_note(Tonic::A);
        message.set_bass_chord_type(ChordType::Minor9th);
        message.set_bass_alteration1(None);
        message.set_bass_alteration2(Some(Alteration::Subtract(u4::new(0x0))));
        assert_eq!(
            message,
            SetChordName([0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,]),
        );
    }

    #[test]
    fn channel() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .optional_channel(),
            Some(u4::new(0xB))
        );
    }

    #[test]
    fn tonic_sharps_flats() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .tonic_sharps_flats(),
            SharpsFlats::Flat,
        );
    }

    #[test]
    fn tonic() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .tonic(),
            Tonic::G,
        );
    }

    #[test]
    fn chord_type() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .chord_type(),
            ChordType::Major7th,
        );
    }

    #[test]
    fn chord_alteration1() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .chord_alteration1(),
            Some(Alteration::Raise(u4::new(0x5))),
        );
    }

    #[test]
    fn chord_alteration2() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .chord_alteration2(),
            Some(Alteration::Add(u4::new(0x9))),
        );
    }

    #[test]
    fn chord_alteration3() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .chord_alteration3(),
            Some(Alteration::Lower(u4::new(0xB))),
        );
    }

    #[test]
    fn chord_alteration4() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .chord_alteration4(),
            None,
        );
    }

    #[test]
    fn bass_sharps_flats() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .bass_sharps_flats(),
            BassSharpsFlats::Sharp,
        );
    }

    #[test]
    fn bass_note() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .bass_note(),
            Tonic::A,
        );
    }

    #[test]
    fn bass_chord_type() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .bass_chord_type(),
            ChordType::Minor9th,
        );
    }

    #[test]
    fn bass_alteration1() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .bass_alteration1(),
            None,
        );
    }

    #[test]
    fn bass_alteration2() {
        assert_eq!(
            SetChordName::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020,][..])
                .unwrap()
                .bass_alteration2(),
            Some(Alteration::Subtract(u4::new(0x0))),
        );
    }
}
