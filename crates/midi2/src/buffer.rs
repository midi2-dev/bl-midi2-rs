//! Generic backing buffers for messages wrapper types.
//!
//! All messages in midi2 are backed by a generic buffer type.
//!
//! ```rust
//! use midi2::prelude::*;
//!
//! let buffer = [
//!     0x3E16_0001,
//!     0x0203_0405,
//!     0x3E26_0607,
//!     0x0809_0A0B,
//!     0x3E26_0C0D,
//!     0x0E0F_1011,
//!     0x3E26_1213,
//!     0x1415_1617,
//!     0x3E26_1819,
//!     0x1A1B_1C1D,
//!     0x3E26_1E1F,
//!     0x2021_2223,
//!     0x3E26_2425,
//!     0x2627_2829,
//!     0x3E26_2A2B,
//!     0x2C2D_2E2F,
//!     0x3E32_3031,
//!     0x0000_0000,
//! ];
//!
//! // A message can be backed with a borrowed slice of data.
//! let message: UmpMessage<&[u32]> = UmpMessage::try_from(&buffer[..]).expect("Valid data");
//!
//! // Or a vector
//! let vector_backed: UmpMessage<Vec<u32>> = message.rebuffer_into();
//!
//! // Or a fixed size array
//! let arr_backed: UmpMessage<[u32; 18]> = vector_backed
//!     .try_rebuffer_into()
//!     .expect("Buffer large enough");
//!
//! // (Or indeed a custom buffer, if you implement the right traits!)
//! ```
//! A buffer can be any data type which holds `u32` or `u8` units, in one or
//! more chunks of equal length (see [Buffer]).
//!
//! The buffer traits are already implemented for some typical standard rust types,
//! which are all one contiguous chunk:
//! * `&[U] where U: Unit`
//! * `&mut [U] where U: Unit`
//! * `[U; SIZE] where U: Unit`
//! * `Vec<U> where U: Unit` (with the `std` feature enabled)
//!
//! ## Chunked Buffers
//!
//! `&[&[u32]]` and `&mut [&mut [u32]]` are UMP buffers of separate slices, or
//! chunks. They let a message be read and written in place when its packets
//! aren't next to each other in memory, such as in a sequence where timestamps
//! and other messages sit between them:
//!
//! ```rust
//! use midi2::prelude::*;
//!
//! let sequence = [
//!     0x3016_0001, 0x0203_0405, // sysex7 packet 1
//!     0x0020_1234,              // timestamp
//!     0x3026_0607, 0x0809_0A0B, // sysex7 packet 2
//!     0x2090_4060,              // note on
//!     0x3032_0C0D, 0x0000_0000, // sysex7 packet 3
//! ];
//!
//! let packets = [&sequence[0..2], &sequence[3..5], &sequence[6..8]];
//! let message = sysex7::Sysex7::try_from(&packets[..]).expect("Valid data");
//!
//! assert_eq!(message.payload_size(), 14);
//! ```
//!
//! [`slice::get_disjoint_mut`] is a convenient way to borrow mutable chunks
//! from one larger buffer:
//!
//! ```rust
//! use midi2::prelude::*;
//!
//! let mut sequence = [
//!     0x3016_0001, 0x0203_0405, // sysex7 packet 1
//!     0x0020_1234,              // timestamp
//!     0x3032_0607, 0x0809_0000, // sysex7 packet 2
//! ];
//!
//! let mut packets = sequence.get_disjoint_mut([0..2, 3..5]).expect("Disjoint");
//! let mut message = sysex7::Sysex7::try_from(&mut packets[..]).expect("Valid data");
//!
//! message.set_byte(u7::new(0x7F), 0);
//!
//! assert_eq!(sequence[0], 0x3016_7F01);
//! ```
//!
//! The chunks must all be the same length, and each must hold whole packets of
//! the message: creating the message fails otherwise. Byte buffers are always
//! one chunk. A mutable chunked buffer
//! can't grow: resizing succeeds up to the size of all its chunks.
//!
//! Messages backed by chunked buffers have the same api, except that
//! [Data](crate::Data) needs a [Contiguous] buffer.
//!
//! The api of the message wrapper changes depending on the traits of the
//! backing buffer.
//!
//! For example `&[U]` implements [Buffer]
//! but doesn't implement [BufferMut] so messages
//! backed by a `&[U]` are imutable.
//!
//! ```compile_fail,E0277
//! use midi2::{
//!     prelude::*,
//!     channel_voice1::NoteOn,
//! };
//!
//! let mut message: NoteOn<&[u32]> = NoteOn::try_from(&[0x2D9E_753D][..]).expect("Valid data");
//!
//! // the immutable api is available
//! assert_eq!(message.note_number(), u7::default());
//!
//! // error[E0277]: the trait bound `&[u32]: BufferMut` is not satisfied
//! message.set_note_number(u7::new(0x60));
//! ```
//!
//! `[U: SIZE]` buffers implement [BufferMut], but only
//! [BufferTryResize] so any methods which require
//! a resize are aivaible only in the fallible form.
//!
//! ```rust
//! use midi2::prelude::*;
//!
//! let mut message = sysex8::Sysex8::<[u32; 64]>::new();
//! assert_eq!(message.try_set_payload(0..20), Ok(()));
//! ```
//! `Vec<U>` implements [BufferMut] and [BufferResize].
//! Messages backed with with such buffers have the most powerful api.
//!
//! ```rust
//! use midi2::prelude::*;
//!
//! let mut message = sysex8::Sysex8::<Vec<u32>>::new();
//! message.set_payload(0..20); // "cannot" fail
//! ```
//!
//! ## Implementing Custom Buffers
//!
//! Using the traits from this module it is entirely
//! possible to create a custom backing buffer.
//!
//! One potential fancy use case might be to create a non-allocating
//! resizable buffer which uses an arena allocator.
//!
//! A contiguous buffer is one chunk:
//!
//! ```rust
//! use midi2::{prelude::*, buffer::{Buffer, BufferMut, Contiguous}};
//!
//! struct Words([u32; 4]);
//!
//! impl Buffer for Words {
//!     type Unit = u32;
//!     fn chunk_count(&self) -> usize {
//!         1
//!     }
//!     fn chunk(&self, _index: usize) -> &[u32] {
//!         &self.0
//!     }
//! }
//!
//! impl BufferMut for Words {
//!     fn chunk_mut(&mut self, _index: usize) -> &mut [u32] {
//!         &mut self.0
//!     }
//! }
//!
//! // Opt in to `Data`, which lends the message as one slice.
//! impl Contiguous for Words {}
//!
//! let message = channel_voice2::NoteOn::try_from_buffer(Words([0x4090_3C00, 0xC000_0000, 0x0, 0x0]))
//!     .expect("Valid data");
//! assert_eq!(message.note_number(), u7::new(0x3C));
//! assert_eq!(message.data(), &[0x4090_3C00, 0xC000_0000]);
//! ```
//!
//! `TryFrom` is only implemented for slices and chunked slices:
//! Rust's blanket `TryFrom` impl rules out one for every buffer type. Every
//! message, message group, [UmpMessage](crate::UmpMessage) and
//! [BytesMessage](crate::BytesMessage) has a `try_from_buffer` constructor
//! instead, which takes any buffer.
//!
//! A chunked buffer has more than one chunk. Here each packet of a sysex7
//! message is kept in its own array:
//!
//! ```rust
//! use midi2::{prelude::*, buffer::Buffer};
//!
//! struct Packets([[u32; 2]; 4]);
//!
//! impl Buffer for Packets {
//!     type Unit = u32;
//!     fn chunk_count(&self) -> usize {
//!         self.0.len()
//!     }
//!     fn chunk(&self, index: usize) -> &[u32] {
//!         &self.0[index]
//!     }
//! }
//!
//! let message = sysex7::Sysex7::try_from_buffer(Packets([
//!     [0x3016_0001, 0x0203_0405],
//!     [0x3026_0607, 0x0809_0A0B],
//!     [0x3026_0C0D, 0x0E0F_1011],
//!     [0x3032_1213, 0x0000_0000],
//! ]))
//! .expect("Valid data");
//! assert!(message.payload().eq((0..20).map(u7::new)));
//! ```

