//! Enums over a set of messages: a group's aggregate, and the crate's
//! `UmpMessage` and `BytesMessage`.

use crate::{
    bindings::{AggregateBinding, AggregateTrait},
    naming::type_ident,
    property::Representation,
};
use midi2_spec::model::{Group, Literal, Message, Spec};
use proc_macro2::{Ident, TokenStream};
use quote::quote;

/// One variant of an aggregate enum.
pub struct Variant {
    pub ident: Ident,
    /// The variant's type, without its buffer parameter.
    pub ty: TokenStream,
    /// A `#[cfg(...)]` gating the variant.
    pub cfg: TokenStream,
}

/// An aggregate enum.
pub struct Aggregate {
    pub ident: Ident,
    pub docs: Vec<String>,
    pub variants: Vec<Variant>,
    pub representation: Representation,
    /// `Bytes` for an enum only of byte forms.
    pub bytes_only: bool,
    pub non_exhaustive: bool,
    pub cfg: TokenStream,
    pub traits: Vec<AggregateTrait>,
}

/// A group's aggregate enum, with its dispatching `TryFrom`.
pub fn group_aggregate(spec: &Spec, group: &Group, binding: &AggregateBinding) -> TokenStream {
    let representation = match group.messages.iter().all(|m| m.bytes.is_some()) {
        true => Representation::UmpOrBytes,
        false => Representation::Ump,
    };
    let aggregate = Aggregate {
        ident: type_ident(&group.id),
        docs: vec![format!(" Any of the {}.", group.title)],
        variants: group
            .messages
            .iter()
            .map(|m| Variant {
                ident: type_ident(&m.id),
                ty: {
                    let ty = type_ident(&m.id);
                    quote! { #ty }
                },
                cfg: TokenStream::new(),
            })
            .collect(),
        representation,
        bytes_only: false,
        non_exhaustive: binding.non_exhaustive,
        cfg: TokenStream::new(),
        traits: binding.traits.to_vec(),
    };
    let mut tokens = generate(&aggregate);
    tokens.extend(try_from_impl(
        spec,
        group,
        &aggregate,
        binding.unknown_error,
    ));
    tokens
}

/// The enum and its trait impls.
pub fn generate(aggregate: &Aggregate) -> TokenStream {
    let Aggregate { ident, cfg, .. } = aggregate;
    let constraint = constraint(aggregate);
    let docs = aggregate.docs.iter().map(|doc| quote! { #[doc = #doc] });
    let non_exhaustive = aggregate
        .non_exhaustive
        .then(|| quote! { #[non_exhaustive] });
    let variants = aggregate.variants.iter().map(|v| {
        let Variant { ident, ty, cfg } = v;
        quote! { #cfg #ident(#ty<B>), }
    });
    let mut tokens = quote! {
        #(#docs)*
        #[derive(derive_more::From, Clone, Copy, Debug, PartialEq, Eq)]
        #non_exhaustive
        #cfg
        pub enum #ident<B: #constraint> {
            #(#variants)*
        }
    };
    for t in &aggregate.traits {
        let item = trait_impl(aggregate, *t);
        tokens.extend(quote! { #cfg #item });
    }
    tokens
}

fn constraint(aggregate: &Aggregate) -> TokenStream {
    match (aggregate.bytes_only, aggregate.representation) {
        (true, _) => quote! { crate::buffer::Bytes },
        (false, Representation::UmpOrBytes) => quote! { crate::buffer::Buffer },
        (false, Representation::Ump) => quote! { crate::buffer::Ump },
    }
}

/// `match` arms applying `body` to each variant's message, bound as `m`.
fn arms(aggregate: &Aggregate, body: impl Fn(&Ident) -> TokenStream) -> TokenStream {
    let ident = &aggregate.ident;
    aggregate
        .variants
        .iter()
        .map(|v| {
            let (variant, cfg) = (&v.ident, &v.cfg);
            let body = body(variant);
            quote! { #cfg #ident::#variant(m) => #body, }
        })
        .collect()
}

fn trait_impl(aggregate: &Aggregate, t: AggregateTrait) -> TokenStream {
    use AggregateTrait::*;
    let ident = &aggregate.ident;
    let constraint = constraint(aggregate);
    match t {
        Data => {
            let arms = arms(aggregate, |_| quote! { crate::traits::Data::data(m) });
            quote! {
                impl<B: #constraint + crate::buffer::Contiguous> crate::traits::Data<B> for #ident<B> {
                    fn data(&self) -> &[B::Unit] {
                        match self { #arms }
                    }
                }
            }
        }
        Packets => {
            let arms = arms(aggregate, |_| quote! { crate::Packets::packets(m) });
            quote! {
                impl<B: crate::buffer::Ump> crate::Packets for #ident<B> {
                    type Buffer = B;
                    fn packets(&self) -> crate::PacketsIterator<'_, B> {
                        match self { #arms }
                    }
                }
            }
        }
        Grouped => {
            let read = arms(aggregate, |_| quote! { crate::traits::Grouped::group(m) });
            let write = arms(
                aggregate,
                |_| quote! { crate::traits::Grouped::set_group(m, group) },
            );
            quote! {
                impl<B: crate::buffer::Ump> crate::traits::Grouped<B> for #ident<B> {
                    fn group(&self) -> crate::ux::u4 {
                        match self { #read }
                    }
                    fn set_group(&mut self, group: crate::ux::u4) where B: crate::buffer::BufferMut {
                        match self { #write }
                    }
                }
            }
        }
        Channeled => {
            let read = arms(
                aggregate,
                |_| quote! { crate::traits::Channeled::channel(m) },
            );
            let write = arms(
                aggregate,
                |_| quote! { crate::traits::Channeled::set_channel(m, channel) },
            );
            quote! {
                impl<B: #constraint> crate::traits::Channeled<B> for #ident<B> {
                    fn channel(&self) -> crate::ux::u4 {
                        match self { #read }
                    }
                    fn set_channel(&mut self, channel: crate::ux::u4) where B: crate::buffer::BufferMut {
                        match self { #write }
                    }
                }
            }
        }
        FromBytes => conversion(
            aggregate,
            quote! { Bytes },
            quote! { Ump },
            quote! { FromBytes },
            quote! { from_bytes },
            false,
        ),
        FromUmp => conversion(
            aggregate,
            quote! { Ump },
            quote! { Bytes },
            quote! { FromUmp },
            quote! { from_ump },
            false,
        ),
        TryFromBytes => conversion(
            aggregate,
            quote! { Bytes },
            quote! { Ump },
            quote! { TryFromBytes },
            quote! { try_from_bytes },
            true,
        ),
        TryFromUmp => conversion(
            aggregate,
            quote! { Ump },
            quote! { Bytes },
            quote! { TryFromUmp },
            quote! { try_from_ump },
            true,
        ),
        RebufferFrom => rebuffer(aggregate, false),
        TryRebufferFrom => rebuffer(aggregate, true),
        RebufferFromArray => {
            let arms = arms(aggregate, |variant| {
                quote! { #ident::#variant(crate::traits::ArrayRebufferFrom::array_rebuffer_from(m)) }
            });
            let array = quote! { [<B as crate::buffer::Buffer>::Unit; SIZE] };
            quote! {
                impl<const SIZE: usize, B: #constraint> crate::traits::ArrayRebufferFrom<#ident<B>> for #ident<#array> {
                    fn array_rebuffer_from(other: #ident<B>) -> Self {
                        match other { #arms }
                    }
                }
            }
        }
    }
}

fn conversion(
    aggregate: &Aggregate,
    from: TokenStream,
    to: TokenStream,
    trait_ident: TokenStream,
    method: TokenStream,
    fallible: bool,
) -> TokenStream {
    let ident = &aggregate.ident;
    let (resize, question, result) = match fallible {
        true => (
            quote! { BufferTryResize },
            quote! { ? },
            quote! { core::result::Result<Self, crate::error::BufferOverflow> },
        ),
        false => (quote! { BufferResize }, TokenStream::new(), quote! { Self }),
    };
    let arms = arms(aggregate, |variant| {
        quote! { #ident::#variant(crate::traits::#trait_ident::#method(m)#question) }
    });
    let ok = wrap_ok(fallible, quote! { match other { #arms } });
    quote! {
        impl<
                A: crate::buffer::#from,
                B: crate::buffer::#to + crate::buffer::BufferDefault + crate::buffer::BufferMut + crate::buffer::#resize,
            > crate::traits::#trait_ident<#ident<A>> for #ident<B>
        {
            fn #method(other: #ident<A>) -> #result {
                #ok
            }
        }
    }
}

fn rebuffer(aggregate: &Aggregate, fallible: bool) -> TokenStream {
    let ident = &aggregate.ident;
    let (trait_ident, method, copy_trait, question, result) = match fallible {
        true => (
            quote! { TryRebufferFrom },
            quote! { try_rebuffer_from },
            quote! { TryCopyFrom },
            quote! { ? },
            quote! { core::result::Result<Self, crate::error::BufferOverflow> },
        ),
        false => (
            quote! { RebufferFrom },
            quote! { rebuffer_from },
            quote! { CopyFrom },
            TokenStream::new(),
            quote! { Self },
        ),
    };
    let generics = match (aggregate.bytes_only, aggregate.representation) {
        (true, _) => quote! {
            <A: crate::buffer::Bytes, B: crate::buffer::Bytes + crate::buffer::#copy_trait<A>>
        },
        (false, Representation::Ump) => quote! {
            <A: crate::buffer::Ump, B: crate::buffer::Ump + crate::buffer::#copy_trait<A>>
        },
        (false, Representation::UmpOrBytes) => quote! {
            <
                U: crate::buffer::Unit,
                A: crate::buffer::Buffer<Unit = U>,
                B: crate::buffer::Buffer<Unit = U> + crate::buffer::#copy_trait<A>,
            >
        },
    };
    let arms = arms(aggregate, |variant| {
        quote! { #ident::#variant(crate::traits::#trait_ident::#method(m)#question) }
    });
    let ok = wrap_ok(fallible, quote! { match other { #arms } });
    quote! {
        impl #generics crate::traits::#trait_ident<#ident<A>> for #ident<B> {
            fn #method(other: #ident<A>) -> #result {
                #ok
            }
        }
    }
}

/// `expression`, wrapped in `Ok` if `fallible`.
fn wrap_ok(fallible: bool, expression: TokenStream) -> TokenStream {
    match fallible {
        true => quote! { Ok(#expression) },
        false => expression,
    }
}

/// The message's dispatch key: its dispatch fields' constants, concatenated.
fn dispatch_key(spec: &Spec, group: &Group, message: &Message) -> u64 {
    group.dispatch.iter().fold(0, |key, id| {
        let field = message.field(id).expect("Dispatch fields exist");
        let value = match field.constant().expect("Dispatch fields are constant") {
            Literal::Int(value) => *value,
            Literal::Enum { enum_ref, value } => {
                spec.resolve(enum_ref)
                    .and_then(|e| e.value(value))
                    .expect("Resolves")
                    .value
            }
        };
        (key << field.bits) | value
    })
}

/// An expression reading the dispatch key from `units`, a slice of `unit`.
fn read_key(fields: &[&midi2_spec::model::Field], units: &TokenStream, bytes: bool) -> TokenStream {
    let parts = fields.iter().map(|f| {
        let (index, lsb) = match bytes {
            true => (f.byte(), f.byte_lsb()),
            false => (f.word(), f.lsb()),
        };
        let (index, lsb) = (
            proc_macro2::Literal::u32_unsuffixed(index),
            proc_macro2::Literal::u32_unsuffixed(lsb),
        );
        let mask = proc_macro2::Literal::u32_unsuffixed((1u32 << f.bits) - 1);
        let unit = match bytes {
            true => quote! { u32::from(#units[#index]) },
            false => quote! { #units[#index] },
        };
        quote! { (#unit >> #lsb) & #mask }
    });
    let mut key: Option<TokenStream> = None;
    for (part, field) in parts.zip(fields) {
        let bits = proc_macro2::Literal::u32_unsuffixed(field.bits);
        key = Some(match key {
            None => part,
            Some(key) => quote! { ((#key) << #bits) | (#part) },
        });
    }
    key.expect("A group has dispatch fields")
}

fn try_from_impl(spec: &Spec, group: &Group, aggregate: &Aggregate, unknown: &str) -> TokenStream {
    let ident = &aggregate.ident;
    let first = &group.messages[0];
    let ump_fields: Vec<_> = group
        .dispatch
        .iter()
        .map(|id| first.field(id).expect("Dispatch field"))
        .collect();
    for field in &ump_fields {
        assert_eq!(
            field.word(),
            0,
            "Dispatch field `{}` is in the first word",
            field.id
        );
    }
    let arms = group
        .messages
        .iter()
        .zip(&aggregate.variants)
        .map(|(m, v)| {
            let key = proc_macro2::Literal::u64_unsuffixed(dispatch_key(spec, group, m));
            let (variant, ty) = (&v.ident, &v.ty);
            quote! { #key => #ident::#variant(#ty::try_from_buffer(buffer)?), }
        });
    let ump_key = read_key(&ump_fields, &quote! { words }, false);
    let key = match aggregate.representation {
        Representation::Ump => quote! {
            let words = crate::buffer::Buffer::chunk(&buffer, 0);
            #ump_key
        },
        Representation::UmpOrBytes => {
            let bytes = first.bytes.as_ref().expect("Every message has a byte form");
            let byte_fields: Vec<_> = group
                .dispatch
                .iter()
                .map(|id| {
                    bytes
                        .fields
                        .iter()
                        .find(|f| &f.id == id)
                        .expect("Byte form dispatch field")
                })
                .collect();
            let bytes_key = read_key(&byte_fields, &quote! { bytes }, true);
            quote! {
                let first = crate::buffer::Buffer::chunk(&buffer, 0);
                match <B::Unit as crate::buffer::UnitPrivate>::UNIT_ID {
                    crate::buffer::UNIT_ID_U32 => {
                        let words = <B::Unit as crate::buffer::UnitPrivate>::specialise_buffer_u32(first);
                        #ump_key
                    }
                    crate::buffer::UNIT_ID_U8 => {
                        let bytes = <B::Unit as crate::buffer::UnitPrivate>::specialise_buffer_u8(first);
                        #bytes_key
                    }
                    _ => unreachable!(),
                }
            }
        }
    };
    let constraint = constraint(aggregate);
    let try_from = |generics: TokenStream, buffer: TokenStream| {
        quote! {
            impl<#generics> core::convert::TryFrom<#buffer> for #ident<#buffer> {
                type Error = crate::error::InvalidData;
                fn try_from(buffer: #buffer) -> core::result::Result<Self, Self::Error> {
                    Self::try_from_buffer(buffer)
                }
            }
        }
    };
    let unit = match aggregate.representation {
        Representation::Ump => quote! { u32 },
        Representation::UmpOrBytes => quote! { U },
    };
    let generic = match aggregate.representation {
        Representation::Ump => TokenStream::new(),
        Representation::UmpOrBytes => quote! { , U: crate::buffer::Unit },
    };
    let from_slice = try_from(quote! { 'a #generic }, quote! { &'a [#unit] });
    let from_chunks = try_from(quote! { 'a, 'b }, quote! { &'a [&'b [u32]] });
    let from_chunks_mut = try_from(quote! { 'a, 'b }, quote! { &'a mut [&'b mut [u32]] });
    let arms = arms.collect::<Vec<_>>();
    quote! {
        impl<B: #constraint> #ident<B> {
            /// Wrap `buffer` as whichever message it holds, if it holds a valid one.
            ///
            /// `buffer` can be of any buffer type, contiguous or chunked: see the
            /// [buffer module docs](crate::buffer).
            ///
            /// # Errors
            ///
            /// Returns [`InvalidData`](crate::error::InvalidData) if `buffer` doesn't hold a valid
            /// message of the group.
            pub fn try_from_buffer(buffer: B) -> core::result::Result<Self, crate::error::InvalidData> {
                if crate::detail::units::len(&buffer) == 0 {
                    return Err(crate::error::InvalidData("Slice is too short"));
                }
                let key = { #key };
                Ok(match key {
                    #(#arms)*
                    _ => return Err(crate::error::InvalidData(#unknown)),
                })
            }
        }

        #from_slice
        #from_chunks
        #from_chunks_mut
    }
}
