use crate::{
    detail::{property, BitOps},
    error::InvalidData,
};

/// A registered per-note controller and its data.
///
/// NOTE: the named sound controller and effect depth variants (`SoundVariation`,
/// `Timbre`, …, `ReverbSendLevel`, `ChorusSendLevel`) are aliases used when
/// writing. Reading a message always yields the generic
/// [`Controller::SoundController`] or [`Controller::EffectDepth`] form.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Controller {
    Modulation(u32),
    Breath(u32),
    Pitch7_25(crate::num::Fixed7_25),
    Volume(u32),
    Balance(u32),
    Pan(u32),
    Expression(u32),
    SoundVariation(u32),
    Timbre(u32),
    ReleaseTime(u32),
    AttackTime(u32),
    Brightness(u32),
    DecayTime(u32),
    VibratoRate(u32),
    VibratoDepth(u32),
    VibratoDelay(u32),
    Undefined(u32),
    ReverbSendLevel(u32),
    ChorusSendLevel(u32),
    SoundController { index: u8, data: u32 },
    EffectDepth { index: u8, data: u32 },
}

pub fn validate_index(index: u8) -> Result<(), crate::error::InvalidData> {
    match index {
        1 => Ok(()),
        2 => Ok(()),
        3 => Ok(()),
        7 => Ok(()),
        8 => Ok(()),
        10 => Ok(()),
        11 => Ok(()),
        70 => Ok(()),
        71 => Ok(()),
        72 => Ok(()),
        73 => Ok(()),
        74 => Ok(()),
        75 => Ok(()),
        76 => Ok(()),
        77 => Ok(()),
        78 => Ok(()),
        79 => Ok(()),
        91 => Ok(()),
        92 => Ok(()),
        93 => Ok(()),
        94 => Ok(()),
        95 => Ok(()),
        _ => Err(InvalidData("Couldn't interpret controller index")),
    }
}

pub fn from_index_and_data(index: u8, data: u32) -> Controller {
    match index {
        1 => Controller::Modulation(data),
        2 => Controller::Breath(data),
        3 => Controller::Pitch7_25(crate::num::Fixed7_25::from_bits(data)),
        7 => Controller::Volume(data),
        8 => Controller::Balance(data),
        10 => Controller::Pan(data),
        11 => Controller::Expression(data),
        70 => Controller::SoundController { index: 1, data },
        71 => Controller::SoundController { index: 2, data },
        72 => Controller::SoundController { index: 3, data },
        73 => Controller::SoundController { index: 4, data },
        74 => Controller::SoundController { index: 5, data },
        75 => Controller::SoundController { index: 6, data },
        76 => Controller::SoundController { index: 7, data },
        77 => Controller::SoundController { index: 8, data },
        78 => Controller::SoundController { index: 9, data },
        79 => Controller::SoundController { index: 10, data },
        91 => Controller::EffectDepth { index: 1, data },
        92 => Controller::EffectDepth { index: 2, data },
        93 => Controller::EffectDepth { index: 3, data },
        94 => Controller::EffectDepth { index: 4, data },
        95 => Controller::EffectDepth { index: 5, data },
        _ => panic!("Invalid index"),
    }
}