use crate::{
    detail::words::{Words, WordsMut},
    error::BufferOverflow,
};

/// The generic unit type contained within [Buffer] slices.
///
/// This is a sealed trait.
/// It's only implemented for [u8] and [u32].
///
/// A [Buffer] with `U = u8` is a [Bytes] buffer.
///
/// A [Buffer] with `U = u32` is a [Ump] buffer.
#[expect(private_bounds)]
pub trait Unit: Copy + UnitPrivate {
    fn zero() -> Self;
}

impl Unit for u8 {
    fn zero() -> Self {
        0x0
    }
}

impl Unit for u32 {
    fn zero() -> Self {
        0x0
    }
}

/// Generic data representation for MIDI message wrapper types.
///
/// A buffer holds its units in one or more chunks, all of the same length.
/// Unit `i` of the buffer is unit `i % chunk_len()` of chunk
/// `i / chunk_len()`.
///
/// A contiguous buffer, such as a slice, an array or a vector, is one chunk
/// and also implements [Contiguous].
/// A buffer of several chunks, such as `&[&[u32]]`, lets a message be read in
/// place when its packets aren't next to each other in memory.
///
/// Only [Ump] buffers may have more than one chunk.
/// A message rejects a [Bytes] buffer of more than one chunk, and a chunked
/// buffer whose chunks differ in length or would split one of its packets.
///
/// For more info see the [buffer module docs](crate::buffer).
pub trait Buffer {
    type Unit: Unit;
    /// The number of units in each chunk: by default, the length of the first.
    fn chunk_len(&self) -> usize {
        match self.chunk_count() {
            0 => 0,
            _ => self.chunk(0).len(),
        }
    }
    /// The number of chunks.
    fn chunk_count(&self) -> usize;
    /// The units of chunk `index`: `chunk_len()` of them.
    ///
    /// # Panics
    ///
    /// May panic if `index` isn't less than `chunk_count()`.
    fn chunk(&self, index: usize) -> &[Self::Unit];
}

