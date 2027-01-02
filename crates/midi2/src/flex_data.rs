#![doc = include_str!("flex_data/README.md")]

use crate::{
    buffer::{BufferMut, Ump},
    detail::{
        property::{Property, ReadProperty, WriteProperty},
        words::{Words, WordsMut},
        BitOps,
    },
};

mod generated;
mod packet;
mod text;

mod set_chord_name;
mod set_key_signature;
mod set_metronome;
mod set_tempo;
mod set_time_signature;
mod unknown_metadata_text;
pub use generated::{
    AccompanyingPerformerName, ArrangerName, ComposerName, CompositionName, CopyrightNotice,
    FlexData, LyricistName, Lyrics, LyricsLanguage, MidiClipName, PrimaryPerformerName,
    ProjectName, PublisherName, RecordingDate, RecordingLocation, Ruby, RubyLanguage, SetChordName,
    SetKeySignature, SetMetronome, SetTempo, SetTimeSignature, UnknownMetadataText,
    UnknownPerformanceText,
};
pub use generated::{
    BassSharpsFlats as SetChordNameBassSharpsFlats, ChordType,
    SharpsFlats as SetChordNameSharpsFlats, Tonic,
};
pub use packet::{Format, Packet};
pub use set_chord_name::Alteration;
pub use set_key_signature::SharpsFlats as SetKeySignatureSharpsFlats;
pub use text::TextBytesIterator;

pub(crate) const UMP_MESSAGE_TYPE: u8 = 0xD;
pub(crate) const COMPLETE_FORMAT: u8 = 0x0;
pub(crate) const START_FORMAT: u8 = 0x1;
pub(crate) const CONTINUE_FORMAT: u8 = 0x2;
pub(crate) const END_FORMAT: u8 = 0x3;

