//! The Rust-specific decisions the language-agnostic description leaves out:
//! hand-written types and codecs, the crate's feature names, and the traits
//! each aggregate enum implements.

use crate::{naming::ident, property::Property};
use midi2_spec::model::{EnumRef, Group, Literal, Message};
use proc_macro2::TokenStream;
use quote::quote;

/// How a group of messages maps onto the crate.
pub struct GroupBinding {
    /// The cargo feature enabling the group.
    pub feature: &'static str,
    /// The group's aggregate enum, if it has several messages.
    pub aggregate: Option<AggregateBinding>,
}

/// A group's aggregate enum.
pub struct AggregateBinding {
    pub non_exhaustive: bool,
    pub traits: &'static [AggregateTrait],
    /// The error for a slice holding no message of the group.
    pub unknown_error: &'static str,
}

/// A trait an aggregate enum implements by delegating to its variants.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AggregateTrait {
    Data,
    Packets,
    Grouped,
    Channeled,
    FromBytes,
    FromUmp,
    TryFromBytes,
    TryFromUmp,
    RebufferFrom,
    RebufferFromArray,
    TryRebufferFrom,
}

use AggregateTrait::*;

/// The binding for the group with id `group`.
pub fn group(group: &str) -> GroupBinding {
    let aggregate = |non_exhaustive, traits, unknown_error| {
        Some(AggregateBinding {
            non_exhaustive,
            traits,
            unknown_error,
        })
    };
    match group {
        "utility" => GroupBinding {
            feature: "utility",
            aggregate: aggregate(
                true,
                &[
                    Data,
                    Packets,
                    RebufferFrom,
                    RebufferFromArray,
                    TryRebufferFrom,
                ],
                "Unknown utility message status",
            ),
        },
        "system_common" => GroupBinding {
            feature: "system-common",
            aggregate: aggregate(
                true,
                &[
                    Data,
                    Packets,
                    Grouped,
                    FromBytes,
                    FromUmp,
                    TryFromBytes,
                    TryFromUmp,
                    RebufferFrom,
                    RebufferFromArray,
                    TryRebufferFrom,
                ],
                "Unknown system common status",
            ),
        },
        "channel_voice1" => GroupBinding {
            feature: "channel-voice1",
            aggregate: aggregate(
                false,
                &[
                    Data,
                    Packets,
                    Channeled,
                    Grouped,
                    FromBytes,
                    FromUmp,
                    TryFromBytes,
                    TryFromUmp,
                    RebufferFrom,
                    RebufferFromArray,
                    TryRebufferFrom,
                ],
                "Unknown midi1 channel voice status",
            ),
        },
        "channel_voice2" => GroupBinding {
            feature: "channel-voice2",
            aggregate: aggregate(
                false,
                &[
                    Data,
                    Packets,
                    Channeled,
                    Grouped,
                    RebufferFrom,
                    RebufferFromArray,
                    TryRebufferFrom,
                ],
                "Unknown midi2 channel voice status",
            ),
        },
        "flex_data" => GroupBinding {
            feature: "flex-data",
            aggregate: aggregate(
                true,
                &[Data, Packets, Grouped, RebufferFrom, TryRebufferFrom],
                "Couldn't interpret flex data status / bank fields",
            ),
        },
        "ump_stream" => GroupBinding {
            feature: "ump-stream",
            aggregate: aggregate(
                true,
                &[Data, Packets, RebufferFrom, TryRebufferFrom],
                "Unknown UMP stream status",
            ),
        },
        "sysex7" => GroupBinding {
            feature: "sysex7",
            aggregate: None,
        },
        "sysex8" => GroupBinding {
            feature: "sysex8",
            aggregate: None,
        },
        // Hand-written in midi2 until the description covers it; the top level uses its feature.
        "mixed_data_set" => GroupBinding {
            feature: "mixed-data-set",
            aggregate: None,
        },
        other => panic!("No binding for group `{other}`"),
    }
}

/// The enumerations generated as Rust enums, by group.
pub const GENERATED_ENUMS: &[(&str, &str)] = &[
    ("flex_data", "tonic"),
    ("flex_data", "sharps_flats"),
    ("flex_data", "bass_sharps_flats"),
    ("flex_data", "chord_type"),
    ("ump_stream", "ui_hint"),
    ("ump_stream", "midi1_port"),
    ("ump_stream", "direction"),
];

