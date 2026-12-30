//! A message's properties, derived from its layout in the description.

use crate::{
    bindings,
    message::MessageDef,
    naming::{ident, type_ident},
    property::{Property, Representation},
};
use midi2_spec::model::{
    BytesSize, Derived, DerivedKind, Field, FieldKind, Group, Literal, Message, Size, Spec, Valid,
};
use proc_macro2::{Literal as Lit, TokenStream};
use quote::quote;

/// The definition of `message`'s Rust type.
pub fn message_def(spec: &Spec, group: &Group, message: &Message) -> MessageDef {
    let binding = bindings::group(&group.id);
    let properties = match message.size {
        Size::Fixed { .. } => Layout {
            spec,
            group,
            message,
        }
        .properties(),
        Size::Repeated { .. } => bindings::repeated_properties(group, message),
    };
    MessageDef {
        ident: type_ident(&message.id),
        docs: docs(group, message),
        properties,
        representation: match message.bytes {
            Some(_) => Representation::UmpOrBytes,
            None => Representation::Ump,
        },
        fixed_size: matches!(message.size, Size::Fixed { .. }),
        min_size_ump: message.size.packet_words() as usize,
        min_size_bytes: message.bytes.as_ref().map(|bytes| match bytes.size {
            BytesSize::Fixed(size) | BytesSize::Min(size) => size as usize,
        }),
        via: binding.aggregate.map(|_| {
            let aggregate = type_ident(&group.id);
            let group = ident(&group.id);
            quote! { crate::#group::#aggregate }
        }),
        extra: bindings::extra_items(&group.id, message),
    }
}

/// The struct's doc comment lines.
fn docs(group: &Group, message: &Message) -> Vec<String> {
    let mut docs: Vec<String> = Vec::new();
    if let Some(doc) = &message.doc {
        docs.extend(doc.trim_end().lines().map(|line| format!(" {line}")));
        docs.push(String::new());
    }
    if let Some(doc_ref) = &message.doc_ref {
        docs.push(format!(" Specified in {doc_ref}."));
        docs.push(String::new());
    }
    docs.push(format!(" {}", bindings::module_docs_link(&group.id)));
    docs
}

/// A fixed-size message, whose properties come from its fields.
struct Layout<'a> {
    spec: &'a Spec,
    group: &'a Group,
    message: &'a Message,
}

