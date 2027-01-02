use crate::{
    buffer::{Buffer, BufferMut, Ump},
    detail::{
        property,
        words::{Words, WordsMut},
    },
};

mod device_identity;
mod end_of_clip;
mod endpoint_discovery;
mod endpoint_info;
mod endpoint_name;
mod function_block_discovery;
mod function_block_info;
mod function_block_name;
mod generated;
mod packet;
mod product_instance_id;
mod start_of_clip;
mod stream_configuration_notification;
mod stream_configuration_request;

pub use generated::*;
pub use packet::{Format, Packet};

pub(crate) const UMP_MESSAGE_TYPE: u8 = 0xF;
const COMPLETE_FORMAT: u8 = 0x0;
const START_FORMAT: u8 = 0x1;
const CONTINUE_FORMAT: u8 = 0x2;
const END_FORMAT: u8 = 0x3;

struct StatusProperty<const STATUS: u16>;

impl<const STATUS: u16, B: Ump> property::Property<B> for StatusProperty<STATUS> {
    type Type = ();
}

impl<'a, const STATUS: u16, B: Ump> property::ReadProperty<'a, B> for StatusProperty<STATUS> {
    fn read(_buffer: &'a B) -> Self::Type {}
    fn validate(buffer: &B) -> Result<(), crate::error::InvalidData> {
        if Words::new(buffer)
            .packets(4)
            .all(|packet| status_from_buffer(packet) == STATUS)
        {
            Ok(())
        } else {
            Err(crate::error::InvalidData("Incorrect message status"))
        }
    }
}

impl<const STATUS: u16, B: Ump + BufferMut> property::WriteProperty<B> for StatusProperty<STATUS> {
    fn validate(_v: &Self::Type) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
    fn write(buffer: &mut B, _v: Self::Type) {
        let mut words = WordsMut::new(buffer);
        for index in 0..words.packet_count(4) {
            let packet = words.packet_mut(index, 4);
            packet[0] &= !0x03FF_0000;
            packet[0] |= (STATUS as u32) << 16;
        }
    }
    fn default() -> Self::Type {}
}

struct ConsistentFormatsProperty;

impl<B: Ump> property::Property<B> for ConsistentFormatsProperty {
    type Type = ();
}

impl<'a, B: Ump> property::ReadProperty<'a, B> for ConsistentFormatsProperty {
    fn read(_buffer: &'a B) -> Self::Type {}

    fn validate(buffer: &B) -> Result<(), crate::error::InvalidData> {
        use crate::detail::helpers::validate_sysex_group_statuses;
        use crate::detail::BitOps;

        validate_sysex_group_statuses(
            Words::new(buffer),
            |p| u8::from(p[0].crumb(2)) == COMPLETE_FORMAT,
            |p| u8::from(p[0].crumb(2)) == START_FORMAT,
            |p| u8::from(p[0].crumb(2)) == CONTINUE_FORMAT,
            |p| u8::from(p[0].crumb(2)) == END_FORMAT,
            4,
            crate::ux::u4::new(UMP_MESSAGE_TYPE),
        )
    }
}

impl<B: Ump + BufferMut> property::WriteProperty<B> for ConsistentFormatsProperty {
    fn default() -> Self::Type {}
    fn write(buffer: &mut B, _v: Self::Type) {
        set_format_fields(WordsMut::new(buffer))
    }
    fn validate(_v: &Self::Type) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
}

struct TextWriteStrProperty<'a, const OFFSET: usize>(core::marker::PhantomData<&'a u8>);

impl<'a, const OFFSET: usize, B: Ump> property::Property<B> for TextWriteStrProperty<'a, OFFSET> {
    type Type = &'a str;
}

impl<const OFFSET: usize, B: Ump + BufferMut> property::WriteProperty<B>
    for TextWriteStrProperty<'_, OFFSET>
{
    fn write(buffer: &mut B, text: Self::Type) {
        use crate::detail::BitOps;

        let mut words = WordsMut::new(buffer);
        let mut packet_index = 0;
        let mut byte_index = 0;

        for b in text.as_bytes() {
            words
                .get_mut(packet_index * 4 + (byte_index + 2 + OFFSET) / 4)
                .set_octet((byte_index + 2 + OFFSET) % 4, *b);

            if byte_index == 13 - OFFSET {
                // end of the packet
                packet_index += 1;
                byte_index = 0;
            } else {
                byte_index += 1;
            }
        }
    }
    fn default() -> Self::Type {
        ""
    }
    fn validate(_v: &Self::Type) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
}

impl<const OFFSET: usize, B: Ump + BufferMut> property::ResizeProperty<B>
    for TextWriteStrProperty<'_, OFFSET>
{
    fn resize(buffer: &mut B, value: &Self::Type)
    where
        B: crate::buffer::BufferResize,
    {
        let buffer_size = required_buffer_size_for_str::<OFFSET>(value);
        buffer.resize(buffer_size);
        clear_payload::<OFFSET, _>(WordsMut::new(buffer));

        write_message_header_data(WordsMut::new(buffer), buffer_size);
        set_format_fields(WordsMut::new(buffer));
    }

    fn try_resize(buffer: &mut B, value: &Self::Type) -> Result<(), crate::error::BufferOverflow>
    where
        B: crate::buffer::BufferTryResize,
    {
        let buffer_size = required_buffer_size_for_str::<OFFSET>(value);
        buffer.try_resize(buffer_size)?;
        clear_payload::<OFFSET, _>(WordsMut::new(buffer));

        write_message_header_data(WordsMut::new(buffer), buffer_size);
        set_format_fields(WordsMut::new(buffer));

        Ok(())
    }
}

pub struct TextBytesIterator<'a, B> {
    buffer: Words<'a, B>,
    packet_index: usize,
    byte_index: usize,
    offset: usize,
}

