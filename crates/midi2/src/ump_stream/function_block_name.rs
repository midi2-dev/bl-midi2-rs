use crate::{
    buffer::{BufferMut, Ump},
    detail::{
        property,
        words::{Words, WordsMut},
    },
};

pub struct FunctionBlockProperty;

impl<B: Ump> property::Property<B> for FunctionBlockProperty {
    type Type = u8;
}

impl<'a, B: Ump> property::ReadProperty<'a, B> for FunctionBlockProperty {
    fn validate(buffer: &B) -> Result<(), crate::error::InvalidData> {
        use crate::detail::BitOps;

        let words = Words::new(buffer);
        let function_block = words.get(0).octet(2);
        if !words
            .packets(4)
            .all(|packet| packet[0].octet(2) == function_block)
        {
            Err(crate::error::InvalidData(
                "Inconsistent function block fields",
            ))
        } else {
            Ok(())
        }
    }
    fn read(buffer: &'a B) -> Self::Type {
        use crate::detail::BitOps;
        Words::new(buffer).get(0).octet(2)
    }
}

impl<B: Ump + BufferMut> property::WriteProperty<B> for FunctionBlockProperty {
    fn validate(_v: &Self::Type) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {
        Default::default()
    }
    fn write(buffer: &mut B, v: Self::Type) {
        use crate::detail::BitOps;
        let mut words = WordsMut::new(buffer);
        for index in 0..words.packet_count(4) {
            words.packet_mut(index, 4)[0].set_octet(2, v);
        }
    }
}

pub struct TextReadBytesProperty<'a>(core::marker::PhantomData<&'a u8>);

impl<'a, B: 'a + Ump> property::Property<B> for TextReadBytesProperty<'a> {
    type Type = crate::ump_stream::TextBytesIterator<'a, B>;
}

impl<'a, B: 'a + Ump> property::ReadProperty<'a, B> for TextReadBytesProperty<'a> {
    fn read(buffer: &'a B) -> <Self as property::Property<B>>::Type {
        crate::ump_stream::TextBytesIterator {
            buffer: Words::new(buffer),
            packet_index: 0,
            byte_index: 0,
            offset: 1,
        }
    }
    fn validate(_buffer: &B) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
}

#[cfg(feature = "std")]
pub struct TextReadStringProperty;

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

#[cfg(test)]
mod tests {
    use crate::ump_stream::FunctionBlockName;
    use pretty_assertions::assert_eq;

    #[test]
    fn set_name() {
        let mut message = FunctionBlockName::<std::vec::Vec<u32>>::new();
        message.set_name("SynthWave🌊²");
        message.set_function_block(0x09);
        assert_eq!(
            message,
            FunctionBlockName(std::vec![
                0xF412_0953,
                0x796E_7468,
                0x5761_7665,
                0xF09F_8C8A,
                0xFC12_09C2,
                0xB200_0000,
                0x0000_0000,
                0x0000_0000,
            ])
        );
    }

    #[test]
    #[cfg(feature = "std")]
    fn name() {
        assert_eq!(
            FunctionBlockName::try_from(
                &[
                    0xF412_0953,
                    0x796E_7468,
                    0x5761_7665,
                    0xF09F_8C8A,
                    0xFC12_09C2,
                    0xB200_0000,
                    0x0000_0000,
                    0x0000_0000,
                ][..]
            )
            .unwrap()
            .name(),
            "SynthWave🌊²",
        );
    }

    #[test]
    fn function_block() {
        assert_eq!(
            FunctionBlockName::try_from(
                &[
                    0xF412_0953,
                    0x796E_7468,
                    0x5761_7665,
                    0xF09F_8C8A,
                    0xFC12_09C2,
                    0xB200_0000,
                    0x0000_0000,
                    0x0000_0000,
                ][..]
            )
            .unwrap()
            .function_block(),
            0x9,
        );
    }

    #[test]
    fn read_empty_bytes() {
        assert_eq!(
            FunctionBlockName::<std::vec::Vec<u32>>::new()
                .name_bytes()
                .collect::<std::vec::Vec<u8>>(),
            std::vec::Vec::<u8>::new(),
        );
    }
}
