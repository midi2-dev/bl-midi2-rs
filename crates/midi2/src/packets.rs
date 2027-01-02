use crate::{buffer::Ump, packet::Packet};

/// Iterator type for reading the individual packets of a
/// [Ump](crate::buffer::Ump) backed message with buffer type `B`.
///
/// Returned from [Packets::packets].
pub struct PacketsIterator<'a, B>(pub(crate) crate::detail::words::Packets<'a, B>);

impl<B> Clone for PacketsIterator<'_, B> {
    fn clone(&self) -> Self {
        PacketsIterator(self.0.clone())
    }
}

impl<B: Ump> core::fmt::Debug for PacketsIterator<'_, B> {
    fn fmt(&self, fmt: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        fmt.debug_tuple("PacketsIterator").field(&self.0).finish()
    }
}

impl<B: Ump> core::iter::Iterator for PacketsIterator<'_, B> {
    type Item = crate::packet::Packet;
    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(|data| Packet::try_from(data).unwrap())
    }
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.0.nth(n).map(|data| Packet::try_from(data).unwrap())
    }
    fn count(self) -> usize
    where
        Self: Sized,
    {
        self.0.count()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl<B: Ump> core::iter::FusedIterator for PacketsIterator<'_, B> {}

impl<B: Ump> core::iter::ExactSizeIterator for PacketsIterator<'_, B> {
    fn len(&self) -> usize {
        self.0.len()
    }
}

/// Read the individual packets of a message represented with UMP packets.
///
/// ## Basic Usage
///
/// ```rust
/// use midi2::prelude::*;
///
/// let mut message = flex_data::ProjectName::<Vec<u32>>::new();
/// message.set_text("Shadows of the Forgotten Cathedral");
///
/// let mut packets = message.packets();
///
/// assert_eq!(&*packets.next().unwrap(), &[0xD0500101, 0x53686164, 0x6F777320, 0x6F662074][..]);
/// assert_eq!(&*packets.next().unwrap(), &[0xD0900101, 0x68652046, 0x6F72676F, 0x7474656E][..]);
/// assert_eq!(&*packets.next().unwrap(), &[0xD0D00101, 0x20436174, 0x68656472, 0x616C0000][..]);
/// assert_eq!(packets.next(), None);
/// ```
///
/// Packets may be shorter than 128 bytes for certain messages which are represented by shorter
/// packets.
///
/// ```rust
/// use midi2::prelude::*;
///
/// let mut message = sysex7::Sysex7::<Vec<u32>>::new();
/// message.set_payload((0..20).map(u7::new));
///
/// let mut packets = message.packets();
///
/// assert_eq!(&*packets.next().unwrap(), &[0x30160001, 0x2030405][..]);
/// assert_eq!(&*packets.next().unwrap(), &[0x30260607, 0x8090A0B][..]);
/// assert_eq!(&*packets.next().unwrap(), &[0x30260C0D, 0xE0F1011][..]);
/// assert_eq!(&*packets.next().unwrap(), &[0x30321213, 0x0][..]);
/// assert_eq!(packets.next(), None);
/// ```
pub trait Packets {
    /// The buffer backing the message.
    type Buffer: Ump;
    fn packets(&self) -> PacketsIterator<'_, Self::Buffer>;
}