impl<B: Ump> core::iter::Iterator for TextBytesIterator<'_, B> {
    type Item = u8;
    fn next(&mut self) -> Option<Self::Item> {
        while !self.finished() && self.value() == 0 {
            self.advance();
        }
        if self.finished() {
            return None;
        }
        let ret = Some(self.value());
        self.advance();
        ret
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        ((self.buffer.len() - 1) * 14, Some(self.buffer.len() * 14))
    }
}

impl<B: Ump> core::iter::FusedIterator for TextBytesIterator<'_, B> {}

impl<B: Ump> TextBytesIterator<'_, B> {
    fn finished(&self) -> bool {
        self.buffer.len() / 4 <= self.packet_index
    }
    fn advance(&mut self) {
        self.byte_index += 1;
        if self.byte_index == 14 - self.offset {
            // end of message
            self.packet_index += 1;
            self.byte_index = 0;
        }
    }
    fn value(&mut self) -> u8 {
        use crate::detail::BitOps;
        let buffer_index = self.packet_index * 4 + (self.byte_index + 2 + self.offset) / 4;
        let byte_index = (self.byte_index + 2 + self.offset) % 4;
        self.buffer.get(buffer_index).octet(byte_index)
    }
}

struct TextReadBytesProperty<'a>(core::marker::PhantomData<&'a u8>);

impl<'a, B: 'a + Ump> property::Property<B> for TextReadBytesProperty<'a> {
    type Type = TextBytesIterator<'a, B>;
}

impl<'a, B: 'a + Ump> property::ReadProperty<'a, B> for TextReadBytesProperty<'a> {
    fn read(buffer: &'a B) -> <Self as property::Property<B>>::Type {
        TextBytesIterator {
            buffer: Words::new(buffer),
            packet_index: 0,
            byte_index: 0,
            offset: 0,
        }
    }
    fn validate(_buffer: &B) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
}

#[cfg(feature = "std")]
struct TextReadStringProperty;

#[cfg(feature = "std")]
impl<B: Ump> property::Property<B> for TextReadStringProperty {
    type Type = std::string::String;
}

#[cfg(feature = "std")]
impl<'a, B: Ump> property::ReadProperty<'a, B> for TextReadStringProperty {
    fn read(buffer: &'a B) -> Self::Type {
        let bytes = TextReadBytesProperty::read(buffer).collect();
        std::string::String::from_utf8(bytes).unwrap()
    }
    fn validate(buffer: &B) -> Result<(), crate::error::InvalidData> {
        let bytes = TextReadBytesProperty::read(buffer).collect();
        std::string::String::from_utf8(bytes).map_err(|_| {
            crate::error::InvalidData("Payload bytes do not represent a valid utf string")
        })?;
        Ok(())
    }
}

/// Set the format field of each packet of the message at the start of `words`.
///
/// # Panics
///
/// Panics if the first packet isn't a UMP stream packet.
fn set_format_fields<B: BufferMut>(mut words: WordsMut<'_, B>) {
    use crate::detail::BitOps;
    use crate::ux::u2;

    let count = message_packet_count(words.as_words());
    assert!(count > 0, "Can't be called with empty buffer");
    for index in 0..count {
        let format = match (index, count) {
            (_, 1) => COMPLETE_FORMAT,
            (0, _) => START_FORMAT,
            (i, n) if i + 1 == n => END_FORMAT,
            _ => CONTINUE_FORMAT,
        };
        words.packet_mut(index, 4)[0].set_crumb(2, u2::new(format));
    }
}

/// The number of UMP stream packets at the start of `words`.
fn message_packet_count<B: Buffer>(words: Words<'_, B>) -> usize {
    use crate::detail::BitOps;
    words
        .packets(4)
        .take_while(|packet| u8::from(packet[0].nibble(0)) == UMP_MESSAGE_TYPE)
        .count()
}