impl Layout<'_> {
    fn properties(&self) -> Vec<Property> {
        let fields = self
            .message
            .fields
            .iter()
            .filter(|f| !f.is_reserved() && !f.hidden)
            .map(|f| {
                self.overridden(&f.id)
                    .unwrap_or_else(|| self.field_property(f))
            });
        let derived = self.message.derived.iter().map(|d| {
            self.overridden(&d.id)
                .unwrap_or_else(|| self.derived_property(d))
        });
        fields.chain(derived).collect()
    }

    fn overridden(&self, id: &str) -> Option<Property> {
        bindings::property_override(&self.group.id, &self.message.id, id)
    }

    fn field(&self, id: &str) -> &Field {
        self.message
            .field(id)
            .unwrap_or_else(|| panic!("`{}` has no field `{id}`", self.message.id))
    }

    /// The byte form's field with the same id, if any.
    fn bytes_field(&self, id: &str) -> Option<&Field> {
        let bytes = self.message.bytes.as_ref()?;
        bytes.fields.iter().find(|f| f.id == id)
    }

    fn field_property(&self, field: &Field) -> Property {
        match field.constant() {
            Some(literal) => self.constant_property(field, literal),
            None => Property::value(
                ident(&field.id),
                self.field_meta_type(field),
                self.field_type(field),
            ),
        }
    }

    fn constant_property(&self, field: &Field, literal: &Literal) -> Property {
        let error = constant_error(&field.id);
        let value = Lit::u64_unsuffixed(self.literal_value(literal));
        let (word, msb, lsb) = ump_position(field);
        let meta_type = match self.bytes_field(&field.id) {
            Some(bytes) => {
                let (byte, byte_msb, byte_lsb) = byte_position(bytes);
                quote! {
                    HybridConstant<
                        #error, #word, #msb, #lsb, #byte, #byte_msb, #byte_lsb, #value
                    >
                }
            }
            None => quote! {
                Constant<#error, #word, #msb, #lsb, #value>
            },
        };
        Property::constant(ident(&field.id), meta_type)
    }

    fn literal_value(&self, literal: &Literal) -> u64 {
        match literal {
            Literal::Int(value) => *value,
            Literal::Enum { enum_ref, value } => {
                let resolved = self.spec.resolve(enum_ref).and_then(|e| e.value(value));
                resolved
                    .unwrap_or_else(|| panic!("Unresolved `{value}`"))
                    .value
            }
        }
    }

    /// The Rust type of a field's value.
    fn field_type(&self, field: &Field) -> TokenStream {
        let overridden = bindings::type_override(&self.group.id, &self.message.id, &field.id);
        let value = overridden.unwrap_or_else(|| match &field.kind {
            FieldKind::Bool => quote! { bool },
            FieldKind::Uint => uint_type(field.bits),
            FieldKind::Enum(enum_ref) => bindings::enum_type(enum_ref),
            kind => panic!("No Rust type for `{}`: {kind:?}", field.id),
        });
        match field.absent {
            Some(_) => quote! { Option<#value> },
            None => value,
        }
    }

    fn field_meta_type(&self, field: &Field) -> TokenStream {
        let (word, msb, lsb) = ump_position(field);
        if let FieldKind::Enum(enum_ref) = &field.kind {
            let ty = bindings::enum_type(enum_ref);
            return match &field.absent {
                Some(absent) => {
                    let absent = Literal::Enum {
                        enum_ref: enum_ref.clone(),
                        value: absent.clone(),
                    };
                    let absent = Lit::u64_unsuffixed(self.literal_value(&absent));
                    quote! { UmpOptionalEnum<#ty, #word, #msb, #lsb, #absent> }
                }
                None => quote! { UmpEnum<#ty, #word, #msb, #lsb> },
            };
        }
        let ty = self.field_type(field);
        if let Some(Valid::Range { min, max }) = &field.valid {
            let min = Lit::u64_unsuffixed(min.unwrap_or(0));
            let max = Lit::u64_unsuffixed(max.unwrap_or((1 << field.bits) - 1));
            return quote! {
                UmpBitsRange<#ty, #word, #msb, #lsb, #min, #max>
            };
        }
        match self.bytes_field(&field.id) {
            Some(bytes) => {
                let (byte, byte_msb, byte_lsb) = byte_position(bytes);
                quote! {
                    HybridBits<#ty, #word, #msb, #lsb, #byte, #byte_msb, #byte_lsb>
                }
            }
            None => quote! { UmpBits<#ty, #word, #msb, #lsb> },
        }
    }

    fn derived_property(&self, derived: &Derived) -> Property {
        let (meta_type, ty) = match &derived.kind {
            DerivedKind::Field(id) => self.optional_field(derived, self.field(id)),
            DerivedKind::Concat(parts) => self.concat(derived, parts),
            DerivedKind::Array(parts) => self.array(parts),
            DerivedKind::Union {
                discriminant,
                payload,
                absent,
            } => self.union(discriminant, payload, absent.is_some()),
        };
        Property::value(ident(&derived.id), meta_type, ty)
    }

    /// The selector position and present and absent values of an optional
    /// derived value.
    fn selector(&self, derived: &Derived) -> (TokenStream, Lit, Lit) {
        let optional = derived
            .optional
            .as_ref()
            .unwrap_or_else(|| panic!("`{}` is not optional", derived.id));
        let (word, msb, lsb) = ump_position(self.field(&optional.selector));
        let present = Lit::u64_unsuffixed(self.literal_value(&optional.present));
        let absent = Lit::u64_unsuffixed(self.literal_value(&optional.absent));
        (quote! { #word, #msb, #lsb }, present, absent)
    }

    fn optional_field(&self, derived: &Derived, field: &Field) -> (TokenStream, TokenStream) {
        let ty = self.field_type(field);
        let (word, msb, lsb) = ump_position(field);
        let (selector, present, absent) = self.selector(derived);
        (
            quote! {
                UmpOptionalBits<#ty, #word, #msb, #lsb, #selector, #present, #absent>
            },
            quote! { Option<#ty> },
        )
    }

    /// A 14-bit value from its high and low 7-bit parts.
    fn concat(&self, derived: &Derived, parts: &[String]) -> (TokenStream, TokenStream) {
        let [high, low] = parts else {
            panic!("`{}` concatenates {} parts, not 2", derived.id, parts.len());
        };
        let (high, low) = (self.field(high), self.field(low));
        assert_eq!(high.bits, 7, "`{}` is a 7-bit part", high.id);
        assert_eq!(low.bits, 7, "`{}` is a 7-bit part", low.id);
        assert_eq!(
            high.word(),
            low.word(),
            "`{}`'s parts share a word",
            derived.id
        );
        let word = int(high.word());
        let (low_lsb, high_lsb) = (int(low.lsb()), int(high.lsb()));
        if derived.optional.is_some() {
            let (selector, present, absent) = self.selector(derived);
            return (
                quote! {
                    UmpOptionalU14<#word, #low_lsb, #high_lsb, #selector, #present, #absent>
                },
                quote! { Option<crate::ux::u14> },
            );
        }
        let meta_type = match (self.bytes_field(&low.id), self.bytes_field(&high.id)) {
            (Some(low_byte), Some(high_byte)) => {
                let (low_byte, high_byte) = (int(low_byte.byte()), int(high_byte.byte()));
                quote! {
                    HybridU14<#word, #low_lsb, #high_lsb, #low_byte, #high_byte>
                }
            }
            _ => quote! { UmpU14<#word, #low_lsb, #high_lsb> },
        };
        (meta_type, quote! { crate::ux::u14 })
    }

    /// An array of 7-bit values in consecutive bytes of one word.
    fn array(&self, parts: &[String]) -> (TokenStream, TokenStream) {
        let fields: Vec<&Field> = parts.iter().map(|id| self.field(id)).collect();
        let first = fields[0];
        for (i, field) in fields.iter().enumerate() {
            assert_eq!(field.bits, 7, "`{}` is 7 bits", field.id);
            assert_eq!(field.word(), first.word(), "`{}` shares a word", field.id);
            assert_eq!(
                field.byte(),
                first.byte() + i as u32,
                "`{}` is consecutive",
                field.id
            );
            assert_eq!(field.byte_lsb(), 0, "`{}` is a byte's low 7 bits", field.id);
        }
        let n = Lit::usize_unsuffixed(fields.len());
        let word = int(first.word());
        let first_byte = int(first.byte() % 4);
        (
            quote! { UmpSeptets<#n, #word, #first_byte> },
            quote! { [crate::ux::u7; #n] },
        )
    }

    /// A tagged union, which is an `Option` if one of its tags means it has
    /// no value.
    fn union(
        &self,
        discriminant: &str,
        payload: &str,
        optional: bool,
    ) -> (TokenStream, TokenStream) {
        let (tag, payload) = (self.field(discriminant), self.field(payload));
        let FieldKind::Enum(enum_ref) = &tag.kind else {
            panic!("`{}` is an enum", tag.id);
        };
        let ty = bindings::enum_type(enum_ref);
        let ty = match optional {
            true => quote! { Option<#ty> },
            false => ty,
        };
        let (tag_word, tag_msb, tag_lsb) = ump_position(tag);
        let (word, msb, lsb) = ump_position(payload);
        (
            quote! {
                UmpUnion<#ty, #tag_word, #tag_msb, #tag_lsb, #word, #msb, #lsb>
            },
            ty,
        )
    }
}

/// The `ConstantError` reported when a constant field holds the wrong value.
fn constant_error(id: &str) -> proc_macro2::Ident {
    let error = match id {
        "message_type" => "MessageTypeError",
        "status" => "StatusError",
        "status_bank" => "BankError",
        "format" => "FormatError",
        "address" => "AddressError",
        other => {
            panic!("No ConstantError for constant field `{other}`: add one to midi2's fields.rs")
        }
    };
    ident(error)
}

/// A field's word and inclusive bit range in the UMP form.
fn ump_position(field: &Field) -> (Lit, Lit, Lit) {
    (int(field.word()), int(field.msb()), int(field.lsb()))
}

/// A field's byte and inclusive bit range in the byte form.
fn byte_position(field: &Field) -> (Lit, Lit, Lit) {
    (
        int(field.byte()),
        int(field.byte_msb()),
        int(field.byte_lsb()),
    )
}

/// An unsuffixed integer literal.
fn int(value: u32) -> Lit {
    Lit::u32_unsuffixed(value)
}

/// The Rust type of an unsigned integer `bits` wide.
fn uint_type(bits: u32) -> TokenStream {
    match bits {
        1 => quote! { bool },
        8 => quote! { u8 },
        16 => quote! { u16 },
        32 => quote! { u32 },
        2..=7 | 14 | 20 | 28 => {
            let ty = ident(&format!("u{bits}"));
            quote! { crate::ux::#ty }
        }
        _ => panic!("No Rust type for a {bits}-bit integer"),
    }
}
