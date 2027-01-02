//! Generic field properties, parameterised by the field's position.
//!
//! Each property reads and writes one field of a message at a bit range fixed by
//! its const parameters. Positions follow the MIDI 2.0 specification's diagrams
//! (M2-104-UM §2.1.1): `WORD` indexes the 32-bit words of a UMP, and `MSB`/`LSB`
//! are inclusive bit numbers within that word, 31 being the most significant.
//! Byte positions (`BYTE`, `BYTE_MSB`, `BYTE_LSB`) do the same for MIDI 1.0 byte
//! streams, 7 being a byte's most significant bit.
//!
//! The generated message code uses these for every field with a plain bitwise
//! encoding. Fields with algorithmic encodings (text, sysex payloads, …) use
//! hand-written properties instead.

use crate::{
    buffer::{
        Buffer, BufferMut, SpecialiseU32, SpecialiseU8, UnitPrivate, UNIT_ID_U32, UNIT_ID_U8,
    },
    detail::{
        property::{Property, ReadProperty, WriteProperty},
        words::{Words, WordsMut},
    },
    error::InvalidData,
    ux::{u14, u7},
};
use core::marker::PhantomData;

/// A value stored in a field as plain bits.
pub trait FieldValue: Sized + Default {
    /// The value encoded by `bits`, already shifted down to bit 0 and masked.
    fn from_bits(bits: u32) -> Self;
    /// The bits encoding the value, starting at bit 0.
    fn to_bits(self) -> u32;
}

/// A value stored in a field as one of a set of bit patterns.
///
/// Unlike [`FieldValue`], not every pattern need be valid.
pub trait FieldEnum: Sized {
    /// The value encoded by `bits`, or an error if `bits` encodes none.
    fn from_bits(bits: u32) -> Result<Self, InvalidData>;
    /// The bits encoding the value, starting at bit 0.
    fn to_bits(self) -> u32;
}

/// A tagged union: a tag field chooses how a separate payload field is read.
pub trait FieldUnion: Sized + Default {
    /// The value encoded by the `tag` and `payload` bits.
    fn from_parts(tag: u32, payload: u32) -> Result<Self, InvalidData>;
    /// The tag and payload bits encoding the value.
    fn to_parts(self) -> (u32, u32);
}

impl FieldValue for bool {
    fn from_bits(bits: u32) -> Self {
        bits != 0
    }
    fn to_bits(self) -> u32 {
        u32::from(self)
    }
}

macro_rules! primitive_field_value {
    ($($ty:ty),*) => {$(
        impl FieldValue for $ty {
            fn from_bits(bits: u32) -> Self {
                // NOTE: callers mask `bits` to the field's width first.
                bits as $ty
            }
            fn to_bits(self) -> u32 {
                u32::from(self)
            }
        }
    )*};
}

primitive_field_value!(u8, u16, u32);

macro_rules! ux_field_value {
    ($($ty:ident: $primitive:ty),*) => {$(
        impl FieldValue for crate::ux::$ty {
            fn from_bits(bits: u32) -> Self {
                // NOTE: masks to the type, so a field wider than the type reads
                // its low bits rather than panicking.
                let max = u32::from(crate::ux::$ty::MAX);
                crate::ux::$ty::new((bits & max) as $primitive)
            }
            fn to_bits(self) -> u32 {
                u32::from(self)
            }
        }
    )*};
}

ux_field_value!(u2: u8, u3: u8, u4: u8, u5: u8, u6: u8, u7: u8, u14: u16, u20: u32, u28: u32);

/// A mask of `MSB - LSB + 1` ones, starting at bit 0.
const fn width_mask(msb: u32, lsb: u32) -> u32 {
    u32::MAX >> (31 - (msb - lsb))
}

/// The bits `msb..=lsb` of `word`, shifted down to bit 0.
fn read_bits(word: u32, msb: u32, lsb: u32) -> u32 {
    (word >> lsb) & width_mask(msb, lsb)
}

/// `word` with bits `msb..=lsb` replaced by the low bits of `bits`.
fn write_bits(word: &mut u32, msb: u32, lsb: u32, bits: u32) {
    let mask = width_mask(msb, lsb) << lsb;
    *word = (*word & !mask) | ((bits << lsb) & mask);
}

/// The bits `msb..=lsb` of `byte`, shifted down to bit 0.
fn read_byte_bits(byte: u8, msb: u32, lsb: u32) -> u32 {
    read_bits(u32::from(byte), msb, lsb)
}

/// `byte` with bits `msb..=lsb` replaced by the low bits of `bits`.
fn write_byte_bits(byte: &mut u8, msb: u32, lsb: u32, bits: u32) {
    let mut word = u32::from(*byte);
    write_bits(&mut word, msb, lsb, bits);
    // NOTE: only bits 7..=0 can be set, as `msb` is at most 7 for bytes.
    *byte = word as u8;
}

/// The words of a UMP buffer, or `None` for a byte buffer.
fn ump_words<B: Buffer>(buffer: &B) -> Option<Words<'_, B>> {
    (<B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U32).then(|| buffer.specialise_u32())
}

/// The words of a UMP buffer, or `None` for a byte buffer.
fn ump_words_mut<B: Buffer + BufferMut>(buffer: &mut B) -> Option<WordsMut<'_, B>> {
    if <B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U32 {
        Some(buffer.specialise_u32_mut())
    } else {
        None
    }
}

/// The bytes of a MIDI 1.0 byte buffer, or `None` for a UMP buffer.
fn bytes<B: Buffer>(buffer: &B) -> Option<&[u8]> {
    (<B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U8).then(|| buffer.specialise_u8())
}