/// Buffer types which own mutable data.
pub trait BufferMut: Buffer {
    /// The units of chunk `index`, to write to.
    ///
    /// # Panics
    ///
    /// May panic if `index` isn't less than `chunk_count()`.
    fn chunk_mut(&mut self, index: usize) -> &mut [<Self as Buffer>::Unit];
}

/// Buffers whose units are one slice: buffers of exactly one chunk.
///
/// Messages backed by a contiguous buffer can lend their data as a slice with
/// [Data](crate::Data).
pub trait Contiguous: Buffer {
    /// The buffer's units: its only chunk.
    fn buffer(&self) -> &[Self::Unit] {
        debug_assert_eq!(self.chunk_count(), 1, "A contiguous buffer is one chunk");
        self.chunk(0)
    }
}

/// Buffer types which are default constructible.
///
/// For more info see the [buffer module docs](crate::buffer).
// N.B. This is needed because core::default::Default
// is not implemented for arrays which are generic over size
pub trait BufferDefault {
    fn default() -> Self;
}

/// Buffer types which can support arbitrary resizing.
///
/// For more info see the [buffer module docs](crate::buffer).
pub trait BufferResize {
    fn resize(&mut self, size: usize);
}

/// Buffer types which can resize, but with a chance of failure.
///
/// Note: This trait is also implemented by buffers of a fixed size.
/// In this case `try_resize` should return Ok whenever
/// the requested size is less than or equal to the fixed
/// size of the buffer and an Err otherwise.
///
/// For more info see the [buffer module docs](crate::buffer).
pub trait BufferTryResize {
    fn try_resize(&mut self, size: usize) -> Result<(), BufferOverflow>;
}

