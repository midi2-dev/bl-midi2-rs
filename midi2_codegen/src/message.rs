//! The code for one message: its struct, accessors, constructors and trait
//! impls. A port of `midi2_proc`'s `generate_message` attribute.

use crate::property::{Property, Representation};
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};

/// Everything the generated code for one message depends on.
pub struct MessageDef {
    pub ident: Ident,
    pub docs: Vec<String>,
    pub properties: Vec<Property>,
    pub representation: Representation,
    pub fixed_size: bool,
    pub min_size_ump: usize,
    pub min_size_bytes: Option<usize>,
    /// The group's aggregate enum, which the message converts into on its way
    /// to `UmpMessage` and `BytesMessage`.
    pub via: Option<TokenStream>,
    /// Hand-written items to emit alongside.
    pub extra: TokenStream,
}

/// The message's generated items.
pub fn generate(def: &MessageDef) -> TokenStream {
    let mut tokens = TokenStream::new();
    tokens.extend(message_struct(def));
    tokens.extend(accessors(def));
    tokens.extend(data_impl(def));
    tokens.extend(min_size_impl(def));
    tokens.extend(buffer_access_impl(def));
    tokens.extend(try_from_slice_impl(def));
    tokens.extend(rebuffer_impls(def));
    tokens.extend(constructors(def));
    if def.fixed_size {
        tokens.extend(size_impl(def));
    }
    tokens.extend(grouped_and_channeled_impls(def));
    tokens.extend(conversion_impls(def));
    tokens.extend(packets_impl(def));
    tokens.extend(debug_impl(def));
    if let Some(via) = &def.via {
        tokens.extend(via_impls(def, via));
    }
    tokens.extend(def.extra.clone());
    tokens
}

/// The trait bound on the message's buffer.
fn constraint(def: &MessageDef) -> TokenStream {
    match def.representation {
        Representation::UmpOrBytes => quote! { crate::buffer::Buffer },
        Representation::Ump => quote! { crate::buffer::Ump },
    }
}

/// The unit of a slice the message can be read from, and any generic
/// parameter it needs.
fn unit(def: &MessageDef) -> (TokenStream, TokenStream) {
    match def.representation {
        Representation::UmpOrBytes => (quote! { U }, quote! { U: crate::buffer::Unit }),
        Representation::Ump => (quote! { u32 }, TokenStream::new()),
    }
}

fn message_struct(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    let constraint = constraint(def);
    let docs = def.docs.iter().map(|doc| quote! { #[doc = #doc] });
    quote! {
        #(#docs)*
        #[derive(PartialEq, Eq, Clone, Copy)]
        pub struct #ident<B: #constraint>(pub(crate) B);
    }
}

/// `<Meta as Trait<Buffer>>`, for calling a property's trait methods.
fn property_trait(property: &Property, trait_name: &str, buffer: &TokenStream) -> TokenStream {
    let meta_type = &property.meta_type;
    let trait_ident = format_ident!("{trait_name}");
    quote! { <#meta_type as #trait_ident<#buffer>> }
}

fn getter(property: &Property, public: bool) -> TokenStream {
    let ident = &property.ident;
    let ty = &property.ty;
    let meta_type = &property.meta_type;
    let visibility = public.then(|| quote! { pub });
    let std_only = property.std_only_attribute();
    quote! {
        #std_only
        #visibility fn #ident(&self) -> #ty {
            crate::detail::property::read::<#meta_type, B>(&self.0)
        }
    }
}

fn setter(property: &Property, public: bool) -> TokenStream {
    let ident = format_ident!("set_{}", property.ident);
    let ty = &property.ty;
    let meta_type = &property.meta_type;
    let write = quote! { crate::detail::property::write::<#meta_type, B>(&mut self.0, value); };
    let visibility = public.then(|| quote! { pub });
    let std_only = property.std_only_attribute();
    if !property.resize {
        return quote! {
            #std_only
            #visibility fn #ident(&mut self, value: #ty) where B: crate::buffer::BufferMut {
                #write
            }
        };
    }
    let fallible_ident = format_ident!("try_{ident}");
    let resize = property_trait(property, "ResizeProperty", &quote! { B });
    quote! {
        #std_only
        #visibility fn #ident(&mut self, value: #ty)
        where
            B: crate::buffer::BufferMut + crate::buffer::BufferResize,
        {
            #resize::resize(&mut self.0, &value);
            #write
        }

        #std_only
        #visibility fn #fallible_ident(&mut self, value: #ty) -> core::result::Result<(), crate::error::BufferOverflow>
        where
            B: crate::buffer::BufferMut + crate::buffer::BufferTryResize,
        {
            #resize::try_resize(&mut self.0, &value)?;
            #write
            Ok(())
        }
    }
}

fn accessors(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    let constraint = constraint(def);
    let mut methods = TokenStream::new();
    let public = def
        .properties
        .iter()
        .filter(|p| !p.constant && !p.implement_via_trait());
    for property in public {
        if !property.writeonly {
            methods.extend(getter(property, true));
        }
        if !property.readonly {
            methods.extend(setter(property, true));
        }
    }
    quote! {
        impl<B: #constraint> #ident<B> {
            #methods
        }
    }
}

fn data_impl(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    let constraint = constraint(def);
    quote! {
        impl<B: #constraint> crate::traits::Data<B> for #ident<B> {
            fn data(&self) -> &[B::Unit] {
                use crate::traits::Size;
                &self.0.buffer()[..self.size()]
            }
        }
    }
}

