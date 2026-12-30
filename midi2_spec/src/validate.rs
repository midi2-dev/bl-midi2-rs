//! Checks a loaded description against the profile in the crate's README.

use crate::{
    load::Cases,
    model::{
        BytesForm, BytesSize, DerivedKind, Enum, EnumRef, Error, Field, FieldKind, Group, Literal,
        Message, Size, Spec, Valid,
    },
};
use std::collections::HashSet;

/// Fails with the first rule `spec` breaks. `cases` holds each group's
/// `switch-on` cases, in the order of `spec.groups`.
pub fn validate(spec: &Spec, cases: &[Cases]) -> Result<(), Error> {
    for e in &spec.common_enums {
        check_enum(e).map_err(|m| error("common", format!("enums/{}", e.id), m))?;
    }
    for (group, cases) in spec.groups.iter().zip(cases) {
        check_group(spec, group, cases)?;
    }
    Ok(())
}

/// An error in `file` at `path`.
fn error(file: &str, path: String, message: String) -> Error {
    Error {
        file: file.to_owned(),
        path,
        message,
    }
}

/// Checks a group, its enumerations and its messages.
fn check_group(spec: &Spec, group: &Group, cases: &Cases) -> Result<(), Error> {
    for e in &group.enums {
        check_enum(e).map_err(|m| error(&group.id, format!("enums/{}", e.id), m))?;
    }
    for message in &group.messages {
        let at = |m| error(&group.id, format!("types/{}", message.id), m);
        check_message(spec, message).map_err(at)?;
        check_dispatch_fields(spec, group, message).map_err(at)?;
        if let Some(form) = &message.bytes {
            check_bytes_form(message, form)
                .map_err(|m| error(&group.id, format!("types/{}", form.id), m))?;
        }
    }
    check_cases(spec, group, cases).map_err(|m| error(&group.id, "seq/0/type/cases".into(), m))
}

/// Checks an enumeration's values are unique and it has at most one default.
fn check_enum(e: &Enum) -> Result<(), String> {
    unique(e.values.iter().map(|v| v.value), "value")?;
    unique(e.values.iter().map(|v| v.id.as_str()), "id")?;
    let defaults = e.values.iter().filter(|v| v.default).count();
    if defaults > 1 {
        return Err(format!("{defaults} values are marked `-midi2-default`"));
    }
    Ok(())
}

/// Fails if `items` holds a duplicate.
fn unique<T: Eq + std::hash::Hash + core::fmt::Debug>(
    items: impl Iterator<Item = T>,
    what: &str,
) -> Result<(), String> {
    let mut seen = HashSet::new();
    for item in items {
        if !seen.insert(format!("{item:?}")) {
            return Err(format!("Duplicate {what} {item:?}"));
        }
    }
    Ok(())
}

/// Checks a message's layout, fields and derived values.
fn check_message(spec: &Spec, message: &Message) -> Result<(), String> {
    check_packet_bits(message)?;
    unique(
        message
            .fields
            .iter()
            .map(|f| f.id.as_str())
            .chain(message.derived.iter().map(|d| d.id.as_str())),
        "id",
    )?;
    for field in &message.fields {
        check_field(spec, field).map_err(|m| format!("Field `{}`: {m}", field.id))?;
    }
    check_format_field(spec, message)?;
    check_derived(spec, message)?;
    check_hidden_fields_are_used(message)
}

/// Checks the fields fill exactly one packet.
fn check_packet_bits(message: &Message) -> Result<(), String> {
    let bits: u32 = message.fields.iter().map(|f| f.bits).sum();
    let expected = message.size.packet_words() * 32;
    if bits == expected {
        Ok(())
    } else {
        Err(format!(
            "The fields are {bits} bits, but a packet is {expected}"
        ))
    }
}

/// Checks one field of a UMP form.
fn check_field(spec: &Spec, field: &Field) -> Result<(), String> {
    let is_integer = matches!(
        field.kind,
        FieldKind::Bool | FieldKind::Uint | FieldKind::Enum(_)
    );
    if is_integer && field.word() != (field.offset + field.bits - 1) / 32 {
        return Err("crosses a 32-bit word boundary".to_owned());
    }
    if field.is_reserved() {
        check_reserved(field)?;
    }
    if let FieldKind::Enum(enum_ref) = &field.kind {
        let e = resolve(spec, enum_ref)?;
        if let Some(absent) = &field.absent {
            check_enum_has(e, absent)?;
        }
    }
    if let Some(valid) = &field.valid {
        check_valid(spec, field, valid)?;
    }
    Ok(())
}