/// The bytes of a MIDI 1.0 byte buffer, or `None` for a UMP buffer.
fn bytes_mut<B: Buffer + BufferMut>(buffer: &mut B) -> Option<&mut [u8]> {
    if <B::Unit as UnitPrivate>::UNIT_ID == UNIT_ID_U8 {
        Some(buffer.specialise_u8_mut())
    } else {
        None
    }
}

/// A field present only in the UMP form of a message.
///
/// In a byte buffer it reads as the default value and writes are ignored.
pub struct UmpBits<T, const WORD: usize, const MSB: u32, const LSB: u32>(PhantomData<T>);

impl<T: FieldValue, B: Buffer, const WORD: usize, const MSB: u32, const LSB: u32> Property<B>
    for UmpBits<T, WORD, MSB, LSB>
{
    type Type = T;
}

impl<'a, T: FieldValue, B: Buffer, const WORD: usize, const MSB: u32, const LSB: u32>
    ReadProperty<'a, B> for UmpBits<T, WORD, MSB, LSB>
{
    fn read(buffer: &'a B) -> T {
        ump_words(buffer).map_or_else(T::default, |words| {
            T::from_bits(read_bits(words.get(WORD), MSB, LSB))
        })
    }
    fn validate(_buffer: &B) -> Result<(), InvalidData> {
        Ok(())
    }
}

impl<T: FieldValue, B: Buffer + BufferMut, const WORD: usize, const MSB: u32, const LSB: u32>
    WriteProperty<B> for UmpBits<T, WORD, MSB, LSB>
{
    fn write(buffer: &mut B, v: T) {
        if let Some(mut words) = ump_words_mut(buffer) {
            write_bits(words.get_mut(WORD), MSB, LSB, v.to_bits());
        }
    }
    fn validate(_v: &T) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> T {
        T::default()
    }
}

/// A field present in both the UMP and the MIDI 1.0 byte form of a message.
pub struct HybridBits<
    T,
    const WORD: usize,
    const MSB: u32,
    const LSB: u32,
    const BYTE: usize,
    const BYTE_MSB: u32,
    const BYTE_LSB: u32,
>(PhantomData<T>);

impl<
        T: FieldValue,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const BYTE: usize,
        const BYTE_MSB: u32,
        const BYTE_LSB: u32,
    > Property<B> for HybridBits<T, WORD, MSB, LSB, BYTE, BYTE_MSB, BYTE_LSB>
{
    type Type = T;
}

impl<
        'a,
        T: FieldValue,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const BYTE: usize,
        const BYTE_MSB: u32,
        const BYTE_LSB: u32,
    > ReadProperty<'a, B> for HybridBits<T, WORD, MSB, LSB, BYTE, BYTE_MSB, BYTE_LSB>
{
    fn read(buffer: &'a B) -> T {
        if let Some(words) = ump_words(buffer) {
            return T::from_bits(read_bits(words.get(WORD), MSB, LSB));
        }
        let bytes = bytes(buffer).expect("A buffer holds either words or bytes");
        T::from_bits(read_byte_bits(bytes[BYTE], BYTE_MSB, BYTE_LSB))
    }
    fn validate(_buffer: &B) -> Result<(), InvalidData> {
        Ok(())
    }
}

impl<
        T: FieldValue,
        B: Buffer + BufferMut,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const BYTE: usize,
        const BYTE_MSB: u32,
        const BYTE_LSB: u32,
    > WriteProperty<B> for HybridBits<T, WORD, MSB, LSB, BYTE, BYTE_MSB, BYTE_LSB>
{
    fn write(buffer: &mut B, v: T) {
        let bits = v.to_bits();
        if let Some(mut words) = ump_words_mut(buffer) {
            write_bits(words.get_mut(WORD), MSB, LSB, bits);
        } else if let Some(bytes) = bytes_mut(buffer) {
            write_byte_bits(&mut bytes[BYTE], BYTE_MSB, BYTE_LSB, bits);
        }
    }
    fn validate(_v: &T) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> T {
        T::default()
    }
}

/// A 14-bit value split into two 7-bit parts of one UMP word, least significant
/// part first. Each part occupies bits `LSB + 6..=LSB` of the word.
pub struct UmpU14<const WORD: usize, const LOW_LSB: u32, const HIGH_LSB: u32>;

/// The 14-bit value made of a low and a high 7-bit part.
fn u14_from_parts(low: u32, high: u32) -> u14 {
    // NOTE: both parts are masked to 7 bits, so the value fits in 14.
    u14::new(((high << 7) | low) as u16)
}

/// The low and high 7-bit parts of a 14-bit value.
fn u14_to_parts(v: u14) -> (u32, u32) {
    let v = u32::from(v);
    (v & 0x7F, v >> 7)
}

impl<B: Buffer, const WORD: usize, const LOW_LSB: u32, const HIGH_LSB: u32> Property<B>
    for UmpU14<WORD, LOW_LSB, HIGH_LSB>
{
    type Type = u14;
}

impl<'a, B: Buffer, const WORD: usize, const LOW_LSB: u32, const HIGH_LSB: u32> ReadProperty<'a, B>
    for UmpU14<WORD, LOW_LSB, HIGH_LSB>
{
    fn read(buffer: &'a B) -> u14 {
        ump_words(buffer).map_or_else(u14::default, |words| {
            let word = words.get(WORD);
            u14_from_parts(
                read_bits(word, LOW_LSB + 6, LOW_LSB),
                read_bits(word, HIGH_LSB + 6, HIGH_LSB),
            )
        })
    }
    fn validate(_buffer: &B) -> Result<(), InvalidData> {
        Ok(())
    }
}