fn min_size_impl(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    let constraint = constraint(def);
    let ump = proc_macro2::Literal::usize_unsuffixed(def.min_size_ump);
    let body = match def
        .min_size_bytes
        .map(proc_macro2::Literal::usize_unsuffixed)
    {
        Some(bytes) => quote! {
            match <B::Unit as crate::buffer::UnitPrivate>::UNIT_ID {
                crate::buffer::UNIT_ID_U32 => #ump,
                crate::buffer::UNIT_ID_U8 => #bytes,
                _ => unreachable!(),
            }
        },
        None => quote! { #ump },
    };
    quote! {
        impl<B: #constraint> crate::traits::MinSize<B> for #ident<B> {
            const MIN_SIZE: usize = #body;
        }
    }
}

fn buffer_access_impl(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    let constraint = constraint(def);
    quote! {
        impl<B: #constraint> crate::traits::BufferAccess<B> for #ident<B> {
            fn buffer_access(&self) -> &B {
                &self.0
            }
            fn buffer_access_mut(&mut self) -> &mut B
            where
                B: crate::buffer::BufferMut,
            {
                &mut self.0
            }
        }
    }
}

fn try_from_slice_impl(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    let (unit, generic) = unit(def);
    let buffer = quote! { &[#unit] };
    let validations = def.properties.iter().filter(|p| !p.writeonly).map(|p| {
        let meta_type = &p.meta_type;
        let std_only = p.std_only_attribute();
        quote! {
            #std_only
            crate::detail::property::validate::<#meta_type, #buffer>(&buffer)?;
        }
    });
    quote! {
        impl<'a, #generic> core::convert::TryFrom<&'a [#unit]> for #ident<&'a [#unit]> {
            type Error = crate::error::InvalidData;
            fn try_from(buffer: &'a [#unit]) -> core::result::Result<Self, Self::Error> {
                if buffer.len() < <Self as crate::traits::MinSize<&[#unit]>>::MIN_SIZE {
                    return Err(crate::error::InvalidData("Slice is too short"));
                }
                #(#validations)*
                Ok(#ident(buffer))
            }
        }
    }
}

/// The generics of a rebuffer impl from `A` to `B`, where `B` implements
/// `from_trait`.
fn rebuffer_generics(def: &MessageDef, from_trait: TokenStream) -> TokenStream {
    match def.representation {
        Representation::Ump => quote! {
            <A: crate::buffer::Ump, B: crate::buffer::Ump + crate::buffer::#from_trait<A>>
        },
        Representation::UmpOrBytes => quote! {
            <
                U: crate::buffer::Unit,
                A: crate::buffer::Buffer<Unit = U>,
                B: crate::buffer::Buffer<Unit = U> + crate::buffer::#from_trait<A>,
            >
        },
    }
}

fn rebuffer_impls(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    let constraint = constraint(def);
    let from_generics = rebuffer_generics(def, quote! { FromBuffer });
    let try_from_generics = rebuffer_generics(def, quote! { TryFromBuffer });
    let array = quote! { [<A as crate::buffer::Buffer>::Unit; SIZE] };
    quote! {
        impl #from_generics crate::traits::RebufferFrom<#ident<A>> for #ident<B> {
            fn rebuffer_from(other: #ident<A>) -> Self {
                #ident(<B as crate::buffer::FromBuffer<A>>::from_buffer(other.0))
            }
        }

        impl #try_from_generics crate::traits::TryRebufferFrom<#ident<A>> for #ident<B> {
            fn try_rebuffer_from(other: #ident<A>) -> core::result::Result<Self, crate::error::BufferOverflow> {
                Ok(#ident(<B as crate::buffer::TryFromBuffer<A>>::try_from_buffer(other.0)?))
            }
        }

        impl<const SIZE: usize, A: #constraint> crate::traits::ArrayRebufferFrom<#ident<A>> for #ident<#array> {
            fn array_rebuffer_from(other: #ident<A>) -> Self {
                use crate::traits::Data;
                let _valid = <Self as crate::traits::ArraySizeValid<SIZE, #array>>::VALID;
                let mut buffer = <#array as crate::buffer::BufferDefault>::default();
                let message_size = other.data().len();
                buffer[..message_size].copy_from_slice(other.data());
                #ident(buffer)
            }
        }
    }
}

/// Statements writing every writable property's default into
/// `buffer_ref_mut`, a `&mut` of type `buffer`.
fn initialise(def: &MessageDef, buffer: &TokenStream) -> TokenStream {
    def.properties
        .iter()
        .filter(|p| !p.readonly)
        .map(|p| {
            let meta_type = &p.meta_type;
            let std_only = p.std_only_attribute();
            quote! {
                #std_only
                crate::detail::property::write_default::<#meta_type, #buffer>(buffer_ref_mut);
            }
        })
        .collect()
}

fn constructors(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    let constraint = constraint(def);
    let initialise_b = initialise(def, &quote! { B });
    let (unit, generic) = unit(def);
    let generic = (!generic.is_empty()).then(|| quote! { , #generic });
    let array = quote! { [#unit; SIZE] };
    let initialise_array = initialise(def, &array);
    let zero_min_size = quote! {
        let size = <Self as crate::traits::MinSize<B>>::MIN_SIZE;
        for unit in &mut buffer_ref_mut.buffer_mut()[..size] {
            *unit = <<B as crate::buffer::Buffer>::Unit as crate::buffer::Unit>::zero();
        }
    };
    quote! {
        impl<B: #constraint + crate::buffer::BufferMut + crate::buffer::BufferDefault + crate::buffer::BufferResize> #ident<B> {
            /// Create a new message backed by a resizable buffer.
            pub fn new() -> #ident<B> {
                let mut buffer = <B as crate::buffer::BufferDefault>::default();
                let buffer_ref_mut = &mut buffer;
                buffer_ref_mut.resize(<Self as crate::traits::MinSize<B>>::MIN_SIZE);
                #initialise_b
                #ident::<B>(buffer)
            }
        }

        impl<B: #constraint + crate::buffer::BufferMut + crate::buffer::BufferResize> #ident<B> {
            /// Create a new message backed by the provided resizable buffer.
            /// The provided buffer will be zeroed at initialization.
            pub fn new_with_buffer(mut buffer: B) -> #ident<B> {
                let buffer_ref_mut = &mut buffer;
                buffer_ref_mut.resize(<Self as crate::traits::MinSize<B>>::MIN_SIZE);
                #zero_min_size
                #initialise_b
                #ident::<B>(buffer)
            }
        }

        impl<B: #constraint + crate::buffer::BufferMut + crate::buffer::BufferTryResize> #ident<B> {
            /// Create a new message backed by the provided buffer.
            /// The provided buffer will be zeroed at initialization.
            pub fn try_new_with_buffer(mut buffer: B) -> Result<#ident<B>, crate::error::BufferOverflow> {
                let buffer_ref_mut = &mut buffer;
                buffer_ref_mut.try_resize(<Self as crate::traits::MinSize<B>>::MIN_SIZE)?;
                #zero_min_size
                #initialise_b
                Ok(#ident::<B>(buffer))
            }
        }

        impl<const SIZE: usize #generic> #ident<#array> {
            /// Create a new message backed by a simple array type buffer.
            ///
            /// Note: this constructor will fail to compile for `SIZE` values
            /// which are smaller than the minimum representable message size.
            pub fn new() -> #ident<#array> {
                let _valid = <Self as crate::traits::ArraySizeValid<SIZE, #array>>::VALID;
                let mut buffer = [<#unit as crate::buffer::Unit>::zero(); SIZE];
                let buffer_ref_mut = &mut buffer;
                #initialise_array
                #ident(buffer)
            }
        }

        impl<B: #constraint + crate::buffer::BufferMut + crate::buffer::BufferDefault + crate::buffer::BufferTryResize> #ident<B> {
            /// Create a new message backed by a buffer with fallible resize.
            pub fn try_new() -> core::result::Result<#ident<B>, crate::error::BufferOverflow> {
                let mut buffer = <B as crate::buffer::BufferDefault>::default();
                buffer.try_resize(<Self as crate::traits::MinSize<B>>::MIN_SIZE)?;
                let buffer_ref_mut = &mut buffer;
                #initialise_b
                Ok(#ident::<B>(buffer))
            }
        }
    }
}