/// The Rust type of an enumeration.
pub fn enum_type(enum_ref: &EnumRef) -> TokenStream {
    let generated = GENERATED_ENUMS.contains(&(enum_ref.file.as_str(), enum_ref.id.as_str()));
    if generated {
        // NOTE: a group's enums are only used in its own generated file.
        let name = crate::naming::type_ident(&enum_ref.id);
        return quote! { #name };
    }
    match (enum_ref.file.as_str(), enum_ref.id.as_str()) {
        ("flex_data", "alteration_type") => {
            quote! { crate::flex_data::set_chord_name::Alteration }
        }
        (file, id) => panic!("No Rust type for enum `{file}::{id}`"),
    }
}

/// A Rust type for a field narrower than its width in the description.
pub fn type_override(group: &str, message: &str, field: &str) -> Option<TokenStream> {
    match (group, message, field) {
        // NOTE: the spec makes First Group an 8-bit field, but only allows 0x0-0xF.
        ("ump_stream", "function_block_info", "first_group") => Some(quote! { crate::ux::u4 }),
        _ => None,
    }
}

/// A hand-written property for a field or derived value with an encoding the
/// generic field properties don't cover.
pub fn property_override(group: &str, message: &str, id: &str) -> Option<Property> {
    let value = |meta_type, ty| Some(Property::value(ident(id), meta_type, ty));
    match (group, message, id) {
        ("channel_voice2", "note_on" | "note_off", "attribute") => value(
            quote! { crate::channel_voice2::attribute::AttributeProperty },
            quote! { Option<crate::channel_voice2::attribute::Attribute> },
        ),
        ("channel_voice2", "registered_per_note_controller", "controller") => value(
            quote! { crate::channel_voice2::controller::ControllerProperty },
            quote! { crate::channel_voice2::controller::Controller },
        ),
        ("flex_data", "set_key_signature", "sharps_flats") => value(
            quote! { crate::flex_data::set_key_signature::SharpsFlatsProperty },
            quote! { crate::flex_data::set_key_signature::SharpsFlats },
        ),
        _ => None,
    }
}

/// The properties of a repeated message. Their checks span every packet, so
/// they are hand-written rather than derived from one packet's layout.
pub fn repeated_properties(group: &Group, message: &Message) -> Vec<Property> {
    match group.id.as_str() {
        "flex_data" => flex_text_properties(message),
        "ump_stream" => ump_stream_text_properties(message),
        "sysex7" => sysex7_properties(message),
        "sysex8" => sysex8_properties(message),
        other => panic!("No properties for repeated messages of `{other}`"),
    }
}

/// The value of an integer constant field of `message`.
fn constant(message: &Message, id: &str) -> u64 {
    match message.field(id).and_then(|f| f.constant()) {
        Some(Literal::Int(value)) => *value,
        _ => panic!("`{}` has no integer constant `{id}`", message.id),
    }
}

/// An unsuffixed integer literal token.
fn literal(value: u64) -> proc_macro2::Literal {
    proc_macro2::Literal::u64_unsuffixed(value)
}

/// The UMP message type field, a constant 4 bits at the top of the first word.
fn message_type(message: &Message) -> TokenStream {
    let value = literal(constant(message, "message_type"));
    quote! { Constant<MessageTypeError, 0, 31, 28, #value> }
}

/// A read-only property.
fn readonly(property: Property) -> Property {
    Property {
        readonly: true,
        ..property
    }
}

/// A constant checked on reading, but not written by constructors.
fn readonly_constant(name: &str, meta_type: TokenStream) -> Property {
    readonly(Property::constant(ident(name), meta_type))
}

/// The three accessors of a text field: a resizing `&str` setter, a byte
/// iterator and, with `std`, a `String` getter.
fn text_properties(
    name: &str,
    write: TokenStream,
    read_bytes: TokenStream,
    bytes_type: TokenStream,
    read_string: TokenStream,
) -> [Property; 3] {
    [
        Property {
            writeonly: true,
            resize: true,
            ..Property::value(ident(name), write, quote! { &str })
        },
        readonly(Property::value(
            ident(&format!("{name}_bytes")),
            read_bytes,
            bytes_type,
        )),
        Property {
            std: true,
            ..readonly(Property::value(
                ident(name),
                read_string,
                quote! { std::string::String },
            ))
        },
    ]
}

fn flex_text_properties(message: &Message) -> Vec<Property> {
    let bank = literal(constant(message, "status_bank"));
    let status = literal(constant(message, "status"));
    let mut properties = vec![
        Property::constant(ident("ump_type"), message_type(message)),
        Property::value(
            ident("group"),
            quote! { crate::flex_data::GroupProperty },
            quote! { crate::ux::u4 },
        ),
        Property::value(
            ident("optional_channel"),
            quote! { crate::flex_data::OptionalChannelProperty },
            quote! { Option<crate::ux::u4> },
        ),
        Property::constant(
            ident("bank"),
            quote! { crate::flex_data::BankProperty<#bank> },
        ),
        Property::constant(
            ident("status"),
            quote! { crate::flex_data::StatusProperty<#status> },
        ),
        readonly_constant(
            "consistent_formats",
            quote! { crate::flex_data::ConsistentFormatsProperty },
        ),
    ];
    // NOTE: Composer Name alone calls its text `name`; kept for compatibility.
    let text = match message.id.as_str() {
        "composer_name" => "name",
        _ => "text",
    };
    properties.extend(text_properties(
        text,
        quote! { crate::flex_data::text::TextWriteStrProperty },
        quote! { crate::flex_data::text::TextReadBytesProperty },
        quote! { crate::flex_data::text::TextBytesIterator<'_> },
        quote! { crate::flex_data::text::TextReadStringProperty },
    ));
    properties
}

fn ump_stream_text_properties(message: &Message) -> Vec<Property> {
    let status = literal(constant(message, "status"));
    let mut properties = vec![
        Property::constant(ident("ump_type"), message_type(message)),
        Property::constant(
            ident("status"),
            quote! { crate::ump_stream::StatusProperty<#status> },
        ),
        Property::constant(
            ident("consistent_formats"),
            quote! { crate::ump_stream::ConsistentFormatsProperty },
        ),
    ];
    let text = match message.id.as_str() {
        "endpoint_name" => text_properties(
            "name",
            quote! { crate::ump_stream::TextWriteStrProperty<0> },
            quote! { crate::ump_stream::TextReadBytesProperty },
            quote! { crate::ump_stream::TextBytesIterator<'_> },
            quote! { crate::ump_stream::TextReadStringProperty },
        ),
        "product_instance_id" => text_properties(
            "id",
            quote! { crate::ump_stream::TextWriteStrProperty<0> },
            quote! { crate::ump_stream::TextReadBytesProperty },
            quote! { crate::ump_stream::TextBytesIterator<'_> },
            quote! { crate::ump_stream::TextReadStringProperty },
        ),
        "function_block_name" => {
            properties.push(Property::value(
                ident("function_block"),
                quote! { crate::ump_stream::function_block_name::FunctionBlockProperty },
                quote! { u8 },
            ));
            text_properties(
                "name",
                quote! { crate::ump_stream::TextWriteStrProperty<1> },
                quote! { crate::ump_stream::function_block_name::TextReadBytesProperty },
                quote! { crate::ump_stream::TextBytesIterator<'_> },
                quote! { crate::ump_stream::function_block_name::TextReadStringProperty },
            )
        }
        other => panic!("No text properties for `{other}`"),
    };
    properties.extend(text);
    properties
}

/// The payload placeholder: read and written through the sysex traits, not
/// accessors.
fn sysex_payload(meta_type: TokenStream) -> Property {
    Property {
        writeonly: true,
        ..readonly(Property::constant(ident("sysex_payload"), meta_type))
    }
}

fn sysex7_properties(message: &Message) -> Vec<Property> {
    vec![
        Property::constant(ident("ump_type"), message_type(message)),
        Property::constant(
            ident("bytes_begin_byte"),
            quote! { crate::sysex7::Sysex7BytesBeginByte },
        ),
        Property::constant(
            ident("bytes_end_byte"),
            quote! { crate::sysex7::Sysex7BytesEndByte },
        ),
        Property::constant(
            ident("consistent_statuses"),
            quote! { crate::sysex7::ConsistentStatuses },
        ),
        Property::constant(
            ident("valid_packet_sizes"),
            quote! { crate::sysex7::ValidPacketSizes },
        ),
        Property::constant(
            ident("valid_payload_bytes"),
            quote! { crate::sysex7::ValidPayloadBytes },
        ),
        Property::value(
            ident("group"),
            quote! { crate::sysex7::GroupProperty },
            quote! { crate::ux::u4 },
        ),
        sysex_payload(quote! { crate::sysex7::SysexPayloadPlaceholder }),
    ]
}

fn sysex8_properties(message: &Message) -> Vec<Property> {
    vec![
        Property::constant(ident("ump_type"), message_type(message)),
        readonly_constant(
            "consistent_statuses",
            quote! { crate::sysex8::ConsistentStatuses },
        ),
        Property::constant(
            ident("valid_packet_sizes"),
            quote! { crate::sysex8::ValidPacketSizes },
        ),
        Property::value(
            ident("group"),
            quote! { crate::sysex8::GroupProperty },
            quote! { crate::ux::u4 },
        ),
        Property::value(
            ident("stream_id"),
            quote! { crate::sysex8::StreamIdProperty },
            quote! { u8 },
        ),
        sysex_payload(quote! { crate::sysex8::SysexPayloadPlaceholder }),
    ]
}

/// Trait impls a message has beyond the generated ones.
pub fn extra_items(group: &str, message: &Message) -> TokenStream {
    let name = crate::naming::type_ident(&message.id);
    let flex_data_message = quote! {
        impl<B: crate::buffer::Ump> crate::flex_data::FlexDataMessage<B> for #name<B> {}
    };
    match (group, message.size) {
        ("flex_data", midi2_spec::model::Size::Repeated { .. }) => quote! {
            impl<B: crate::buffer::Ump> crate::traits::Size<B> for #name<B> {
                fn size(&self) -> usize {
                    crate::flex_data::flex_data_dyn_size(&self.0)
                }
            }
            #flex_data_message
        },
        ("flex_data", _) => flex_data_message,
        ("ump_stream", midi2_spec::model::Size::Repeated { .. }) => quote! {
            impl<B: crate::buffer::Ump> crate::traits::Size<B> for #name<B> {
                fn size(&self) -> usize {
                    crate::ump_stream::message_size(&self.0)
                }
            }
        },
        _ => TokenStream::new(),
    }
}

/// The doc comment a message's struct gets, after its description's `doc`.
pub fn module_docs_link(group: &str) -> String {
    format!("See the [module docs](crate::{group}) for more info.")
}