impl<B: Buffer + BufferMut, const WORD: usize, const LOW_LSB: u32, const HIGH_LSB: u32>
    WriteProperty<B> for UmpU14<WORD, LOW_LSB, HIGH_LSB>
{
    fn write(buffer: &mut B, v: u14) {
        if let Some(mut words) = ump_words_mut(buffer) {
            let (low, high) = u14_to_parts(v);
            write_bits(words.get_mut(WORD), LOW_LSB + 6, LOW_LSB, low);
            write_bits(words.get_mut(WORD), HIGH_LSB + 6, HIGH_LSB, high);
        }
    }
    fn validate(_v: &u14) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> u14 {
        u14::default()
    }
}

/// A 14-bit value split into two 7-bit parts, in both the UMP form (as
/// [`UmpU14`]) and the MIDI 1.0 byte form, where each part is the low 7 bits of
/// its own byte.
pub struct HybridU14<
    const WORD: usize,
    const LOW_LSB: u32,
    const HIGH_LSB: u32,
    const LOW_BYTE: usize,
    const HIGH_BYTE: usize,
>;

impl<
        B: Buffer,
        const WORD: usize,
        const LOW_LSB: u32,
        const HIGH_LSB: u32,
        const LOW_BYTE: usize,
        const HIGH_BYTE: usize,
    > Property<B> for HybridU14<WORD, LOW_LSB, HIGH_LSB, LOW_BYTE, HIGH_BYTE>
{
    type Type = u14;
}

impl<
        'a,
        B: Buffer,
        const WORD: usize,
        const LOW_LSB: u32,
        const HIGH_LSB: u32,
        const LOW_BYTE: usize,
        const HIGH_BYTE: usize,
    > ReadProperty<'a, B> for HybridU14<WORD, LOW_LSB, HIGH_LSB, LOW_BYTE, HIGH_BYTE>
{
    fn read(buffer: &'a B) -> u14 {
        if ump_words(buffer).is_some() {
            return <UmpU14<WORD, LOW_LSB, HIGH_LSB> as ReadProperty<B>>::read(buffer);
        }
        let bytes = bytes(buffer).expect("A buffer holds either words or bytes");
        u14_from_parts(
            read_byte_bits(bytes[LOW_BYTE], 6, 0),
            read_byte_bits(bytes[HIGH_BYTE], 6, 0),
        )
    }
    fn validate(_buffer: &B) -> Result<(), InvalidData> {
        Ok(())
    }
}

impl<
        B: Buffer + BufferMut,
        const WORD: usize,
        const LOW_LSB: u32,
        const HIGH_LSB: u32,
        const LOW_BYTE: usize,
        const HIGH_BYTE: usize,
    > WriteProperty<B> for HybridU14<WORD, LOW_LSB, HIGH_LSB, LOW_BYTE, HIGH_BYTE>
{
    fn write(buffer: &mut B, v: u14) {
        <UmpU14<WORD, LOW_LSB, HIGH_LSB> as WriteProperty<B>>::write(buffer, v);
        if let Some(bytes) = bytes_mut(buffer) {
            let (low, high) = u14_to_parts(v);
            write_byte_bits(&mut bytes[LOW_BYTE], 6, 0, low);
            write_byte_bits(&mut bytes[HIGH_BYTE], 6, 0, high);
        }
    }
    fn validate(_v: &u14) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> u14 {
        u14::default()
    }
}

/// `N` 7-bit values in consecutive bytes of one UMP word, starting at byte
/// `FIRST_BYTE` (0 being the most significant). Each value is the low 7 bits of
/// its byte.
pub struct UmpSeptets<const N: usize, const WORD: usize, const FIRST_BYTE: u32>;

/// The least significant bit of byte `index` of a word, 0 being the most
/// significant byte.
const fn byte_lsb(index: u32) -> u32 {
    (3 - index) * 8
}

impl<B: Buffer, const N: usize, const WORD: usize, const FIRST_BYTE: u32> Property<B>
    for UmpSeptets<N, WORD, FIRST_BYTE>
{
    type Type = [u7; N];
}

impl<'a, B: Buffer, const N: usize, const WORD: usize, const FIRST_BYTE: u32> ReadProperty<'a, B>
    for UmpSeptets<N, WORD, FIRST_BYTE>
{
    fn read(buffer: &'a B) -> [u7; N] {
        let mut septets = [u7::default(); N];
        if let Some(words) = ump_words(buffer) {
            for (i, septet) in (0_u32..).zip(septets.iter_mut()) {
                let lsb = byte_lsb(FIRST_BYTE + i);
                *septet = u7::from_bits(read_bits(words.get(WORD), lsb + 6, lsb));
            }
        }
        septets
    }
    fn validate(_buffer: &B) -> Result<(), InvalidData> {
        Ok(())
    }
}

impl<B: Buffer + BufferMut, const N: usize, const WORD: usize, const FIRST_BYTE: u32>
    WriteProperty<B> for UmpSeptets<N, WORD, FIRST_BYTE>
{
    fn write(buffer: &mut B, v: [u7; N]) {
        if let Some(mut words) = ump_words_mut(buffer) {
            for (i, septet) in (0_u32..).zip(v) {
                let lsb = byte_lsb(FIRST_BYTE + i);
                write_bits(words.get_mut(WORD), lsb + 6, lsb, septet.to_bits());
            }
        }
    }
    fn validate(_v: &[u7; N]) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> [u7; N] {
        [u7::default(); N]
    }
}

/// An enumerated field of the UMP form of a message.
///
/// Reading checks the bits encode a value of `E`; in a byte buffer it reads as
/// the default value and writes are ignored.
pub struct UmpEnum<E, const WORD: usize, const MSB: u32, const LSB: u32>(PhantomData<E>);