fn size_impl(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    let constraint = constraint(def);
    quote! {
        impl<B: #constraint> crate::traits::Size<B> for #ident<B> {
            fn size(&self) -> usize {
                <Self as crate::traits::MinSize<B>>::MIN_SIZE
            }
        }
    }
}

fn grouped_and_channeled_impls(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    let constraint = constraint(def);
    let mut tokens = TokenStream::new();
    if let Some(group) = def.properties.iter().find(|p| p.is_group()) {
        let (getter, setter) = (getter(group, false), setter(group, false));
        tokens.extend(quote! {
            impl<B: crate::buffer::Ump> crate::traits::Grouped<B> for #ident<B> {
                #getter
                #setter
            }
        });
    }
    if let Some(channel) = def.properties.iter().find(|p| p.is_channel()) {
        let (getter, setter) = (getter(channel, false), setter(channel, false));
        tokens.extend(quote! {
            impl<B: #constraint> crate::traits::Channeled<B> for #ident<B> {
                #getter
                #setter
            }
        });
    }
    tokens
}

/// Statements copying every read-write property from `other` into `buffer`,
/// of type `target`.
fn convert_properties(def: &MessageDef, target: &TokenStream) -> TokenStream {
    def.properties
        .iter()
        .filter(|p| !p.readonly && !p.writeonly)
        .map(|p| {
            let meta_type = &p.meta_type;
            let std_only = p.std_only_attribute();
            quote! {
                #std_only
                crate::detail::property::write::<#meta_type, #target>(
                    &mut buffer,
                    crate::detail::property::read::<#meta_type, A>(&other.0),
                );
            }
        })
        .collect()
}