/// Allow messages to convert between different backing buffers, by copying
/// the units of one buffer into another.
///
/// If a buffer `A` implements [`CopyFrom<B>`] then messages backed by `A`
/// can be created from messages backed by `B` with the
/// [`RebufferFrom`](crate::RebufferFrom) trait.
///
/// For more info see the [buffer module docs](crate::buffer).
pub trait CopyFrom<T>: Sized {
    fn copy_from(value: T) -> Self;
}

/// Allow messages to convert between different backing buffers.
///
/// If a buffer `A` implements `CopyInto<B>` then messages backed by `A`
/// can be converted into messages backed by `B` with the
/// [`RebufferInto`](crate::RebufferInto) trait.
///
/// Note that one should implement [`CopyFrom`]
/// and automatically get [`CopyInto`] for free from the blanket implementation
/// (similarly to [core::convert::Into]).
///
/// For more info see the [buffer module docs](crate::buffer).
pub trait CopyInto<T>: Sized {
    fn copy_into(self) -> T;
}

impl<T, U> CopyInto<U> for T
where
    U: CopyFrom<T>,
{
    fn copy_into(self) -> U {
        U::copy_from(self)
    }
}

/// Allow messages to convert between different backing buffers, by copying
/// the units of one buffer into another which may be too small.
///
/// If a buffer `A` implements [`TryCopyFrom<B>`] then messages backed by `A`
/// can be created from messages backed by `B` with the
/// [`TryRebufferFrom`](crate::TryRebufferFrom) trait.
///
/// For more info see the [buffer module docs](crate::buffer).
pub trait TryCopyFrom<T>: Sized {
    fn try_copy_from(value: T) -> Result<Self, crate::error::BufferOverflow>;
}

/// Allow messages to convert between different backing buffers with the possibility
/// of overflow.
///
/// If a buffer `A` implements `TryCopyInto<B>` then messages backed by `A`
/// can be converted into messages backed by `B` with the
/// [`TryRebufferInto`](crate::TryRebufferInto) trait.
///
/// Note that one should implement [`TryCopyFrom`]
/// and automatically get [`TryCopyInto`] for free from the blanket implementation
/// (similarly to [core::convert::Into]).
///
/// For more info see the [buffer module docs](crate::buffer).
pub trait TryCopyInto<T>: Sized {
    fn try_copy_into(self) -> Result<T, crate::error::BufferOverflow>;
}

impl<T, U> TryCopyInto<U> for T
where
    U: TryCopyFrom<T>,
{
    fn try_copy_into(self) -> Result<U, crate::error::BufferOverflow> {
        U::try_copy_from(self)
    }
}

/// Buffers with `Self::Unit = u32`.
///
/// For more info see the [buffer module docs](crate::buffer).
pub trait Ump: Buffer<Unit = u32> {}

impl<B: Buffer<Unit = u32>> Ump for B {}

/// Buffers with `Self::Unit = u8`.
///
/// For more info see the [buffer module docs](crate::buffer).
pub trait Bytes: Buffer<Unit = u8> {}

impl<B: Buffer<Unit = u8>> Bytes for B {}