impl<B: Ump> FlexDataMessage<B> for FlexData<B> {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bank {
    SetupAndPerformance,
    MetadataText,
    PerformanceText,
}

pub trait FlexDataMessage<B: crate::buffer::Ump>: crate::Packets<Buffer = B> {
    fn bank(&self) -> Bank {
        use Bank::*;
        match (first_word(self) & 0x0000_FF00) >> 8 {
            0x0 => SetupAndPerformance,
            0x1 => MetadataText,
            0x2 => PerformanceText,
            _ => panic!(),
        }
    }
    fn status(&self) -> u8 {
        first_word(self).octet(3)
    }
}

/// The first word of a message.
fn first_word<M: crate::Packets + ?Sized>(message: &M) -> u32 {
    message
        .packets()
        .next()
        .expect("A message has at least one packet")[0]
}

struct StatusProperty<const STATUS: u8>;

impl<const STATUS: u8, B: Ump> Property<B> for StatusProperty<STATUS> {
    type Type = ();
}

impl<'a, const STATUS: u8, B: Ump> ReadProperty<'a, B> for StatusProperty<STATUS> {
    fn read(_buffer: &'a B) -> Self::Type {}
    fn validate(buffer: &B) -> Result<(), crate::error::InvalidData> {
        if Words::new(buffer)
            .packets(4)
            .all(|packet| packet[0].octet(3) == STATUS)
        {
            Ok(())
        } else {
            Err(crate::error::InvalidData("Incorrect message status"))
        }
    }
}

impl<const STATUS: u8, B: Ump + BufferMut> WriteProperty<B> for StatusProperty<STATUS> {
    fn write(buffer: &mut B, _v: Self::Type) {
        WordsMut::new(buffer).get_mut(0).set_octet(3, STATUS);
    }
    fn validate(_v: &Self::Type) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {}
}

struct BankProperty<const BANK: u8>;

impl<const BANK: u8, B: Ump> Property<B> for BankProperty<BANK> {
    type Type = ();
}

impl<'a, const BANK: u8, B: Ump> ReadProperty<'a, B> for BankProperty<BANK> {
    fn read(_buffer: &'a B) -> Self::Type {}
    fn validate(buffer: &B) -> Result<(), crate::error::InvalidData> {
        if Words::new(buffer)
            .packets(4)
            .all(|packet| packet[0].octet(2) == BANK)
        {
            Ok(())
        } else {
            Err(crate::error::InvalidData("Incorrect message bank"))
        }
    }
}

impl<const BANK: u8, B: Ump + BufferMut> WriteProperty<B> for BankProperty<BANK> {
    fn write(buffer: &mut B, _v: Self::Type) {
        WordsMut::new(buffer).get_mut(0).set_octet(2, BANK);
    }
    fn validate(_v: &Self::Type) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {}
}

struct OptionalChannelProperty;

impl<B: Ump> Property<B> for OptionalChannelProperty {
    type Type = Option<crate::ux::u4>;
}

impl<'a, B: Ump> ReadProperty<'a, B> for OptionalChannelProperty {
    fn read(buffer: &'a B) -> Self::Type {
        optional_channel_from_slice(Words::new(buffer).packet(0, 4))
    }
    fn validate(_buffer: &B) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
}

impl<B: Ump + BufferMut> WriteProperty<B> for OptionalChannelProperty {
    fn write(buffer: &mut B, v: Self::Type) {
        optional_channel_to_slice(WordsMut::new(buffer).packet_mut(0, 4), v);
    }
    fn validate(_v: &Self::Type) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {
        Default::default()
    }
}

fn optional_channel_to_slice(data: &mut [u32], channel: Option<crate::ux::u4>) {
    use crate::ux::{u2, u4};
    match channel {
        Some(channel) => {
            data[0].set_crumb(5, u2::new(0x0));
            data[0].set_nibble(3, channel);
        }
        None => {
            data[0].set_crumb(5, u2::new(0x1));
            data[0].set_nibble(3, u4::new(0x0));
        }
    }
}

fn optional_channel_from_slice(data: &[u32]) -> Option<ux::u4> {
    if data[0].crumb(5) == ux::u2::new(0x0) {
        Some(data[0].nibble(3))
    } else {
        None
    }
}

struct ConsistentFormatsProperty;

impl<B: Ump> Property<B> for ConsistentFormatsProperty {
    type Type = ();
}

impl<'a, B: Ump> ReadProperty<'a, B> for ConsistentFormatsProperty {
    fn read(_buffer: &'a B) -> Self::Type {}

    fn validate(buffer: &B) -> Result<(), crate::error::InvalidData> {
        use crate::detail::helpers::validate_sysex_group_statuses;

        validate_sysex_group_statuses(
            Words::new(buffer),
            |p| u8::from(p[0].crumb(4)) == COMPLETE_FORMAT,
            |p| u8::from(p[0].crumb(4)) == START_FORMAT,
            |p| u8::from(p[0].crumb(4)) == CONTINUE_FORMAT,
            |p| u8::from(p[0].crumb(4)) == END_FORMAT,
            4,
            crate::ux::u4::new(UMP_MESSAGE_TYPE),
        )
    }
}

struct GroupProperty;

impl<B: Ump> Property<B> for GroupProperty {
    type Type = crate::ux::u4;
}

impl<'a, B: Ump> ReadProperty<'a, B> for GroupProperty {
    fn read(buffer: &'a B) -> Self::Type {
        Words::new(buffer).get(0).nibble(1)
    }
    fn validate(buffer: &B) -> Result<(), crate::error::InvalidData> {
        use crate::detail::helpers::sysex_group_consistent_groups;
        sysex_group_consistent_groups(Words::new(buffer), 4, crate::ux::u4::new(UMP_MESSAGE_TYPE))
    }
}

impl<B: Ump + BufferMut> WriteProperty<B> for GroupProperty {
    fn write(buffer: &mut B, group: Self::Type) {
        crate::detail::helpers::set_packet_groups(
            WordsMut::new(buffer),
            4,
            crate::ux::u4::new(UMP_MESSAGE_TYPE),
            group,
        );
    }
    fn validate(_v: &Self::Type) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {
        Default::default()
    }
}

fn flex_data_dyn_size<B: crate::buffer::Ump>(buffer: &B) -> usize {
    Words::new(buffer)
        .packets(4)
        .position(|p| {
            let status: u8 = p[0].crumb(4).into();
            status == COMPLETE_FORMAT || status == END_FORMAT
        })
        .expect("Message is in an invalid state. Couldn't find end packet.")
        * 4
        + 4
}

fn bank_from_buffer(buffer: &[u32]) -> u8 {
    buffer[0].octet(2)
}

fn status_from_buffer(buffer: &[u32]) -> u8 {
    buffer[0].octet(3)
}

fn bank_to_buffer(buffer: &mut [u32], bank: u8) {
    buffer[0].set_octet(2, bank);
}

fn status_to_buffer(buffer: &mut [u32], status: u8) {
    buffer[0].set_octet(3, status);
}

/// Zero the payload words of every packet in `words`.
fn clear_payload<B: BufferMut>(mut words: WordsMut<'_, B>) {
    for index in 0..words.packet_count(4) {
        words.packet_mut(index, 4)[1..].fill(0x0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn try_from_empty() {
        let buffer: [u32; 0] = [];
        assert_eq!(
            FlexData::try_from(&buffer[..]),
            Err(crate::error::InvalidData("Slice is too short")),
        );
    }

    #[test]
    fn try_from_text() {
        let buffer = [
            0xD050_0106,
            0x4769_6D6D,
            0x6520_736F,
            0x6D65_2073,
            0xD0D0_0106,
            0x6967_6E61,
            0x6C21_0000,
            0x0000_0000,
        ];
        assert_eq!(
            FlexData::try_from(&buffer[..]),
            Ok(FlexData::LyricistName(
                LyricistName::try_from(&buffer[..]).unwrap()
            ))
        );
    }

    #[test]
    fn try_from_accompanying_performer_name() {
        let buffer = [0xD010_010A, 0x4142_4344, 0x0, 0x0];
        assert_eq!(
            FlexData::try_from(&buffer[..]),
            Ok(FlexData::AccompanyingPerformerName(
                AccompanyingPerformerName::try_from(&buffer[..]).unwrap()
            ))
        );
    }

    #[test]
    fn try_from_recording_date() {
        let buffer = [0xD010_010B, 0x4142_4344, 0x0, 0x0];
        assert_eq!(
            FlexData::try_from(&buffer[..]),
            Ok(FlexData::RecordingDate(
                RecordingDate::try_from(&buffer[..]).unwrap()
            ))
        );
    }

    #[test]
    fn try_from_recording_location() {
        let buffer = [0xD010_010C, 0x4142_4344, 0x0, 0x0];
        assert_eq!(
            FlexData::try_from(&buffer[..]),
            Ok(FlexData::RecordingLocation(
                RecordingLocation::try_from(&buffer[..]).unwrap()
            ))
        );
    }

    #[test]
    fn try_from_set_tempo() {
        let buffer = [0xD710_0000_u32, 0xF751_FE05, 0x0, 0x0];
        assert_eq!(
            FlexData::try_from(&buffer[..]),
            Ok(FlexData::SetTempo(SetTempo::try_from(&buffer[..]).unwrap()))
        );
    }

    #[test]
    fn read_bank() {
        // Set Tempo
        assert_eq!(
            FlexData::try_from(&[0xD710_0000_u32, 0xF751_FE05, 0x0, 0x0][..])
                .unwrap()
                .bank(),
            Bank::SetupAndPerformance,
        );
    }

    #[test]
    fn packets() {
        use crate::Packets;

        let message = FlexData::try_from(
            &[
                0xD050_0106,
                0x4769_6D6D,
                0x6520_736F,
                0x6D65_2073,
                0xD0D0_0106,
                0x6967_6E61,
                0x6C21_0000,
                0x0000_0000,
            ][..],
        )
        .unwrap();
        let mut packets = message.packets();

        assert_eq!(
            &*packets.next().unwrap(),
            &[0xD050_0106, 0x4769_6D6D, 0x6520_736F, 0x6D65_2073,][..],
        );
        assert_eq!(
            &*packets.next().unwrap(),
            &[0xD0D0_0106, 0x6967_6E61, 0x6C21_0000, 0x0000_0000,][..],
        );
        assert_eq!(packets.next(), None);
    }

    #[test]
    fn try_from_set_chord_name_data() {
        let message = FlexData::try_from(&[0xD70B_0006, 0xF703_3519, 0x4B00_0000, 0x110A_0020][..]);
        message.expect("Valid data");
    }
}