/// Checks a reserved field is a plain integer without constraints.
fn check_reserved(field: &Field) -> Result<(), String> {
    if field.valid.is_some() {
        return Err("reserved fields have no `valid`: receivers ignore them".to_owned());
    }
    if field.hidden {
        return Err("reserved fields are not `-midi2-hidden`".to_owned());
    }
    if !matches!(field.kind, FieldKind::Bool | FieldKind::Uint) {
        return Err("reserved fields are plain integers".to_owned());
    }
    Ok(())
}

/// Checks a field's `valid` fits its width and names existing enum values.
fn check_valid(spec: &Spec, field: &Field, valid: &Valid) -> Result<(), String> {
    match valid {
        Valid::Eq(literal) => {
            let value = literal_value(spec, literal)?;
            check_fits(field, value)
        }
        Valid::Range { min, max } => {
            if let (Some(min), Some(max)) = (min, max) {
                if min > max {
                    return Err(format!("`valid` range {min}..={max} is empty"));
                }
            }
            max.map_or(Ok(()), |max| check_fits(field, max))
        }
    }
}

/// Checks `value` fits in the field's width.
fn check_fits(field: &Field, value: u64) -> Result<(), String> {
    if field.bits < 64 && value >> field.bits != 0 {
        return Err(format!("{value:#x} does not fit in {} bits", field.bits));
    }
    Ok(())
}

/// The integer value of a literal.
fn literal_value(spec: &Spec, literal: &Literal) -> Result<u64, String> {
    match literal {
        Literal::Int(value) => Ok(*value),
        Literal::Enum { enum_ref, value } => {
            let e = resolve(spec, enum_ref)?;
            check_enum_has(e, value)?;
            Ok(e.value(value).map(|v| v.value).unwrap_or_default())
        }
    }
}

/// The enumeration a reference names.
fn resolve<'a>(spec: &'a Spec, enum_ref: &EnumRef) -> Result<&'a Enum, String> {
    spec.resolve(enum_ref)
        .ok_or_else(|| format!("No enum `{}::{}`", enum_ref.file, enum_ref.id))
}

/// Fails unless `e` has a value with id `id`.
fn check_enum_has(e: &Enum, id: &str) -> Result<(), String> {
    match e.value(id) {
        Some(_) => Ok(()),
        None => Err(format!("Enum `{}` has no value `{id}`", e.id)),
    }
}

/// Checks a repeated message names its format field, and a fixed one doesn't.
fn check_format_field(spec: &Spec, message: &Message) -> Result<(), String> {
    match (message.size, &message.format_field) {
        (Size::Repeated { .. }, None) => {
            Err("Repeated messages name their `-midi2-format` field".to_owned())
        }
        (Size::Fixed { .. }, Some(_)) => {
            Err("Only repeated messages have a `-midi2-format` field".to_owned())
        }
        (Size::Repeated { .. }, Some(id)) => {
            let field = field(message, id)?;
            let packet_format = EnumRef {
                file: "common".to_owned(),
                id: "packet_format".to_owned(),
            };
            resolve(spec, &packet_format)?;
            match &field.kind {
                FieldKind::Enum(e) if *e == packet_format => Ok(()),
                _ => Err(format!("`{id}` is not a `common::packet_format`")),
            }
        }
        (Size::Fixed { .. }, None) => Ok(()),
    }
}

/// The message's field with id `id`.
fn field<'a>(message: &'a Message, id: &str) -> Result<&'a Field, String> {
    message.field(id).ok_or_else(|| format!("No field `{id}`"))
}

/// Checks each derived value's references.
fn check_derived(spec: &Spec, message: &Message) -> Result<(), String> {
    for derived in &message.derived {
        let at = |m: String| format!("Derived value `{}`: {m}", derived.id);
        match &derived.kind {
            DerivedKind::Field(id) => field(message, id).map(|_| ()),
            DerivedKind::Concat(ids) | DerivedKind::Array(ids) => check_parts(message, ids),
            DerivedKind::Union {
                discriminant,
                payload,
                absent,
            } => check_union(spec, message, discriminant, payload, absent.as_deref()),
        }
        .map_err(at)?;
        if let Some(optional) = &derived.optional {
            let selector = field(message, &optional.selector).map_err(at)?;
            for literal in [&optional.present, &optional.absent] {
                let value = literal_value(spec, literal).map_err(at)?;
                check_fits(selector, value).map_err(at)?;
            }
        }
    }
    Ok(())
}

/// Checks the parts of a concatenation or array exist and are integers.
fn check_parts(message: &Message, ids: &[String]) -> Result<(), String> {
    if ids.len() < 2 {
        return Err("needs two or more parts".to_owned());
    }
    for id in ids {
        if field(message, id)?.kind != FieldKind::Uint {
            return Err(format!("part `{id}` is not an unsigned integer"));
        }
    }
    Ok(())
}

