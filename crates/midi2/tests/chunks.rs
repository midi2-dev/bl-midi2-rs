//! Messages backed by chunked buffers: the packets of a message read and written in place,
//! where other data sits between them.

#[allow(unused_imports)]
use midi2::error::InvalidData;
#[allow(unused_imports)]
use pretty_assertions::assert_eq;

/// `words` split into chunks of `chunk_len` words.
fn split(words: &[u32], chunk_len: usize) -> std::vec::Vec<&[u32]> {
    words.chunks(chunk_len).collect()
}

#[test]
#[cfg(any(
    feature = "channel-voice1",
    feature = "channel-voice2",
    feature = "flex-data",
    feature = "sysex7",
    feature = "sysex8",
    feature = "system-common",
    feature = "ump-stream",
    feature = "utility"
))]
fn no_chunks() {
    let chunks: [&[u32]; 0] = [];
    assert_eq!(
        midi2::UmpMessage::try_from(&chunks[..]),
        Err(InvalidData("Ump message slice is empty"))
    );
}

#[cfg(feature = "channel-voice2")]
mod channel_voice2 {
    use super::*;
    use midi2::{channel_voice2::NoteOn, prelude::*};
    use pretty_assertions::assert_eq;

    #[test]
    fn read() {
        let chunks = split(&[0x4898_5E03, 0x6A14_E98A], 2);
        let message = NoteOn::try_from(&chunks[..]).unwrap();
        assert_eq!(message.note_number(), u7::new(0x5E));
        assert_eq!(message.velocity(), 0x6A14);
    }

    #[test]
    fn unequal_chunks() {
        let chunks: [&[u32]; 2] = [&[0x4898_5E03, 0x6A14_E98A], &[0x0]];
        assert_eq!(
            NoteOn::try_from(&chunks[..]),
            Err(InvalidData("Every chunk should be the same length"))
        );
    }

    #[test]
    fn unequal_chunks_through_ump_message() {
        let chunks: [&[u32]; 2] = [&[0x4898_5E03, 0x6A14_E98A], &[0x0]];
        assert_eq!(
            UmpMessage::try_from(&chunks[..]),
            Err(InvalidData("Every chunk should be the same length"))
        );
    }

    #[test]
    fn empty_chunk() {
        let chunks: [&[u32]; 1] = [&[]];
        assert_eq!(
            NoteOn::try_from(&chunks[..]),
            Err(InvalidData("Slice is too short"))
        );
    }

    #[test]
    fn packets_split_across_chunks() {
        let chunks = split(&[0x4898_5E03, 0x6A14_E98A], 1);
        assert_eq!(
            NoteOn::try_from(&chunks[..]),
            Err(InvalidData(
                "Chunks should hold whole packets of the message"
            ))
        );
    }

    #[test]
    fn rebuffer_into_array() {
        let chunks = split(&[0x4898_5E03, 0x6A14_E98A], 2);
        let message = NoteOn::try_from(&chunks[..]).unwrap();
        let owned: NoteOn<[u32; 4]> = message.try_rebuffer_into().unwrap();
        assert_eq!(owned.data(), &[0x4898_5E03, 0x6A14_E98A]);
    }

    #[test]
    fn debug() {
        let chunks = split(&[0x4898_5E03, 0x6A14_E98A], 2);
        let message = NoteOn::try_from(&chunks[..]).unwrap();
        assert_eq!(
            std::format!("{message:?}"),
            "NoteOn([0x48985E03, 0x6A14E98A])"
        );
    }
}

#[cfg(feature = "sysex7")]
mod sysex7 {
    use midi2::{prelude::*, sysex7::Sysex7};
    use pretty_assertions::assert_eq;

    /// A sysex7 message of three packets, with a timestamp and a note on between them.
    const SEQUENCE: [u32; 8] = [
        0x3416_0001,
        0x0203_0405,
        0x0020_1234,
        0x3426_0607,
        0x0809_0A0B,
        0x2090_4060,
        0x3432_0C0D,
        0x0000_0000,
    ];

    /// The packets of the sysex7 message in [SEQUENCE].
    fn packets(sequence: &[u32]) -> [&[u32]; 3] {
        [&sequence[0..2], &sequence[3..5], &sequence[6..8]]
    }

    #[test]
    fn payload() {
        let packets = packets(&SEQUENCE);
        let message = Sysex7::try_from(&packets[..]).unwrap();
        assert_eq!(
            message
                .payload()
                .map(u8::from)
                .collect::<std::vec::Vec<_>>(),
            (0x0..0xE).collect::<std::vec::Vec<u8>>()
        );
    }