/// The registered per-note controller index and data that encode `c`.
///
/// NOTE: `SoundController` indices outside `1..=10` and `EffectDepth` indices
/// outside `1..=5` are clamped into range, as the setter can't fail.
pub fn to_index_and_data(c: Controller) -> (u8, u32) {
    match c {
        Controller::Modulation(data) => (1, data),
        Controller::Breath(data) => (2, data),
        Controller::Pitch7_25(pitch) => (3, pitch.to_bits()),
        Controller::Volume(data) => (7, data),
        Controller::Balance(data) => (8, data),
        Controller::Pan(data) => (10, data),
        Controller::Expression(data) => (11, data),
        Controller::SoundVariation(data) => (70, data),
        Controller::Timbre(data) => (71, data),
        Controller::ReleaseTime(data) => (72, data),
        Controller::AttackTime(data) => (73, data),
        Controller::Brightness(data) => (74, data),
        Controller::DecayTime(data) => (75, data),
        Controller::VibratoRate(data) => (76, data),
        Controller::VibratoDepth(data) => (77, data),
        Controller::VibratoDelay(data) => (78, data),
        Controller::Undefined(data) => (79, data),
        Controller::SoundController { index, data } => (69 + index.clamp(1, 10), data),
        Controller::ReverbSendLevel(data) => (91, data),
        Controller::ChorusSendLevel(data) => (93, data),
        Controller::EffectDepth { index, data } => (90 + index.clamp(1, 5), data),
    }
}

pub struct ControllerProperty;

impl<B: crate::buffer::Ump> property::Property<B> for ControllerProperty {
    type Type = Controller;
}

impl<'a, B: crate::buffer::Ump> property::ReadProperty<'a, B> for ControllerProperty {
    fn validate(buffer: &B) -> Result<(), crate::error::InvalidData> {
        let buffer = crate::detail::words::Words::new(buffer).packet(0, 2);
        validate_index(buffer[0].octet(3))
    }
    fn read(buffer: &'a B) -> Self::Type {
        let buffer = crate::detail::words::Words::new(buffer).packet(0, 2);
        from_index_and_data(buffer[0].octet(3), buffer[1])
    }
}

impl<B: crate::buffer::Ump + crate::buffer::BufferMut> property::WriteProperty<B>
    for ControllerProperty
{
    fn validate(_v: &Self::Type) -> Result<(), crate::error::InvalidData> {
        Ok(())
    }
    fn default() -> Self::Type {
        Default::default()
    }
    fn write(buffer: &mut B, v: Self::Type) {
        let mut words = crate::detail::words::WordsMut::new(buffer);
        let buffer = words.packet_mut(0, 2);
        let (index, controller_data) = to_index_and_data(v);
        buffer[0].set_octet(3, index);
        buffer[1] = controller_data;
    }
}

impl core::default::Default for Controller {
    /// Default value is Controller::Modulation(0x0)
    fn default() -> Self {
        Controller::Modulation(0x0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn chorus_send_level_is_effect_3_depth() {
        assert_eq!(
            to_index_and_data(Controller::ChorusSendLevel(0x1234)),
            (93, 0x1234)
        );
    }

    #[test]
    fn reverb_send_level_is_effect_1_depth() {
        assert_eq!(
            to_index_and_data(Controller::ReverbSendLevel(0x1234)),
            (91, 0x1234)
        );
    }

    #[test]
    fn every_effect_depth_index_encodes() {
        for index in 1..=5 {
            let encoded = to_index_and_data(Controller::EffectDepth { index, data: 0x1 });
            assert_eq!(encoded, (90 + index, 0x1));
        }
    }

    #[test]
    fn every_sound_controller_index_encodes() {
        for index in 1..=10 {
            let encoded = to_index_and_data(Controller::SoundController { index, data: 0x1 });
            assert_eq!(encoded, (69 + index, 0x1));
        }
    }

    #[test]
    fn out_of_range_indices_are_clamped() {
        assert_eq!(
            to_index_and_data(Controller::EffectDepth {
                index: 9,
                data: 0x1
            }),
            (95, 0x1)
        );
        assert_eq!(
            to_index_and_data(Controller::SoundController {
                index: 0,
                data: 0x1
            }),
            (70, 0x1)
        );
    }

    #[test]
    fn encoded_index_decodes() {
        let (index, data) = to_index_and_data(Controller::EffectDepth {
            index: 5,
            data: 0x1,
        });
        assert_eq!(
            from_index_and_data(index, data),
            Controller::EffectDepth {
                index: 5,
                data: 0x1
            }
        );
    }
}