/// Implements [Buffer] and [Contiguous] for a buffer type which derefs to a
/// slice of units, as one chunk.
macro_rules! contiguous_buffer {
    ($(#[$attr:meta])* [$($generics:tt)*] $ty:ty) => {
        $(#[$attr])*
        impl<$($generics)*> Buffer for $ty {
            type Unit = U;
            fn chunk_count(&self) -> usize {
                1
            }
            fn chunk(&self, index: usize) -> &[Self::Unit] {
                assert_eq!(index, 0, "A contiguous buffer has only chunk 0");
                &self[..]
            }
        }

        $(#[$attr])*
        impl<$($generics)*> Contiguous for $ty {}
    };
}

/// Implements [BufferMut] for a buffer type which derefs to a mutable slice of
/// units, as one chunk.
macro_rules! contiguous_buffer_mut {
    ($(#[$attr:meta])* [$($generics:tt)*] $ty:ty) => {
        $(#[$attr])*
        impl<$($generics)*> BufferMut for $ty {
            fn chunk_mut(&mut self, index: usize) -> &mut [<Self as Buffer>::Unit] {
                assert_eq!(index, 0, "A contiguous buffer has only chunk 0");
                &mut self[..]
            }
        }
    };
}

contiguous_buffer!([U: Unit] &[U]);
contiguous_buffer!([U: Unit] &mut [U]);
contiguous_buffer_mut!([U: Unit] &mut [U]);
contiguous_buffer!([const SIZE: usize, U: Unit] [U; SIZE]);
contiguous_buffer_mut!([const SIZE: usize, U: Unit] [U; SIZE]);
contiguous_buffer!(#[cfg(any(feature = "std", test))] [U: Unit] std::vec::Vec<U>);
contiguous_buffer_mut!(#[cfg(any(feature = "std", test))] [U: Unit] std::vec::Vec<U>);
contiguous_buffer!(#[cfg(any(feature = "std", test))] [U: Unit] &mut std::vec::Vec<U>);
contiguous_buffer_mut!(#[cfg(any(feature = "std", test))] [U: Unit] &mut std::vec::Vec<U>);

impl<const SIZE: usize, U: Unit> BufferDefault for [U; SIZE] {
    fn default() -> Self {
        [U::zero(); SIZE]
    }
}

impl<const SIZE: usize, U: Unit> BufferTryResize for [U; SIZE] {
    fn try_resize(&mut self, size: usize) -> Result<(), BufferOverflow> {
        if size > self.len() {
            Err(BufferOverflow)
        } else {
            Ok(())
        }
    }
}

impl<U: Unit> BufferTryResize for &mut [U] {
    fn try_resize(&mut self, size: usize) -> Result<(), BufferOverflow> {
        if size > self.len() {
            Err(BufferOverflow)
        } else {
            Ok(())
        }
    }
}

#[cfg(any(feature = "std", test))]
impl<U: Unit> BufferResize for std::vec::Vec<U> {
    fn resize(&mut self, size: usize) {
        self.resize(size, U::zero());
    }
}

#[cfg(any(feature = "std", test))]
impl<U: Unit> BufferDefault for std::vec::Vec<U> {
    fn default() -> Self {
        Default::default()
    }
}

#[cfg(any(feature = "std", test))]
impl<U: Unit> BufferResize for &mut std::vec::Vec<U> {
    fn resize(&mut self, size: usize) {
        std::vec::Vec::resize(*self, size, U::zero());
    }
}

//
// conversion
//

impl<const SIZE: usize, U: Unit> TryCopyFrom<&[U]> for [U; SIZE] {
    fn try_copy_from(value: &[U]) -> Result<Self, crate::error::BufferOverflow> {
        if value.len() > SIZE {
            return Err(crate::error::BufferOverflow);
        }
        let mut buffer = [U::zero(); SIZE];
        buffer[..value.len()].copy_from_slice(value);
        Ok(buffer)
    }
}

impl<const SIZE: usize, U: Unit> TryCopyFrom<&mut [U]> for [U; SIZE] {
    fn try_copy_from(value: &mut [U]) -> Result<Self, crate::error::BufferOverflow> {
        if value.len() > SIZE {
            return Err(crate::error::BufferOverflow);
        }
        let mut buffer = [U::zero(); SIZE];
        buffer[..value.len()].copy_from_slice(value);
        Ok(buffer)
    }
}

#[cfg(any(feature = "std", test))]
impl<const SIZE: usize, U: Unit> TryCopyFrom<std::vec::Vec<U>> for [U; SIZE] {
    fn try_copy_from(value: std::vec::Vec<U>) -> Result<Self, crate::error::BufferOverflow> {
        if value.len() > SIZE {
            return Err(crate::error::BufferOverflow);
        }
        let mut buffer = [U::zero(); SIZE];
        buffer[..value.len()].copy_from_slice(&value[..]);
        Ok(buffer)
    }
}

impl<'a, U: Unit> CopyFrom<&'a mut [U]> for &'a [U] {
    fn copy_from(value: &'a mut [U]) -> Self {
        value
    }
}

#[cfg(any(feature = "std", test))]
impl<U: Unit, const SIZE: usize> CopyFrom<[U; SIZE]> for std::vec::Vec<U> {
    fn copy_from(value: [U; SIZE]) -> Self {
        value.to_vec()
    }
}

#[cfg(any(feature = "std", test))]
impl<U: Unit> CopyFrom<&[U]> for std::vec::Vec<U> {
    fn copy_from(value: &[U]) -> Self {
        value.to_vec()
    }
}

#[cfg(any(feature = "std", test))]
impl<U: Unit> CopyFrom<&mut [U]> for std::vec::Vec<U> {
    fn copy_from(value: &mut [U]) -> Self {
        value.to_vec()
    }
}

//
// chunked buffers
//

/// A read-only [Ump] buffer of separate slices of equal length: see the
/// [buffer module docs](crate::buffer).
impl Buffer for &[&[u32]] {
    type Unit = u32;
    fn chunk_count(&self) -> usize {
        self.len()
    }
    fn chunk(&self, index: usize) -> &[u32] {
        self[index]
    }
}

/// A mutable [Ump] buffer of separate slices of equal length: see the
/// [buffer module docs](crate::buffer).
impl Buffer for &mut [&mut [u32]] {
    type Unit = u32;
    fn chunk_count(&self) -> usize {
        self.len()
    }
    fn chunk(&self, index: usize) -> &[u32] {
        self[index]
    }
}

impl BufferMut for &mut [&mut [u32]] {
    fn chunk_mut(&mut self, index: usize) -> &mut [u32] {
        self[index]
    }
}

impl BufferTryResize for &mut [&mut [u32]] {
    fn try_resize(&mut self, size: usize) -> Result<(), BufferOverflow> {
        if size > crate::detail::units::len(self) {
            Err(BufferOverflow)
        } else {
            Ok(())
        }
    }
}

/// The words of a chunked buffer, copied into an array.
fn try_array_from_chunks<const SIZE: usize, B: Buffer<Unit = u32>>(
    buffer: &B,
) -> Result<[u32; SIZE], BufferOverflow> {
    let words = Words::new(buffer);
    if words.len() > SIZE {
        return Err(BufferOverflow);
    }
    let mut array = [0x0; SIZE];
    words.copy_to(&mut array);
    Ok(array)
}

impl<const SIZE: usize> TryCopyFrom<&[&[u32]]> for [u32; SIZE] {
    fn try_copy_from(value: &[&[u32]]) -> Result<Self, BufferOverflow> {
        try_array_from_chunks(&value)
    }
}

impl<const SIZE: usize> TryCopyFrom<&mut [&mut [u32]]> for [u32; SIZE] {
    fn try_copy_from(value: &mut [&mut [u32]]) -> Result<Self, BufferOverflow> {
        try_array_from_chunks(&value)
    }
}

#[cfg(any(feature = "std", test))]
impl CopyFrom<&[&[u32]]> for std::vec::Vec<u32> {
    fn copy_from(value: &[&[u32]]) -> Self {
        Words::new(&value).iter().collect()
    }
}

#[cfg(any(feature = "std", test))]
impl CopyFrom<&mut [&mut [u32]]> for std::vec::Vec<u32> {
    fn copy_from(value: &mut [&mut [u32]]) -> Self {
        Words::new(&value).iter().collect()
    }
}

//
// private
//

pub(crate) const UNIT_ID_U8: u8 = 0;
pub(crate) const UNIT_ID_U32: u8 = 1;

pub(crate) trait UnitPrivate: Copy {
    const UNIT_ID: u8;
    fn specialise_buffer_u8(buffer: &[Self]) -> &[u8];
    fn specialise_buffer_u8_mut(buffer: &mut [Self]) -> &mut [u8];

    fn specialise_buffer_u32(buffer: &[Self]) -> &[u32];
    fn specialise_buffer_u32_mut(buffer: &mut [Self]) -> &mut [u32];
}

impl UnitPrivate for u8 {
    const UNIT_ID: u8 = 0;
    fn specialise_buffer_u8(buffer: &[Self]) -> &[u8] {
        buffer
    }
    fn specialise_buffer_u8_mut(buffer: &mut [Self]) -> &mut [u8] {
        buffer
    }
    fn specialise_buffer_u32(_: &[Self]) -> &[u32] {
        unreachable!()
    }
    fn specialise_buffer_u32_mut(_: &mut [Self]) -> &mut [u32] {
        unreachable!()
    }
}

impl UnitPrivate for u32 {
    const UNIT_ID: u8 = 1;
    fn specialise_buffer_u8(_: &[Self]) -> &[u8] {
        unreachable!()
    }
    fn specialise_buffer_u8_mut(_: &mut [Self]) -> &mut [u8] {
        unreachable!()
    }
    fn specialise_buffer_u32(buffer: &[Self]) -> &[u32] {
        buffer
    }
    fn specialise_buffer_u32_mut(buffer: &mut [Self]) -> &mut [u32] {
        buffer
    }
}

/// The words of a UMP buffer, as a view across its chunks.
pub(crate) trait SpecialiseU32<B: Buffer> {
    fn specialise_u32(&self) -> Words<'_, B>;
    fn specialise_u32_mut(&mut self) -> WordsMut<'_, B>
    where
        B: BufferMut;
}

impl<B: Buffer> SpecialiseU32<B> for B {
    fn specialise_u32(&self) -> Words<'_, B> {
        Words::new(self)
    }
    fn specialise_u32_mut(&mut self) -> WordsMut<'_, B>
    where
        B: BufferMut,
    {
        WordsMut::new(self)
    }
}

/// The bytes of a byte buffer, which is always contiguous.
pub(crate) trait SpecialiseU8<B: Buffer> {
    fn specialise_u8(&self) -> &[u8];
    fn specialise_u8_mut(&mut self) -> &mut [u8]
    where
        B: BufferMut;
}

impl<B: Buffer> SpecialiseU8<B> for B {
    fn specialise_u8(&self) -> &[u8] {
        match (B::Unit::UNIT_ID, self.chunk_count()) {
            (UNIT_ID_U8, 0) => &[],
            (UNIT_ID_U8, 1) => <B::Unit as UnitPrivate>::specialise_buffer_u8(self.chunk(0)),
            (UNIT_ID_U8, count) => panic!("A byte buffer is one chunk, not {count}"),
            _ => unreachable!(),
        }
    }
    fn specialise_u8_mut(&mut self) -> &mut [u8]
    where
        B: BufferMut,
    {
        match (B::Unit::UNIT_ID, self.chunk_count()) {
            (UNIT_ID_U8, 0) => &mut [],
            (UNIT_ID_U8, 1) => {
                <B::Unit as UnitPrivate>::specialise_buffer_u8_mut(self.chunk_mut(0))
            }
            (UNIT_ID_U8, count) => panic!("A byte buffer is one chunk, not {count}"),
            _ => unreachable!(),
        }
    }
}