    #[test]
    fn group() {
        let packets = packets(&SEQUENCE);
        let message = Sysex7::try_from(&packets[..]).unwrap();
        assert_eq!(message.group(), u4::new(0x4));
    }

    #[test]
    fn packets_iterator() {
        let packets = packets(&SEQUENCE);
        let message = Sysex7::try_from(&packets[..]).unwrap();
        let read: std::vec::Vec<std::vec::Vec<u32>> =
            message.packets().map(|packet| packet.to_vec()).collect();
        assert_eq!(
            read,
            std::vec![
                std::vec![0x3416_0001, 0x0203_0405],
                std::vec![0x3426_0607, 0x0809_0A0B],
                std::vec![0x3432_0C0D, 0x0000_0000],
            ]
        );
    }

    #[test]
    fn ump_message() {
        let packets = packets(&SEQUENCE);
        let message = UmpMessage::try_from(&packets[..]).unwrap();
        assert!(matches!(message, UmpMessage::Sysex7(_)));
    }

    #[cfg(feature = "std")]
    #[test]
    fn rebuffer_into_vec() {
        let packets = packets(&SEQUENCE);
        let message = Sysex7::try_from(&packets[..]).unwrap();
        let owned: Sysex7<std::vec::Vec<u32>> = message.rebuffer_into();
        assert_eq!(
            owned.data(),
            &[
                0x3416_0001,
                0x0203_0405,
                0x3426_0607,
                0x0809_0A0B,
                0x3432_0C0D,
                0x0000_0000
            ]
        );
    }

    #[test]
    fn set_byte() {
        let mut sequence = SEQUENCE;
        let mut packets = sequence.get_disjoint_mut([0..2, 3..5, 6..8]).unwrap();
        let mut message = Sysex7::try_from(&mut packets[..]).unwrap();
        message.set_byte(u7::new(0x7F), 7);
        assert_eq!(sequence[3], 0x3426_067F);
    }

    #[test]
    fn set_group() {
        let mut sequence = SEQUENCE;
        let mut packets = sequence.get_disjoint_mut([0..2, 3..5, 6..8]).unwrap();
        let mut message = Sysex7::try_from(&mut packets[..]).unwrap();
        message.set_group(u4::new(0x9));
        assert_eq!(
            (sequence[0], sequence[3], sequence[6]),
            (0x3916_0001, 0x3926_0607, 0x3932_0C0D)
        );
    }

    #[test]
    fn set_group_leaves_data_between_packets() {
        let mut sequence = SEQUENCE;
        let mut packets = sequence.get_disjoint_mut([0..2, 3..5, 6..8]).unwrap();
        let mut message = Sysex7::try_from(&mut packets[..]).unwrap();
        message.set_group(u4::new(0x9));
        assert_eq!((sequence[2], sequence[5]), (0x0020_1234, 0x2090_4060));
    }

    #[test]
    fn try_set_payload_within_capacity() {
        let mut sequence = SEQUENCE;
        let mut packets = sequence.get_disjoint_mut([0..2, 3..5, 6..8]).unwrap();
        let mut message = Sysex7::try_from(&mut packets[..]).unwrap();
        message.try_set_payload((0x10..0x18).map(u7::new)).unwrap();
        assert_eq!(
            sequence,
            [
                0x3416_1011,
                0x1213_1415,
                0x0020_1234,
                0x3432_1617,
                0x0000_0000,
                0x2090_4060,
                0x3432_0C0D,
                0x0000_0000,
            ]
        );
    }

    #[test]
    fn try_set_payload_beyond_capacity() {
        let mut sequence = SEQUENCE;
        let mut packets = sequence.get_disjoint_mut([0..2, 3..5, 6..8]).unwrap();
        let mut message = Sysex7::try_from(&mut packets[..]).unwrap();
        assert_eq!(
            message.try_set_payload((0x0..0x13).map(u7::new)),
            Err(midi2::error::BufferOverflow)
        );
    }
}

#[cfg(feature = "sysex8")]
mod sysex8 {
    use super::*;
    use midi2::{prelude::*, sysex8::Sysex8};
    use pretty_assertions::assert_eq;

    const MESSAGE: [u32; 8] = [
        0x501E_BE00,
        0x0102_0304,
        0x0506_0708,
        0x090A_0B0C,
        0x5034_BE0D,
        0x0E0F_1000,
        0x0000_0000,
        0x0000_0000,
    ];

    #[test]
    fn payload_matches_contiguous() {
        let chunks = split(&MESSAGE, 4);
        let chunked = Sysex8::try_from(&chunks[..]).unwrap();
        let contiguous = Sysex8::try_from(&MESSAGE[..]).unwrap();
        assert!(chunked.payload().eq(contiguous.payload()));
    }