/// Checks a union's discriminant is an enum field holding its absent value.
fn check_union(
    spec: &Spec,
    message: &Message,
    discriminant: &str,
    payload: &str,
    absent: Option<&str>,
) -> Result<(), String> {
    field(message, payload)?;
    let FieldKind::Enum(enum_ref) = &field(message, discriminant)?.kind else {
        return Err(format!("discriminant `{discriminant}` is not an enum"));
    };
    let e = resolve(spec, enum_ref)?;
    absent.map_or(Ok(()), |absent| check_enum_has(e, absent))
}

/// Checks every hidden field feeds a derived value.
fn check_hidden_fields_are_used(message: &Message) -> Result<(), String> {
    let used: HashSet<&str> = message
        .derived
        .iter()
        .flat_map(|d| derived_inputs(&d.kind).chain(d.optional.iter().map(|o| o.selector.as_str())))
        .collect();
    for field in message.fields.iter().filter(|f| f.hidden) {
        if !used.contains(field.id.as_str()) {
            return Err(format!(
                "Hidden field `{}` feeds no derived value",
                field.id
            ));
        }
    }
    Ok(())
}

/// The fields a derived value is built from.
fn derived_inputs(kind: &DerivedKind) -> Box<dyn Iterator<Item = &str> + '_> {
    match kind {
        DerivedKind::Field(id) => Box::new(core::iter::once(id.as_str())),
        DerivedKind::Concat(ids) | DerivedKind::Array(ids) => {
            Box::new(ids.iter().map(String::as_str))
        }
        DerivedKind::Union {
            discriminant,
            payload,
            ..
        } => Box::new([discriminant.as_str(), payload.as_str()].into_iter()),
    }
}

/// Checks each dispatch field is a constant of the message.
fn check_dispatch_fields(spec: &Spec, group: &Group, message: &Message) -> Result<(), String> {
    dispatch_key(spec, group, message).map(|_| ())
}

/// The value a group's `switch-on` takes for `message`: its dispatch fields'
/// constants, concatenated most significant first.
fn dispatch_key(spec: &Spec, group: &Group, message: &Message) -> Result<u64, String> {
    let mut key = 0;
    for id in &group.dispatch {
        let field = field(message, id)?;
        let constant = field
            .constant()
            .ok_or_else(|| format!("Dispatch field `{id}` has no constant `valid`"))?;
        key = (key << field.bits) | literal_value(spec, constant)?;
    }
    Ok(key)
}

/// Checks a group's `switch-on` has one case per message, keyed by the
/// message's dispatch constants.
fn check_cases(spec: &Spec, group: &Group, cases: &Cases) -> Result<(), String> {
    if group.dispatch.is_empty() {
        return match group.messages.as_slice() {
            [_] => Ok(()),
            _ => Err("A group of several messages needs `-midi2-dispatch`".to_owned()),
        };
    }
    unique(cases.iter().map(|(key, _)| *key), "case")?;
    unique(cases.iter().map(|(_, ty)| ty.as_str()), "case type")?;
    if cases.len() != group.messages.len() {
        return Err(format!(
            "{} cases for {} messages",
            cases.len(),
            group.messages.len()
        ));
    }
    for (key, ty) in cases {
        let message = group
            .messages
            .iter()
            .find(|m| m.id == *ty)
            .ok_or_else(|| format!("Case {key:#x}: no message `{ty}`"))?;
        let expected = dispatch_key(spec, group, message)?;
        if *key != expected {
            return Err(format!(
                "Case {key:#x} for `{ty}`, but its dispatch fields make {expected:#x}"
            ));
        }
    }
    Ok(())
}

/// Checks a byte form's size, and that its fields match the UMP form's.
fn check_bytes_form(message: &Message, form: &BytesForm) -> Result<(), String> {
    let bits: u32 = form.fields.iter().map(|f| f.bits).sum();
    if let BytesSize::Fixed(bytes) = form.size {
        if bits != bytes * 8 {
            return Err(format!(
                "The fields are {bits} bits, but the form is {bytes} bytes"
            ));
        }
    }
    let carries_data = |f: &&Field| !f.is_reserved() && f.constant().is_none();
    for field in form.fields.iter().filter(carries_data) {
        let ump = message
            .field(&field.id)
            .ok_or_else(|| format!("Field `{}` is not a field of `{}`", field.id, message.id))?;
        let same_width = ump.bits == field.bits || field.bits == 0;
        if !same_width {
            return Err(format!(
                "Field `{}` is {} bits, but {} in `{}`",
                field.id, field.bits, ump.bits, message.id
            ));
        }
    }
    Ok(())
}
