//! Rust enums for the description's enumerations.

use crate::{bindings, naming::type_ident};
use midi2_spec::model::{Enum, EnumValue, FieldKind, Group};
use proc_macro2::TokenStream;
use quote::quote;

/// The enums generated for `group`.
pub fn generate(group: &Group) -> TokenStream {
    group
        .enums
        .iter()
        .filter(|e| bindings::GENERATED_ENUMS.contains(&(group.id.as_str(), e.id.as_str())))
        .map(|e| enum_items(group, e))
        .collect()
}

/// The values a field holds when it has no value, which the Rust enum leaves
/// out in favour of `Option::None`.
fn absent_values(group: &Group, enumeration: &Enum) -> Vec<String> {
    let fields = group.messages.iter().flat_map(|m| &m.fields);
    fields
        .filter(|f| matches!(&f.kind, FieldKind::Enum(r) if r.file == group.id && r.id == enumeration.id))
        .filter_map(|f| f.absent.clone())
        .collect()
}

fn enum_items(group: &Group, enumeration: &Enum) -> TokenStream {
    let ident = type_ident(&enumeration.id);
    let absent = absent_values(group, enumeration);
    let values: Vec<&EnumValue> = enumeration
        .values
        .iter()
        .filter(|v| !absent.contains(&v.id))
        .collect();
    let has_default = values.iter().any(|v| v.default);
    let default_derive = has_default.then(|| quote! { Default, });
    let variants = values.iter().map(|v| variant(v));
    let from_arms = values.iter().map(|v| {
        let (variant, bits) = (type_ident(&v.id), bits(v));
        quote! { #bits => Ok(#ident::#variant), }
    });
    let to_arms = values.iter().map(|v| {
        let (variant, bits) = (type_ident(&v.id), bits(v));
        quote! { #ident::#variant => #bits, }
    });
    let error = format!("Couldn't interpret {ident} field");
    quote! {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, #default_derive)]
        pub enum #ident {
            #(#variants)*
        }

        impl crate::detail::fields::FieldEnum for #ident {
            fn from_bits(bits: u32) -> core::result::Result<Self, crate::error::InvalidData> {
                match bits {
                    #(#from_arms)*
                    _ => Err(crate::error::InvalidData(#error)),
                }
            }
            fn to_bits(self) -> u32 {
                match self {
                    #(#to_arms)*
                }
            }
        }
    }
}

fn variant(value: &EnumValue) -> TokenStream {
    let ident = type_ident(&value.id);
    let doc = value.doc.as_ref().map(|doc| {
        let doc = format!(" {}", doc.trim());
        quote! { #[doc = #doc] }
    });
    let default = value.default.then(|| quote! { #[default] });
    quote! {
        #doc
        #default
        #ident,
    }
}

fn bits(value: &EnumValue) -> proc_macro2::Literal {
    proc_macro2::Literal::u32_unsuffixed(value.value as u32)
}