    #[test]
    fn stream_id() {
        let chunks = split(&MESSAGE, 4);
        let message = Sysex8::try_from(&chunks[..]).unwrap();
        assert_eq!(message.stream_id(), 0xBE);
    }

    #[test]
    fn packets_split_across_chunks() {
        let chunks = split(&MESSAGE, 2);
        assert_eq!(
            Sysex8::try_from(&chunks[..]),
            Err(InvalidData(
                "Chunks should hold whole packets of the message"
            ))
        );
    }

    #[test]
    fn splice_payload() {
        let mut message = MESSAGE;
        let mut chunks: std::vec::Vec<&mut [u32]> = message.chunks_mut(4).collect();
        let mut sysex = Sysex8::try_from(&mut chunks[..]).unwrap();
        sysex
            .try_splice_payload([0xAA, 0xBB].into_iter(), 1..3)
            .unwrap();
        assert_eq!(
            sysex.payload().collect::<std::vec::Vec<_>>(),
            std::vec![
                0x0, 0xAA, 0xBB, 0x3, 0x4, 0x5, 0x6, 0x7, 0x8, 0x9, 0xA, 0xB, 0xC, 0xD, 0xE, 0xF,
            ]
        );
    }
}

#[cfg(all(feature = "flex-data", feature = "std"))]
mod flex_data {
    use midi2::flex_data::LyricistName;
    use pretty_assertions::assert_eq;

    #[test]
    fn text() {
        let sequence = [
            0xD050_0106,
            0x4769_6D6D,
            0x6520_736F,
            0x6D65_2073,
            0x0020_1234,
            0xD0D0_0106,
            0x6967_6E61,
            0x6C21_0000,
            0x0000_0000,
        ];
        let packets = [&sequence[0..4], &sequence[5..9]];
        let message = LyricistName::try_from(&packets[..]).unwrap();
        assert_eq!(message.text(), "Gimme some signal!");
    }

    #[test]
    #[should_panic(expected = "Every chunk should be the same length")]
    fn try_new_with_unequal_chunks() {
        let mut first = [0x0; 4];
        let mut second = [0x0; 3];
        let mut chunks = [&mut first[..], &mut second[..]];
        let _ = LyricistName::try_new_with_buffer(&mut chunks[..]);
    }

    #[test]
    fn try_set_text() {
        let mut sequence = [0x0; 9];
        sequence[4] = 0x0020_1234;
        let mut packets = sequence.get_disjoint_mut([0..4, 5..9]).unwrap();
        let mut message = LyricistName::try_new_with_buffer(&mut packets[..]).unwrap();
        message.try_set_text("Gimme some signal!").unwrap();
        assert_eq!(
            (message.text(), sequence[4]),
            (std::string::String::from("Gimme some signal!"), 0x0020_1234)
        );
    }
}

#[cfg(all(feature = "ump-stream", feature = "std"))]
mod ump_stream {
    use super::*;
    use midi2::{prelude::*, ump_stream::EndpointName};
    use pretty_assertions::assert_eq;

    #[test]
    fn name_matches_contiguous() {
        let mut message = EndpointName::<std::vec::Vec<u32>>::new();
        message.set_name("Gimme some signal 🔊 🙌");
        let chunks = split(message.data(), 4);
        let chunked = EndpointName::try_from(&chunks[..]).unwrap();
        assert_eq!(chunked.name(), "Gimme some signal 🔊 🙌");
    }
}

/// Messages parsed with `try_from_buffer` from buffer types with no `TryFrom` impl.
mod try_from_buffer {
    #[allow(unused_imports)]
    use super::*;
    #[allow(unused_imports)]
    use midi2::{
        buffer::{Buffer, BufferMut},
        prelude::*,
    };
    #[allow(unused_imports)]
    use pretty_assertions::assert_eq;

    /// A chunked buffer which keeps each packet of two words in its own array.
    #[allow(dead_code)]
    struct Packets<const N: usize>([[u32; 2]; N]);

    impl<const N: usize> Buffer for Packets<N> {
        type Unit = u32;
        fn chunk_count(&self) -> usize {
            N
        }
        fn chunk(&self, index: usize) -> &[u32] {
            &self.0[index]
        }
    }

    impl<const N: usize> BufferMut for Packets<N> {
        fn chunk_mut(&mut self, index: usize) -> &mut [u32] {
            &mut self.0[index]
        }
    }

    /// A chunked buffer which keeps each word in its own array.
    #[allow(dead_code)]
    struct Words<const N: usize>([[u32; 1]; N]);

