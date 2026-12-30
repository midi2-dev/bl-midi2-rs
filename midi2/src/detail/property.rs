pub trait Property<B: crate::buffer::Buffer> {
    type Type;
}

pub trait ReadProperty<'a, B: crate::buffer::Buffer>: Property<B> {
    fn read(buffer: &'a B) -> Self::Type;
    // validate that the data in the buffer represents a valid instance of the property
    fn validate(buffer: &B) -> Result<(), crate::error::InvalidData>;
}

pub trait WriteProperty<B: crate::buffer::Buffer + crate::buffer::BufferMut>: Property<B> {
    fn write(buffer: &mut B, v: Self::Type);
    // validate that the value represents a valid instance of the property.
    // ideally the type system should do this for us so this will
    // most often just trivially return Ok
    //
    // This function is currently unused, but we'll keep it hangin' around
    // in case we need it sometime down the line.
    #[allow(dead_code)]
    fn validate(v: &Self::Type) -> Result<(), crate::error::InvalidData>;
    fn default() -> Self::Type;
}

// properties which may require resizing the underlying buffer
// before writing the value
pub trait ResizeProperty<B: crate::buffer::Buffer + crate::buffer::BufferMut>:
    WriteProperty<B>
{
    fn resize(buffer: &mut B, value: &Self::Type)
    where
        B: crate::buffer::BufferResize;
    fn try_resize(buffer: &mut B, value: &Self::Type) -> Result<(), crate::error::BufferOverflow>
    where
        B: crate::buffer::BufferTryResize;
}

/// Writes the property's default value into `buffer`.
pub fn write_default<P, B>(buffer: &mut B)
where
    P: WriteProperty<B>,
    B: crate::buffer::Buffer + crate::buffer::BufferMut,
{
    P::write(buffer, P::default());
}

/// Checks that `buffer` holds a valid value of the property.
pub fn validate<P, B>(buffer: &B) -> Result<(), crate::error::InvalidData>
where
    P: for<'a> ReadProperty<'a, B>,
    B: crate::buffer::Buffer,
{
    <P as ReadProperty<'_, B>>::validate(buffer)
}

/// Reads the property's value from `buffer`.
pub fn read<'a, P, B>(buffer: &'a B) -> <P as Property<B>>::Type
where
    P: ReadProperty<'a, B>,
    B: crate::buffer::Buffer,
{
    P::read(buffer)
}

/// Writes `value` into `buffer`.
pub fn write<P, B>(buffer: &mut B, value: <P as Property<B>>::Type)
where
    P: WriteProperty<B>,
    B: crate::buffer::Buffer + crate::buffer::BufferMut,
{
    P::write(buffer, value);
}