impl<E: FieldEnum + Default, B: Buffer, const WORD: usize, const MSB: u32, const LSB: u32>
    Property<B> for UmpEnum<E, WORD, MSB, LSB>
{
    type Type = E;
}

impl<'a, E: FieldEnum + Default, B: Buffer, const WORD: usize, const MSB: u32, const LSB: u32>
    ReadProperty<'a, B> for UmpEnum<E, WORD, MSB, LSB>
{
    fn read(buffer: &'a B) -> E {
        // NOTE: validated buffers always decode. Anything else reads as the
        // default rather than panicking.
        ump_words(buffer)
            .and_then(|words| E::from_bits(read_bits(words.get(WORD), MSB, LSB)).ok())
            .unwrap_or_default()
    }
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        match ump_words(buffer) {
            Some(words) => E::from_bits(read_bits(words.get(WORD), MSB, LSB)).map(|_| ()),
            None => Ok(()),
        }
    }
}

impl<
        E: FieldEnum + Default,
        B: Buffer + BufferMut,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
    > WriteProperty<B> for UmpEnum<E, WORD, MSB, LSB>
{
    fn write(buffer: &mut B, v: E) {
        if let Some(mut words) = ump_words_mut(buffer) {
            write_bits(words.get_mut(WORD), MSB, LSB, v.to_bits());
        }
    }
    fn validate(_v: &E) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> E {
        E::default()
    }
}

/// A tagged union in the UMP form of a message: a tag field at
/// `TAG_WORD`/`TAG_MSB`/`TAG_LSB` chooses how the payload field at
/// `WORD`/`MSB`/`LSB` is read.
pub struct UmpUnion<
    U,
    const TAG_WORD: usize,
    const TAG_MSB: u32,
    const TAG_LSB: u32,
    const WORD: usize,
    const MSB: u32,
    const LSB: u32,
>(PhantomData<U>);

/// The tag and payload bits of a union field in `words`.
fn union_parts<B: Buffer>(
    words: Words<'_, B>,
    tag: (usize, u32, u32),
    payload: (usize, u32, u32),
) -> (u32, u32) {
    (
        read_bits(words.get(tag.0), tag.1, tag.2),
        read_bits(words.get(payload.0), payload.1, payload.2),
    )
}

impl<
        U: FieldUnion,
        B: Buffer,
        const TAG_WORD: usize,
        const TAG_MSB: u32,
        const TAG_LSB: u32,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
    > Property<B> for UmpUnion<U, TAG_WORD, TAG_MSB, TAG_LSB, WORD, MSB, LSB>
{
    type Type = U;
}

impl<
        'a,
        U: FieldUnion,
        B: Buffer,
        const TAG_WORD: usize,
        const TAG_MSB: u32,
        const TAG_LSB: u32,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
    > ReadProperty<'a, B> for UmpUnion<U, TAG_WORD, TAG_MSB, TAG_LSB, WORD, MSB, LSB>
{
    fn read(buffer: &'a B) -> U {
        // NOTE: validated buffers always decode. Anything else reads as the
        // default rather than panicking.
        ump_words(buffer)
            .and_then(|words| {
                let (tag, payload) =
                    union_parts(words, (TAG_WORD, TAG_MSB, TAG_LSB), (WORD, MSB, LSB));
                U::from_parts(tag, payload).ok()
            })
            .unwrap_or_default()
    }
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        let Some(words) = ump_words(buffer) else {
            return Ok(());
        };
        let (tag, payload) = union_parts(words, (TAG_WORD, TAG_MSB, TAG_LSB), (WORD, MSB, LSB));
        U::from_parts(tag, payload).map(|_| ())
    }
}

impl<
        U: FieldUnion,
        B: Buffer + BufferMut,
        const TAG_WORD: usize,
        const TAG_MSB: u32,
        const TAG_LSB: u32,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
    > WriteProperty<B> for UmpUnion<U, TAG_WORD, TAG_MSB, TAG_LSB, WORD, MSB, LSB>
{
    fn write(buffer: &mut B, v: U) {
        if let Some(mut words) = ump_words_mut(buffer) {
            let (tag, payload) = v.to_parts();
            write_bits(words.get_mut(TAG_WORD), TAG_MSB, TAG_LSB, tag);
            write_bits(words.get_mut(WORD), MSB, LSB, payload);
        }
    }
    fn validate(_v: &U) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> U {
        U::default()
    }
}

/// The error a [`Constant`] or [`HybridConstant`] field reports when it holds
/// the wrong value.
pub trait ConstantError {
    const MESSAGE: &'static str;
}

macro_rules! constant_errors {
    ($($name:ident: $message:literal),* $(,)?) => {$(
        pub struct $name;
        impl ConstantError for $name {
            const MESSAGE: &'static str = $message;
        }
    )*};
}

constant_errors!(
    MessageTypeError: "Incorrect ump message type",
    StatusError: "Incorrect message status",
    BankError: "Incorrect message bank",
    FormatError: "Incorrect message format",
    AddressError: "Incorrect address field",
);

/// A field of the UMP form of a message that always holds `VALUE`.
///
/// It has no value to read or write: `new` writes `VALUE`, and validation
/// checks it. In a byte buffer it is absent.
pub struct Constant<E, const WORD: usize, const MSB: u32, const LSB: u32, const VALUE: u32>(
    PhantomData<E>,
);

impl<
        E: ConstantError,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const VALUE: u32,
    > Property<B> for Constant<E, WORD, MSB, LSB, VALUE>
{
    type Type = ();
}

impl<
        'a,
        E: ConstantError,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const VALUE: u32,
    > ReadProperty<'a, B> for Constant<E, WORD, MSB, LSB, VALUE>
{
    fn read(_buffer: &'a B) {}
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        match ump_words(buffer) {
            Some(words) if read_bits(words.get(WORD), MSB, LSB) != VALUE => {
                Err(InvalidData(E::MESSAGE))
            }
            _ => Ok(()),
        }
    }
}