/// Zero the text bytes of every packet in `words`.
fn clear_payload<const OFFSET: usize, B: BufferMut>(mut words: WordsMut<'_, B>) {
    use crate::detail::BitOps;
    debug_assert!(OFFSET < 2);
    for index in 0..words.packet_count(4) {
        let packet = words.packet_mut(index, 4);
        if OFFSET < 1 {
            packet[0].set_octet(2, 0);
        }
        if OFFSET < 2 {
            packet[0].set_octet(3, 0);
        }
        packet[1..].fill(0x0);
    }
}

fn required_buffer_size_for_str<const OFFSET: usize>(s: &str) -> usize {
    let str_size = s.len();
    let packet_capacity = 14 - OFFSET;
    if str_size.is_multiple_of(packet_capacity) {
        if str_size == 0 {
            4
        } else {
            str_size * 4 / packet_capacity
        }
    } else {
        4 * (str_size / packet_capacity + 1)
    }
}

/// Write the header of each packet of a message of `size` words, and clear the first word
/// of each packet after it.
fn write_message_header_data<B: BufferMut>(mut words: WordsMut<'_, B>, size: usize) {
    use crate::detail::BitOps;
    use crate::ux::u4;

    let status = status_from_buffer(words.packet(0, 4));
    let message_packets = size / 4;

    for index in 0..message_packets {
        let packet = words.packet_mut(index, 4);
        packet[0].set_nibble(0, u4::new(UMP_MESSAGE_TYPE));
        packet[0] &= !0x03FF_0000;
        packet[0] |= (status as u32) << 16;
    }

    for index in message_packets..words.packet_count(4) {
        words.packet_mut(index, 4)[0] = 0x0;
    }
}

fn message_size<B: crate::buffer::Ump>(buffer: &B) -> usize {
    use crate::detail::BitOps;

    Words::new(buffer)
        .packets(4)
        .position(|p| {
            let format: u8 = p[0].crumb(2).into();
            format == COMPLETE_FORMAT || format == END_FORMAT
        })
        .expect("Message is in an invalid state. Couldn't find end packet.")
        * 4
        + 4
}

fn status_from_buffer(buffer: &[u32]) -> u16 {
    ((buffer[0] & 0x03FF_0000) >> 16) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn try_from_data() {
        assert_eq!(
            UmpStream::try_from(
                &[
                    0xF403_5268,
                    0x7974_686D,
                    0x5265_7665,
                    0x6C61_7469,
                    0xF803_6F6E,
                    0x3A20_4265,
                    0x6174_7320,
                    0x4265_796F,
                    0xF803_6E64,
                    0x2042_6F75,
                    0x6E64_6172,
                    0x6965_73F0,
                    0xFC03_9F8C,
                    0x8DF0_9FA5,
                    0x81F0_9F9A,
                    0x8000_0000,
                ][..]
            ),
            Ok(UmpStream::EndpointName(
                EndpointName::try_from(
                    &[
                        0xF403_5268,
                        0x7974_686D,
                        0x5265_7665,
                        0x6C61_7469,
                        0xF803_6F6E,
                        0x3A20_4265,
                        0x6174_7320,
                        0x4265_796F,
                        0xF803_6E64,
                        0x2042_6F75,
                        0x6E64_6172,
                        0x6965_73F0,
                        0xFC03_9F8C,
                        0x8DF0_9FA5,
                        0x81F0_9F9A,
                        0x8000_0000,
                    ][..]
                )
                .unwrap()
            ))
        );
    }

    #[test]
    fn packets() {
        use crate::Packets;

        let message = UmpStream::try_from(
            &[
                0xF403_5268,
                0x7974_686D,
                0x5265_7665,
                0x6C61_7469,
                0xF803_6F6E,
                0x3A20_4265,
                0x6174_7320,
                0x4265_796F,
                0xF803_6E64,
                0x2042_6F75,
                0x6E64_6172,
                0x6965_73F0,
                0xFC03_9F8C,
                0x8DF0_9FA5,
                0x81F0_9F9A,
                0x8000_0000,
            ][..],
        )
        .unwrap();

        let mut packets = message.packets();
        assert_eq!(
            &*packets.next().unwrap(),
            &[0xF403_5268, 0x7974_686D, 0x5265_7665, 0x6C61_7469,][..],
        );
        assert_eq!(
            &*packets.next().unwrap(),
            &[0xF803_6F6E, 0x3A20_4265, 0x6174_7320, 0x4265_796F,][..],
        );
        assert_eq!(
            &*packets.next().unwrap(),
            &[0xF803_6E64, 0x2042_6F75, 0x6E64_6172, 0x6965_73F0,][..],
        );
        assert_eq!(
            &*packets.next().unwrap(),
            &[0xFC03_9F8C, 0x8DF0_9FA5, 0x81F0_9F9A, 0x8000_0000,][..],
        );
        assert_eq!(packets.next(), None,);
    }
}