    impl<const N: usize> Buffer for Words<N> {
        type Unit = u32;
        fn chunk_count(&self) -> usize {
            N
        }
        fn chunk(&self, index: usize) -> &[u32] {
            &self.0[index]
        }
    }

    /// A byte buffer of more than one chunk, which no message supports.
    #[allow(dead_code)]
    struct ByteChunks([[u8; 3]; 2]);

    impl Buffer for ByteChunks {
        type Unit = u8;
        fn chunk_count(&self) -> usize {
            2
        }
        fn chunk(&self, index: usize) -> &[u8] {
            &self.0[index]
        }
    }

    /// The packets of a sysex7 message with the payload bytes 0x0 to 0x13.
    #[allow(dead_code)]
    const SYSEX7: [[u32; 2]; 4] = [
        [0x3016_0001, 0x0203_0405],
        [0x3026_0607, 0x0809_0A0B],
        [0x3026_0C0D, 0x0E0F_1011],
        [0x3032_1213, 0x0000_0000],
    ];

    #[test]
    #[cfg(feature = "channel-voice2")]
    fn message_from_custom_chunked_buffer() {
        let message =
            midi2::channel_voice2::NoteOn::try_from_buffer(Packets([[0x4898_5E03, 0x6A14_E98A]]))
                .unwrap();
        assert_eq!(message.note_number(), u7::new(0x5E));
    }

    #[test]
    #[cfg(feature = "channel-voice2")]
    fn write_through_custom_chunked_buffer() {
        let mut message =
            midi2::channel_voice2::NoteOn::try_from_buffer(Packets([[0x4898_5E03, 0x6A14_E98A]]))
                .unwrap();
        message.set_note_number(u7::new(0x3C));
        assert_eq!(message.note_number(), u7::new(0x3C));
    }

    #[test]
    #[cfg(feature = "channel-voice2")]
    fn custom_chunks_split_packets() {
        assert_eq!(
            midi2::channel_voice2::NoteOn::try_from_buffer(Words([[0x4898_5E03], [0x6A14_E98A]]))
                .err(),
            Some(InvalidData(
                "Chunks should hold whole packets of the message"
            ))
        );
    }

    #[test]
    #[cfg(feature = "channel-voice2")]
    fn group_from_custom_chunked_buffer() {
        let message = midi2::channel_voice2::ChannelVoice2::try_from_buffer(Packets([[
            0x4898_5E03,
            0x6A14_E98A,
        ]]))
        .unwrap();
        assert!(matches!(
            message,
            midi2::channel_voice2::ChannelVoice2::NoteOn(_)
        ));
    }

    #[test]
    #[cfg(feature = "sysex7")]
    fn sysex7_from_custom_chunked_buffer() {
        let message = midi2::sysex7::Sysex7::try_from_buffer(Packets(SYSEX7)).unwrap();
        assert!(message.payload().eq((0..20).map(u7::new)));
    }

    #[test]
    #[cfg(feature = "sysex7")]
    fn ump_message_from_custom_chunked_buffer() {
        let message = UmpMessage::try_from_buffer(Packets(SYSEX7)).unwrap();
        assert!(matches!(message, UmpMessage::Sysex7(_)));
    }

    #[test]
    #[cfg(all(feature = "channel-voice2", feature = "std"))]
    fn message_from_vec() {
        let message =
            midi2::channel_voice2::NoteOn::try_from_buffer(std::vec![0x4898_5E03, 0x6A14_E98A])
                .unwrap();
        assert_eq!(message.note_number(), u7::new(0x5E));
    }

    #[test]
    #[cfg(feature = "channel-voice1")]
    fn bytes_message_from_array() {
        let message = BytesMessage::try_from_buffer([0x90_u8, 0x3C, 0x40]).unwrap();
        assert!(matches!(message, BytesMessage::ChannelVoice1(_)));
    }

    #[test]
    #[cfg(feature = "channel-voice1")]
    fn chunked_bytes() {
        assert_eq!(
            midi2::channel_voice1::NoteOn::try_from_buffer(ByteChunks([
                [0x90, 0x3C, 0x40],
                [0x90, 0x3C, 0x40]
            ]))
            .err(),
            Some(InvalidData("A byte buffer should be one chunk"))
        );
    }

    #[test]
    #[cfg(feature = "channel-voice1")]
    fn chunked_bytes_through_bytes_message() {
        assert_eq!(
            BytesMessage::try_from_buffer(ByteChunks([[0x90, 0x3C, 0x40], [0x90, 0x3C, 0x40]]))
                .err(),
            Some(InvalidData("A byte buffer should be one chunk"))
        );
    }
}