impl<
        E: ConstantError,
        B: Buffer + BufferMut,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const VALUE: u32,
    > WriteProperty<B> for Constant<E, WORD, MSB, LSB, VALUE>
{
    fn write(buffer: &mut B, _v: ()) {
        if let Some(mut words) = ump_words_mut(buffer) {
            write_bits(words.get_mut(WORD), MSB, LSB, VALUE);
        }
    }
    fn validate(_v: &()) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() {}
}

/// A field that always holds `VALUE`, in both the UMP and the MIDI 1.0 byte
/// form of a message.
pub struct HybridConstant<
    E,
    const WORD: usize,
    const MSB: u32,
    const LSB: u32,
    const BYTE: usize,
    const BYTE_MSB: u32,
    const BYTE_LSB: u32,
    const VALUE: u32,
>(PhantomData<E>);

impl<
        E: ConstantError,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const BYTE: usize,
        const BYTE_MSB: u32,
        const BYTE_LSB: u32,
        const VALUE: u32,
    > Property<B> for HybridConstant<E, WORD, MSB, LSB, BYTE, BYTE_MSB, BYTE_LSB, VALUE>
{
    type Type = ();
}

impl<
        'a,
        E: ConstantError,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const BYTE: usize,
        const BYTE_MSB: u32,
        const BYTE_LSB: u32,
        const VALUE: u32,
    > ReadProperty<'a, B> for HybridConstant<E, WORD, MSB, LSB, BYTE, BYTE_MSB, BYTE_LSB, VALUE>
{
    fn read(_buffer: &'a B) {}
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        let value = match (ump_words(buffer), bytes(buffer)) {
            (Some(words), _) => read_bits(words.get(WORD), MSB, LSB),
            (None, Some(bytes)) => read_byte_bits(bytes[BYTE], BYTE_MSB, BYTE_LSB),
            (None, None) => unreachable!("A buffer holds either words or bytes"),
        };
        if value == VALUE {
            Ok(())
        } else {
            Err(InvalidData(E::MESSAGE))
        }
    }
}

impl<
        E: ConstantError,
        B: Buffer + BufferMut,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const BYTE: usize,
        const BYTE_MSB: u32,
        const BYTE_LSB: u32,
        const VALUE: u32,
    > WriteProperty<B> for HybridConstant<E, WORD, MSB, LSB, BYTE, BYTE_MSB, BYTE_LSB, VALUE>
{
    fn write(buffer: &mut B, _v: ()) {
        if let Some(mut words) = ump_words_mut(buffer) {
            write_bits(words.get_mut(WORD), MSB, LSB, VALUE);
        } else if let Some(bytes) = bytes_mut(buffer) {
            write_byte_bits(&mut bytes[BYTE], BYTE_MSB, BYTE_LSB, VALUE);
        }
    }
    fn validate(_v: &()) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() {}
}

/// A field of the UMP form of a message whose value lies in `MIN..=MAX`.
pub struct UmpBitsRange<
    T,
    const WORD: usize,
    const MSB: u32,
    const LSB: u32,
    const MIN: u32,
    const MAX: u32,
>(PhantomData<T>);

impl<
        T: FieldValue,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const MIN: u32,
        const MAX: u32,
    > Property<B> for UmpBitsRange<T, WORD, MSB, LSB, MIN, MAX>
{
    type Type = T;
}

impl<
        'a,
        T: FieldValue,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const MIN: u32,
        const MAX: u32,
    > ReadProperty<'a, B> for UmpBitsRange<T, WORD, MSB, LSB, MIN, MAX>
{
    fn read(buffer: &'a B) -> T {
        <UmpBits<T, WORD, MSB, LSB> as ReadProperty<B>>::read(buffer)
    }
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        let Some(words) = ump_words(buffer) else {
            return Ok(());
        };
        if (MIN..=MAX).contains(&read_bits(words.get(WORD), MSB, LSB)) {
            Ok(())
        } else {
            Err(InvalidData("Field value out of range"))
        }
    }
}

impl<
        T: FieldValue,
        B: Buffer + BufferMut,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const MIN: u32,
        const MAX: u32,
    > WriteProperty<B> for UmpBitsRange<T, WORD, MSB, LSB, MIN, MAX>
{
    fn write(buffer: &mut B, v: T) {
        <UmpBits<T, WORD, MSB, LSB> as WriteProperty<B>>::write(buffer, v);
    }
    fn validate(_v: &T) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> T {
        T::default()
    }
}

/// An enumerated field of the UMP form of a message, absent when it holds
/// `ABSENT`.
pub struct UmpOptionalEnum<E, const WORD: usize, const MSB: u32, const LSB: u32, const ABSENT: u32>(
    PhantomData<E>,
);

impl<
        E: FieldEnum,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const ABSENT: u32,
    > Property<B> for UmpOptionalEnum<E, WORD, MSB, LSB, ABSENT>
{
    type Type = Option<E>;
}

impl<
        'a,
        E: FieldEnum,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const ABSENT: u32,
    > ReadProperty<'a, B> for UmpOptionalEnum<E, WORD, MSB, LSB, ABSENT>
{
    fn read(buffer: &'a B) -> Option<E> {
        let bits = read_bits(ump_words(buffer)?.get(WORD), MSB, LSB);
        if bits == ABSENT {
            return None;
        }
        E::from_bits(bits).ok()
    }
    fn validate(buffer: &B) -> Result<(), InvalidData> {
        let Some(words) = ump_words(buffer) else {
            return Ok(());
        };
        let bits = read_bits(words.get(WORD), MSB, LSB);
        if bits == ABSENT {
            return Ok(());
        }
        E::from_bits(bits).map(|_| ())
    }
}

