//! A message's properties: the accessors and checks generated for it.

use proc_macro2::{Ident, TokenStream};
use quote::quote;

/// One property of a message: a value read and written through a type
/// implementing midi2's `Property` traits.
#[derive(Clone)]
pub struct Property {
    pub ident: Ident,
    /// The type implementing `Property`, `ReadProperty` and `WriteProperty`.
    pub meta_type: TokenStream,
    /// The value's type. `()` for a constant.
    pub ty: TokenStream,
    /// No accessors: only validated and written by constructors.
    pub constant: bool,
    pub readonly: bool,
    pub writeonly: bool,
    /// The setter resizes the buffer, and has a fallible `try_` form.
    pub resize: bool,
    /// Only with the `std` feature.
    pub std: bool,
}

impl Property {
    /// A property with a getter and a setter.
    pub fn value(ident: Ident, meta_type: TokenStream, ty: TokenStream) -> Self {
        Property {
            ident,
            meta_type,
            ty,
            constant: false,
            readonly: false,
            writeonly: false,
            resize: false,
            std: false,
        }
    }

    /// A constant: validated and written by constructors, without accessors.
    pub fn constant(ident: Ident, meta_type: TokenStream) -> Self {
        Property {
            constant: true,
            ..Property::value(ident, meta_type, quote! { () })
        }
    }

    pub fn is_group(&self) -> bool {
        self.ident == "group"
    }

    pub fn is_channel(&self) -> bool {
        self.ident == "channel"
    }

    pub fn is_sysex_payload(&self) -> bool {
        self.ident == "sysex_payload"
    }

    /// Whether the property's accessors belong to a trait impl instead of the
    /// message's inherent impl.
    pub fn implement_via_trait(&self) -> bool {
        self.is_group() || self.is_channel() || self.is_sysex_payload()
    }

    /// `#[cfg(feature = "std")]` for a std-only property.
    pub fn std_only_attribute(&self) -> TokenStream {
        if self.std {
            quote! { #[cfg(feature = "std")] }
        } else {
            TokenStream::new()
        }
    }
}

/// Which buffers a message can be backed by.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Representation {
    Ump,
    UmpOrBytes,
}