/// One direction of conversion between the UMP and byte forms.
struct Conversion {
    from_bound: TokenStream,
    to_bound: TokenStream,
    to_unit: TokenStream,
    infallible: Ident,
    fallible: Ident,
}

fn conversion_impls(def: &MessageDef) -> TokenStream {
    let has_bytes = def.representation == Representation::UmpOrBytes;
    // NOTE: sysex messages convert through hand-written impls.
    let sysex = def.properties.iter().any(Property::is_sysex_payload);
    if !has_bytes || sysex {
        return TokenStream::new();
    }
    let from_bytes = Conversion {
        from_bound: quote! { crate::buffer::Bytes },
        to_bound: quote! { crate::buffer::Ump },
        to_unit: quote! { u32 },
        infallible: format_ident!("from_bytes"),
        fallible: format_ident!("try_from_bytes"),
    };
    let from_ump = Conversion {
        from_bound: quote! { crate::buffer::Ump },
        to_bound: quote! { crate::buffer::Bytes },
        to_unit: quote! { u8 },
        infallible: format_ident!("from_ump"),
        fallible: format_ident!("try_from_ump"),
    };
    let mut tokens = conversion(def, &from_bytes);
    tokens.extend(conversion(def, &from_ump));
    tokens
}

fn conversion(def: &MessageDef, c: &Conversion) -> TokenStream {
    let ident = &def.ident;
    let Conversion {
        from_bound,
        to_bound,
        to_unit,
        infallible,
        fallible,
    } = c;
    let pascal = |method: &Ident| {
        let name = crate::naming::pascal_case(&method.to_string());
        format_ident!("{name}")
    };
    let (infallible_trait, fallible_trait) = (pascal(infallible), pascal(fallible));
    let convert = convert_properties(def, &quote! { B });
    let array = quote! { [#to_unit; SIZE] };
    let convert_array = convert_properties(def, &array);
    let mut tokens = quote! {
        impl<
                A: #from_bound,
                B: #to_bound + crate::buffer::BufferMut + crate::buffer::BufferDefault + crate::buffer::BufferResize,
            > crate::traits::#infallible_trait<#ident<A>> for #ident<B>
        {
            fn #infallible(other: #ident<A>) -> Self {
                let mut buffer = <B as crate::buffer::BufferDefault>::default();
                buffer.resize(<#ident<B> as crate::traits::MinSize<B>>::MIN_SIZE);
                #convert
                Self(buffer)
            }
        }

        impl<
                A: #from_bound,
                B: #to_bound + crate::buffer::BufferMut + crate::buffer::BufferDefault + crate::buffer::BufferTryResize,
            > crate::traits::#fallible_trait<#ident<A>> for #ident<B>
        {
            fn #fallible(other: #ident<A>) -> core::result::Result<Self, crate::error::BufferOverflow> {
                let mut buffer = <B as crate::buffer::BufferDefault>::default();
                buffer.try_resize(<#ident<B> as crate::traits::MinSize<B>>::MIN_SIZE)?;
                #convert
                Ok(Self(buffer))
            }
        }
    };
    if def.fixed_size {
        tokens.extend(quote! {
            impl<const SIZE: usize, A: #from_bound> crate::traits::#infallible_trait<#ident<A>> for #ident<#array> {
                fn #infallible(other: #ident<A>) -> Self {
                    let _valid = <Self as crate::traits::ArraySizeValid<SIZE, #array>>::VALID;
                    let mut buffer = <#array as crate::buffer::BufferDefault>::default();
                    #convert_array
                    Self(buffer)
                }
            }
        });
    }
    tokens
}