impl<
        E: FieldEnum,
        B: Buffer + BufferMut,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const ABSENT: u32,
    > WriteProperty<B> for UmpOptionalEnum<E, WORD, MSB, LSB, ABSENT>
{
    fn write(buffer: &mut B, v: Option<E>) {
        if let Some(mut words) = ump_words_mut(buffer) {
            let bits = v.map_or(ABSENT, E::to_bits);
            write_bits(words.get_mut(WORD), MSB, LSB, bits);
        }
    }
    fn validate(_v: &Option<E>) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Option<E> {
        None
    }
}

/// A field of the UMP form of a message, present only when a selector field at
/// `SELECTOR_WORD`/`SELECTOR_MSB`/`SELECTOR_LSB` holds `PRESENT`.
///
/// Writing no value sets the selector to `ABSENT` and the field to zero.
pub struct UmpOptionalBits<
    T,
    const WORD: usize,
    const MSB: u32,
    const LSB: u32,
    const SELECTOR_WORD: usize,
    const SELECTOR_MSB: u32,
    const SELECTOR_LSB: u32,
    const PRESENT: u32,
    const ABSENT: u32,
>(PhantomData<T>);

impl<
        T: FieldValue,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const SELECTOR_WORD: usize,
        const SELECTOR_MSB: u32,
        const SELECTOR_LSB: u32,
        const PRESENT: u32,
        const ABSENT: u32,
    > Property<B>
    for UmpOptionalBits<
        T,
        WORD,
        MSB,
        LSB,
        SELECTOR_WORD,
        SELECTOR_MSB,
        SELECTOR_LSB,
        PRESENT,
        ABSENT,
    >
{
    type Type = Option<T>;
}

impl<
        'a,
        T: FieldValue,
        B: Buffer,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const SELECTOR_WORD: usize,
        const SELECTOR_MSB: u32,
        const SELECTOR_LSB: u32,
        const PRESENT: u32,
        const ABSENT: u32,
    > ReadProperty<'a, B>
    for UmpOptionalBits<
        T,
        WORD,
        MSB,
        LSB,
        SELECTOR_WORD,
        SELECTOR_MSB,
        SELECTOR_LSB,
        PRESENT,
        ABSENT,
    >
{
    fn read(buffer: &'a B) -> Option<T> {
        let words = ump_words(buffer)?;
        let selector = read_bits(words.get(SELECTOR_WORD), SELECTOR_MSB, SELECTOR_LSB);
        (selector == PRESENT).then(|| T::from_bits(read_bits(words.get(WORD), MSB, LSB)))
    }
    fn validate(_buffer: &B) -> Result<(), InvalidData> {
        Ok(())
    }
}

impl<
        T: FieldValue,
        B: Buffer + BufferMut,
        const WORD: usize,
        const MSB: u32,
        const LSB: u32,
        const SELECTOR_WORD: usize,
        const SELECTOR_MSB: u32,
        const SELECTOR_LSB: u32,
        const PRESENT: u32,
        const ABSENT: u32,
    > WriteProperty<B>
    for UmpOptionalBits<
        T,
        WORD,
        MSB,
        LSB,
        SELECTOR_WORD,
        SELECTOR_MSB,
        SELECTOR_LSB,
        PRESENT,
        ABSENT,
    >
{
    fn write(buffer: &mut B, v: Option<T>) {
        let Some(mut words) = ump_words_mut(buffer) else {
            return;
        };
        let (selector, bits) = match v {
            Some(v) => (PRESENT, v.to_bits()),
            None => (ABSENT, 0),
        };
        write_bits(
            words.get_mut(SELECTOR_WORD),
            SELECTOR_MSB,
            SELECTOR_LSB,
            selector,
        );
        write_bits(words.get_mut(WORD), MSB, LSB, bits);
    }
    fn validate(_v: &Option<T>) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Option<T> {
        None
    }
}

/// A 14-bit value as in [`UmpU14`], present only when a selector field holds
/// `PRESENT`, as in [`UmpOptionalBits`].
pub struct UmpOptionalU14<
    const WORD: usize,
    const LOW_LSB: u32,
    const HIGH_LSB: u32,
    const SELECTOR_WORD: usize,
    const SELECTOR_MSB: u32,
    const SELECTOR_LSB: u32,
    const PRESENT: u32,
    const ABSENT: u32,
>;

impl<
        B: Buffer,
        const WORD: usize,
        const LOW_LSB: u32,
        const HIGH_LSB: u32,
        const SELECTOR_WORD: usize,
        const SELECTOR_MSB: u32,
        const SELECTOR_LSB: u32,
        const PRESENT: u32,
        const ABSENT: u32,
    > Property<B>
    for UmpOptionalU14<
        WORD,
        LOW_LSB,
        HIGH_LSB,
        SELECTOR_WORD,
        SELECTOR_MSB,
        SELECTOR_LSB,
        PRESENT,
        ABSENT,
    >
{
    type Type = Option<u14>;
}