fn packets_impl(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    quote! {
        impl<B: crate::buffer::Ump> crate::Packets for #ident<B> {
            fn packets(&self) -> crate::PacketsIterator<'_> {
                use crate::traits::Data;
                crate::PacketsIterator(
                    self.data().chunks_exact(<Self as crate::traits::MinSize<B>>::MIN_SIZE),
                )
            }
        }
    }
}

/// `Name([0x...., ...])`, the message's whole buffer in hex.
fn debug_impl(def: &MessageDef) -> TokenStream {
    let ident = &def.ident;
    let constraint = constraint(def);
    let name = ident.to_string();
    quote! {
        impl<B: #constraint> core::fmt::Debug for #ident<B> {
            fn fmt(&self, fmt: &mut core::fmt::Formatter) -> core::result::Result<(), core::fmt::Error> {
                crate::detail::debug::fmt_units(fmt, #name, crate::buffer::Buffer::buffer(&self.0))
            }
        }
    }
}

fn via_impls(def: &MessageDef, via: &TokenStream) -> TokenStream {
    let ident = &def.ident;
    let mut tokens = quote! {
        impl<B: crate::buffer::Ump> core::convert::From<#ident<B>> for crate::UmpMessage<B> {
            fn from(value: #ident<B>) -> Self {
                #via::from(value).into()
            }
        }
    };
    if def.representation == Representation::UmpOrBytes {
        tokens.extend(quote! {
            impl<B: crate::buffer::Bytes> core::convert::From<#ident<B>> for crate::BytesMessage<B> {
                fn from(value: #ident<B>) -> Self {
                    #via::from(value).into()
                }
            }
        });
    }
    tokens
}