impl<
        'a,
        B: Buffer,
        const WORD: usize,
        const LOW_LSB: u32,
        const HIGH_LSB: u32,
        const SELECTOR_WORD: usize,
        const SELECTOR_MSB: u32,
        const SELECTOR_LSB: u32,
        const PRESENT: u32,
        const ABSENT: u32,
    > ReadProperty<'a, B>
    for UmpOptionalU14<
        WORD,
        LOW_LSB,
        HIGH_LSB,
        SELECTOR_WORD,
        SELECTOR_MSB,
        SELECTOR_LSB,
        PRESENT,
        ABSENT,
    >
{
    fn read(buffer: &'a B) -> Option<u14> {
        let words = ump_words(buffer)?;
        let selector = read_bits(words.get(SELECTOR_WORD), SELECTOR_MSB, SELECTOR_LSB);
        (selector == PRESENT)
            .then(|| <UmpU14<WORD, LOW_LSB, HIGH_LSB> as ReadProperty<B>>::read(buffer))
    }
    fn validate(_buffer: &B) -> Result<(), InvalidData> {
        Ok(())
    }
}

impl<
        B: Buffer + BufferMut,
        const WORD: usize,
        const LOW_LSB: u32,
        const HIGH_LSB: u32,
        const SELECTOR_WORD: usize,
        const SELECTOR_MSB: u32,
        const SELECTOR_LSB: u32,
        const PRESENT: u32,
        const ABSENT: u32,
    > WriteProperty<B>
    for UmpOptionalU14<
        WORD,
        LOW_LSB,
        HIGH_LSB,
        SELECTOR_WORD,
        SELECTOR_MSB,
        SELECTOR_LSB,
        PRESENT,
        ABSENT,
    >
{
    fn write(buffer: &mut B, v: Option<u14>) {
        let selector = if v.is_some() { PRESENT } else { ABSENT };
        <UmpU14<WORD, LOW_LSB, HIGH_LSB> as WriteProperty<B>>::write(buffer, v.unwrap_or_default());
        if let Some(mut words) = ump_words_mut(buffer) {
            write_bits(
                words.get_mut(SELECTOR_WORD),
                SELECTOR_MSB,
                SELECTOR_LSB,
                selector,
            );
        }
    }
    fn validate(_v: &Option<u14>) -> Result<(), InvalidData> {
        Ok(())
    }
    fn default() -> Option<u14> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ux::u4;
    use pretty_assertions::assert_eq;

    #[test]
    fn constant_writes_and_validates() {
        type MessageType = Constant<MessageTypeError, 0, 31, 28, 0x4>;
        let mut buffer = [0x0_u32];
        <MessageType as WriteProperty<[u32; 1]>>::write(&mut buffer, ());
        assert_eq!(buffer, [0x4000_0000]);
        assert_eq!(
            <MessageType as ReadProperty<[u32; 1]>>::validate(&buffer),
            Ok(())
        );
        assert_eq!(
            <MessageType as ReadProperty<[u32; 1]>>::validate(&[0x2000_0000]),
            Err(InvalidData("Incorrect ump message type")),
        );
    }

    #[test]
    fn constant_is_absent_from_bytes() {
        type MessageType = Constant<MessageTypeError, 0, 31, 28, 0x2>;
        assert_eq!(
            <MessageType as ReadProperty<[u8; 3]>>::validate(&[0x90, 0x0, 0x0]),
            Ok(())
        );
    }

    #[test]
    fn hybrid_constant_checks_bytes() {
        type Status = HybridConstant<StatusError, 0, 23, 20, 0, 7, 4, 0b1001>;
        assert_eq!(
            <Status as ReadProperty<[u8; 3]>>::validate(&[0x93, 0x0, 0x0]),
            Ok(())
        );
        assert_eq!(
            <Status as ReadProperty<[u8; 3]>>::validate(&[0x83, 0x0, 0x0]),
            Err(InvalidData("Incorrect message status")),
        );
    }

    #[test]
    fn range_rejects_values_above_max() {
        type FirstGroup = UmpBitsRange<u4, 0, 31, 24, 0, 15>;
        assert_eq!(
            <FirstGroup as ReadProperty<[u32; 1]>>::validate(&[0x0F00_0000]),
            Ok(())
        );
        assert!(<FirstGroup as ReadProperty<[u32; 1]>>::validate(&[0x1000_0000]).is_err());
    }

    #[test]
    fn optional_enum_reads_absent_as_none() {
        type Field = UmpOptionalEnum<Parity, 0, 3, 2, 0b11>;
        assert_eq!(<Field as ReadProperty<[u32; 1]>>::read(&[0b1100]), None);
        assert_eq!(
            <Field as ReadProperty<[u32; 1]>>::read(&[0b0100]),
            Some(Parity::Odd)
        );
    }

    #[test]
    fn optional_bits_write_none_clears_the_value() {
        type Channel = UmpOptionalBits<u4, 0, 19, 16, 0, 21, 20, 0, 1>;
        let mut buffer = [0x000F_0000_u32];
        <Channel as WriteProperty<[u32; 1]>>::write(&mut buffer, None);
        assert_eq!(buffer, [0x0010_0000]);
        assert_eq!(<Channel as ReadProperty<[u32; 1]>>::read(&buffer), None);
    }

    #[test]
    fn optional_bits_write_some_sets_the_selector() {
        type Channel = UmpOptionalBits<u4, 0, 19, 16, 0, 21, 20, 0, 1>;
        let mut buffer = [0x0010_0000_u32];
        <Channel as WriteProperty<[u32; 1]>>::write(&mut buffer, Some(u4::new(0x5)));
        assert_eq!(buffer, [0x0005_0000]);
        assert_eq!(
            <Channel as ReadProperty<[u32; 1]>>::read(&buffer),
            Some(u4::new(0x5))
        );
    }

    #[test]
    fn optional_u14_round_trip() {
        type Bank = UmpOptionalU14<1, 0, 8, 0, 0, 0, 1, 0>;
        let mut buffer = [0x0_u32, 0x0];
        <Bank as WriteProperty<[u32; 2]>>::write(&mut buffer, Some(u14::new(0x3F80)));
        assert_eq!(buffer, [0x1, 0x0000_7F00]);
        assert_eq!(
            <Bank as ReadProperty<[u32; 2]>>::read(&buffer),
            Some(u14::new(0x3F80))
        );
        <Bank as WriteProperty<[u32; 2]>>::write(&mut buffer, None);
        assert_eq!(buffer, [0x0, 0x0]);
    }

    #[test]
    fn width_mask_covers_the_field() {
        assert_eq!(width_mask(31, 0), u32::MAX);
        assert_eq!(width_mask(14, 8), 0x7F);
        assert_eq!(width_mask(0, 0), 0x1);
    }

    #[test]
    fn write_bits_leaves_other_bits() {
        let mut word = 0xFFFF_FFFF;
        write_bits(&mut word, 14, 8, 0x0);
        assert_eq!(word, 0xFFFF_80FF);
    }

    #[test]
    fn write_bits_truncates_to_the_field() {
        let mut word = 0x0;
        write_bits(&mut word, 3, 0, 0xFF);
        assert_eq!(word, 0xF);
    }

    #[test]
    fn ump_bits_round_trip() {
        type Note = UmpBits<u7, 0, 14, 8>;
        let mut buffer = [0x4090_0000_u32, 0x0];
        <Note as WriteProperty<[u32; 2]>>::write(&mut buffer, u7::new(0x5E));
        assert_eq!(buffer, [0x4090_5E00, 0x0]);
        assert_eq!(
            <Note as ReadProperty<[u32; 2]>>::read(&buffer),
            u7::new(0x5E)
        );
    }

    #[test]
    fn ump_bits_read_default_from_bytes() {
        type Group = UmpBits<u4, 0, 27, 24>;
        let buffer = [0xFF_u8, 0xFF, 0xFF];
        assert_eq!(
            <Group as ReadProperty<[u8; 3]>>::read(&buffer),
            u4::new(0x0)
        );
    }

    #[test]
    fn hybrid_bits_write_bytes() {
        type Velocity = HybridBits<u7, 0, 6, 0, 2, 6, 0>;
        let mut buffer = [0x90_u8, 0x40, 0x0];
        <Velocity as WriteProperty<[u8; 3]>>::write(&mut buffer, u7::new(0x7F));
        assert_eq!(buffer, [0x90, 0x40, 0x7F]);
    }

    #[test]
    fn hybrid_u14_is_lsb_first() {
        type Bend = HybridU14<0, 8, 0, 1, 2>;
        let mut words = [0x20E0_0000_u32];
        <Bend as WriteProperty<[u32; 1]>>::write(&mut words, u14::new(0x3F81));
        assert_eq!(words, [0x20E0_017F]);
        let mut bytes = [0xE0_u8, 0x0, 0x0];
        <Bend as WriteProperty<[u8; 3]>>::write(&mut bytes, u14::new(0x3F81));
        assert_eq!(bytes, [0xE0, 0x01, 0x7F]);
        assert_eq!(
            <Bend as ReadProperty<[u8; 3]>>::read(&bytes),
            u14::new(0x3F81)
        );
    }

    #[test]
    fn ump_septets_fill_consecutive_bytes() {
        type Manufacturer = UmpSeptets<3, 1, 1>;
        let mut buffer = [0x0_u32, 0x0];
        let value = [u7::new(0x1), u7::new(0x2), u7::new(0x3)];
        <Manufacturer as WriteProperty<[u32; 2]>>::write(&mut buffer, value);
        assert_eq!(buffer, [0x0, 0x0001_0203]);
        assert_eq!(
            <Manufacturer as ReadProperty<[u32; 2]>>::read(&buffer),
            value
        );
    }

    #[derive(Debug, Default, PartialEq)]
    enum Parity {
        #[default]
        Even,
        Odd,
    }

    impl FieldEnum for Parity {
        fn from_bits(bits: u32) -> Result<Self, InvalidData> {
            match bits {
                0 => Ok(Parity::Even),
                1 => Ok(Parity::Odd),
                _ => Err(InvalidData("Not a parity")),
            }
        }
        fn to_bits(self) -> u32 {
            match self {
                Parity::Even => 0,
                Parity::Odd => 1,
            }
        }
    }

    #[test]
    fn ump_enum_validates() {
        type Field = UmpEnum<Parity, 0, 1, 0>;
        assert_eq!(<Field as ReadProperty<[u32; 1]>>::validate(&[0x1]), Ok(()));
        assert!(<Field as ReadProperty<[u32; 1]>>::validate(&[0x2]).is_err());
    }

    #[test]
    fn ump_enum_reads_invalid_bits_as_default() {
        type Field = UmpEnum<Parity, 0, 1, 0>;
        assert_eq!(
            <Field as ReadProperty<[u32; 1]>>::read(&[0x2]),
            Parity::Even
        );
    }

    #[derive(Debug, Default, PartialEq)]
    struct Tagged(u32, u32);

    impl FieldUnion for Tagged {
        fn from_parts(tag: u32, payload: u32) -> Result<Self, InvalidData> {
            Ok(Tagged(tag, payload))
        }
        fn to_parts(self) -> (u32, u32) {
            (self.0, self.1)
        }
    }

    #[test]
    fn ump_union_writes_tag_and_payload() {
        type Field = UmpUnion<Tagged, 0, 7, 0, 1, 15, 0>;
        let mut buffer = [0x0_u32, 0x0];
        <Field as WriteProperty<[u32; 2]>>::write(&mut buffer, Tagged(0x3, 0xABCD));
        assert_eq!(buffer, [0x3, 0xABCD]);
        assert_eq!(
            <Field as ReadProperty<[u32; 2]>>::read(&buffer),
            Tagged(0x3, 0xABCD)
        );
    }
}
