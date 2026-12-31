//! Loads the `.ksy` files into the [model](crate::model).

use crate::{
    literal,
    model::{
        BytesForm, BytesSize, Derived, DerivedKind, Encoding, Enum, EnumRef, EnumValue, Error,
        Field, FieldKind, Group, Literal, Message, Optional, Payload, Size, Spec, Valid,
    },
    validate,
    yaml::{self, Node},
    File,
};

/// Loads and validates the description in [`FILES`](crate::FILES).
pub fn load() -> Result<Spec, Error> {
    load_files(crate::FILES)
}

/// Loads and validates a description from `files`.
///
/// `files` must hold a `common` file of shared enumerations; files other than
/// `common` and `ump` are groups of messages.
pub fn load_files(files: &[File]) -> Result<Spec, Error> {
    let mut common_enums = Vec::new();
    let mut groups = Vec::new();
    let mut cases = Vec::new();
    for file in files {
        let document = yaml::parse(file.id, file.source)?;
        let root = Node::root(file.id, &document);
        check_meta(root, file.id)?;
        match file.id {
            "common" => common_enums = enums(root)?,
            "ump" => {}
            _ => {
                let (group, group_cases) = group(root)?;
                groups.push(group);
                cases.push(group_cases);
            }
        }
    }
    let spec = Spec {
        groups,
        common_enums,
    };
    validate::validate(&spec, &cases)?;
    Ok(spec)
}

/// The cases of a group's `switch-on`: the key and the message type id.
pub type Cases = Vec<(u64, String)>;

const GROUP_KEYS: &[&str] = &[
    "meta",
    "doc",
    "doc-ref",
    "seq",
    "instances",
    "types",
    "enums",
];
const META_KEYS: &[&str] = &[
    "id",
    "title",
    "endian",
    "bit-endian",
    "imports",
    "-midi2-dispatch",
];
const MESSAGE_KEYS: &[&str] = &[
    "doc",
    "doc-ref",
    "-midi2-size",
    "-midi2-format",
    "-midi2-bytes-of",
    "seq",
    "instances",
];
const FIELD_KEYS: &[&str] = &[
    "id",
    "type",
    "doc",
    "valid",
    "enum",
    "size",
    "encoding",
    "pad-right",
    "terminator",
    "-midi2-hidden",
    "-midi2-encoding",
    "-midi2-length",
    "-midi2-optional",
    "-midi2-signed",
];
const DERIVED_KEYS: &[&str] = &[
    "doc",
    "value",
    "if",
    "-midi2-concat",
    "-midi2-array",
    "-midi2-union",
    "-midi2-optional",
];
const ENUM_VALUE_KEYS: &[&str] = &["id", "doc", "doc-ref", "-midi2-default", "-midi2-payload"];

const SPEC_KEYS: &[&str] = &["document", "version", "date"];

/// Fails unless the file's `meta/id` is its name, and only `ump` says which
/// specification is described.
fn check_meta(root: Node<'_, '_>, id: &str) -> Result<(), Error> {
    let meta = root.require("meta")?;
    root.with_child("meta", meta, |meta| {
        check_meta_id(meta, id)?;
        check_spec(meta, id)
    })
}

/// Fails unless `meta/id` is the file name `id`.
fn check_meta_id(meta: Node<'_, '_>, id: &str) -> Result<(), Error> {
    let meta_id = meta.require_text("id")?;
    if meta_id == id {
        Ok(())
    } else {
        Err(meta.error(format!(
            "`meta/id` is `{meta_id}`, not the file name `{id}`"
        )))
    }
}

/// Fails unless `meta/-midi2-spec` names the specification in the `ump` file,
/// and appears in no other.
fn check_spec(meta: Node<'_, '_>, id: &str) -> Result<(), Error> {
    match (id, meta.get("-midi2-spec")?) {
        ("ump", Some(spec)) => meta.with_child("-midi2-spec", spec, check_spec_fields),
        ("ump", None) => Err(meta.error("Missing key `-midi2-spec`")),
        (_, Some(_)) => Err(meta
            .error("`-midi2-spec` belongs in `ump.ksy` alone, so the specification is named once")),
        (_, None) => Ok(()),
    }
}

/// Fails unless `-midi2-spec` has exactly a document, version and date.
fn check_spec_fields(spec: Node<'_, '_>) -> Result<(), Error> {
    spec.check_keys(SPEC_KEYS)?;
    for key in SPEC_KEYS {
        spec.require_text(key)?;
    }
    Ok(())
}

/// A group of messages, and the cases of its `switch-on`.
fn group(root: Node<'_, '_>) -> Result<(Group, Cases), Error> {
    root.check_keys(GROUP_KEYS)?;
    let meta = root.require("meta")?;
    let (title, dispatch) = root.with_child("meta", meta, |meta| {
        meta.check_keys(META_KEYS)?;
        let title = meta.require_text("title")?.to_owned();
        let dispatch = match meta.get("-midi2-dispatch")? {
            Some(yaml) => meta.with_child("-midi2-dispatch", yaml, identifiers)?,
            None => Vec::new(),
        };
        Ok::<_, Error>((title, dispatch))
    })?;
    let types = root.require("types")?;
    let (messages, bytes_forms) = root.with_child("types", types, |types| message_types(types))?;
    let messages = attach_bytes_forms(root, messages, bytes_forms)?;
    let group = Group {
        id: root.file.to_owned(),
        title,
        doc: root.text_at("doc")?.map(str::to_owned),
        doc_ref: root.text_at("doc-ref")?.map(str::to_owned),
        dispatch,
        messages,
        enums: enums(root)?,
    };
    Ok((group, cases(root)?))
}

/// A byte form, and the id of the message it is the form of.
type LinkedBytesForm = (String, BytesForm);

/// The messages and byte forms in a file's `types`.
fn message_types(types: Node<'_, '_>) -> Result<(Vec<Message>, Vec<LinkedBytesForm>), Error> {
    let mut messages = Vec::new();
    let mut bytes_forms = Vec::new();
    for (id, yaml) in types.entries()? {
        types.with_child(id, yaml, |node| {
            node.check_keys(MESSAGE_KEYS)?;
            check_identifier(node, id)?;
            match node.text_at("-midi2-bytes-of")? {
                Some(of) => bytes_forms.push((of.to_owned(), bytes_form(node, id)?)),
                None => messages.push(message(node, id)?),
            }
            Ok::<_, Error>(())
        })?;
    }
    Ok((messages, bytes_forms))
}

/// `messages`, each with its byte form, if it has one.
fn attach_bytes_forms(
    root: Node<'_, '_>,
    mut messages: Vec<Message>,
    bytes_forms: Vec<LinkedBytesForm>,
) -> Result<Vec<Message>, Error> {
    for (of, form) in bytes_forms {
        let Some(message) = messages.iter_mut().find(|m| m.id == of) else {
            return Err(root.error(format!(
                "`types/{}` is the byte form of `{of}`, which is not a message",
                form.id
            )));
        };
        message.bytes = Some(form);
    }
    Ok(messages)
}

/// One message type.
fn message(node: Node<'_, '_>, id: &str) -> Result<Message, Error> {
    let size = node.require("-midi2-size")?;
    let size = node.with_child("-midi2-size", size, message_size)?;
    let seq = node.require("seq")?;
    let fields = node.with_child("seq", seq, |seq| fields(seq))?;
    let derived = match node.get("instances")? {
        Some(yaml) => node.with_child("instances", yaml, |n| derived_values(n))?,
        None => Vec::new(),
    };
    Ok(Message {
        id: id.to_owned(),
        doc: node.text_at("doc")?.map(str::to_owned),
        doc_ref: node.text_at("doc-ref")?.map(str::to_owned),
        size,
        format_field: node.text_at("-midi2-format")?.map(str::to_owned),
        fields,
        derived,
        bytes: None,
    })
}

/// A message's `-midi2-size`.
fn message_size(node: Node<'_, '_>) -> Result<Size, Error> {
    node.check_keys(&["ump-words", "repeated"])?;
    let ump_words = int_at(node, "ump-words")?;
    let repeated = match node.text_at("repeated")? {
        Some(text) => bool_literal(node, text)?,
        None => false,
    };
    Ok(match repeated {
        true => Size::Repeated { ump_words },
        false => Size::Fixed { ump_words },
    })
}

/// One byte form type.
fn bytes_form(node: Node<'_, '_>, id: &str) -> Result<BytesForm, Error> {
    let size = node.require("-midi2-size")?;
    let size = node.with_child("-midi2-size", size, |size| {
        size.check_keys(&["bytes", "min-bytes"])?;
        if size.get("bytes")?.is_some() {
            Ok(BytesSize::Fixed(int_at(size, "bytes")?))
        } else {
            Ok(BytesSize::Min(int_at(size, "min-bytes")?))
        }
    })?;
    let seq = node.require("seq")?;
    Ok(BytesForm {
        id: id.to_owned(),
        size,
        fields: node.with_child("seq", seq, |seq| fields(seq))?,
    })
}

/// The fields of a `seq`, with their offsets.
fn fields(seq: Node<'_, '_>) -> Result<Vec<Field>, Error> {
    let mut offset = 0;
    let mut fields = Vec::new();
    for (index, yaml) in seq.items()?.iter().enumerate() {
        let field = seq.with_child(&index.to_string(), yaml, |n| field(n, offset))?;
        offset += field.bits;
        fields.push(field);
    }
    Ok(fields)
}

/// One field of a `seq`, starting `offset` bits from the start.
fn field(node: Node<'_, '_>, offset: u32) -> Result<Field, Error> {
    node.check_keys(FIELD_KEYS)?;
    let id = node.require_text("id")?;
    check_identifier(node, id)?;
    let (bits, mut kind) = field_layout(node, offset)?;
    if let Some(name) = node.text_at("enum")? {
        kind = FieldKind::Enum(enum_ref(node.file, name));
    }
    Ok(Field {
        id: id.to_owned(),
        doc: node.text_at("doc")?.map(str::to_owned),
        offset,
        bits,
        kind,
        hidden: optional_bool(node, "-midi2-hidden")?,
        valid: valid(node)?,
        encoding: encoding(node)?,
        length: node.text_at("-midi2-length")?.map(str::to_owned),
        absent: field_absent(node)?,
        signed: optional_bool(node, "-midi2-signed")?,
    })
}

/// A field's width in bits and the kind of value its type holds.
fn field_layout(node: Node<'_, '_>, offset: u32) -> Result<(u32, FieldKind), Error> {
    match node.text_at("type")? {
        Some("str") => {
            let encoding = node.require_text("encoding")?.to_owned();
            Ok((int_at(node, "size")? * 8, FieldKind::Str { encoding }))
        }
        Some(ty) => integer_layout(node, ty, offset),
        None if node.get("size")?.is_some() => Ok((int_at(node, "size")? * 8, FieldKind::Bytes)),
        None if node.get("terminator")?.is_some() => Ok((0, FieldKind::Bytes)),
        None => Err(node.error("A field needs a `type`, a `size` or a `terminator`")),
    }
}

/// The width and kind of a Kaitai integer type: `bN` bit fields or `u1`,
/// `u2`, `u4` and `u8` byte-aligned integers.
fn integer_layout(node: Node<'_, '_>, ty: &str, offset: u32) -> Result<(u32, FieldKind), Error> {
    let unknown = || node.error(format!("Unsupported type `{ty}`"));
    let bits = if let Some(width) = ty.strip_prefix('b') {
        width.parse::<u32>().map_err(|_| unknown())?
    } else if let Some(width) = ty.strip_prefix('u') {
        if !offset.is_multiple_of(8) {
            return Err(node.error(format!("`{ty}` must start on a byte boundary")));
        }
        8 * width.parse::<u32>().map_err(|_| unknown())?
    } else {
        return Err(unknown());
    };
    if bits == 0 || bits > 64 {
        return Err(unknown());
    }
    Ok((
        bits,
        if bits == 1 {
            FieldKind::Bool
        } else {
            FieldKind::Uint
        },
    ))
}

/// A field's `valid` constraint.
fn valid(node: Node<'_, '_>) -> Result<Option<Valid>, Error> {
    let Some(yaml) = node.get("valid")? else {
        return Ok(None);
    };
    node.with_child("valid", yaml, |valid| {
        if !valid.is_mapping() {
            return Ok(Some(Valid::Eq(literal_value(valid, valid.text()?)?)));
        }
        valid.check_keys(&["min", "max"])?;
        Ok(Some(Valid::Range {
            min: optional_int(valid, "min")?,
            max: optional_int(valid, "max")?,
        }))
    })
}

/// A field's `-midi2-encoding`.
fn encoding(node: Node<'_, '_>) -> Result<Option<Encoding>, Error> {
    match node.text_at("-midi2-encoding")? {
        None => Ok(None),
        Some("utf8_text") => Ok(Some(Encoding::Utf8Text)),
        Some("sysex7_payload") => Ok(Some(Encoding::Sysex7Payload)),
        Some("sysex8_payload") => Ok(Some(Encoding::Sysex8Payload)),
        Some(other) => Err(node.error(format!("Unknown encoding `{other}`"))),
    }
}

/// The enum value a field's `-midi2-optional` names as absent.
fn field_absent(node: Node<'_, '_>) -> Result<Option<String>, Error> {
    let Some(yaml) = node.get("-midi2-optional")? else {
        return Ok(None);
    };
    node.with_child("-midi2-optional", yaml, |optional| {
        optional.check_keys(&["absent"])?;
        Ok(Some(optional.require_text("absent")?.to_owned()))
    })
}

/// The derived values in a message type's `instances`.
fn derived_values(instances: Node<'_, '_>) -> Result<Vec<Derived>, Error> {
    let mut derived = Vec::new();
    for (id, yaml) in instances.entries()? {
        let value = instances.with_child(id, yaml, |node| derived_value(node, id))?;
        derived.push(value);
    }
    Ok(derived)
}

/// One derived value.
fn derived_value(node: Node<'_, '_>, id: &str) -> Result<Derived, Error> {
    node.check_keys(DERIVED_KEYS)?;
    check_identifier(node, id)?;
    let value = node.require_text("value")?;
    let kind = if let Some(yaml) = node.get("-midi2-concat")? {
        DerivedKind::Concat(node.with_child("-midi2-concat", yaml, identifiers)?)
    } else if let Some(yaml) = node.get("-midi2-array")? {
        DerivedKind::Array(node.with_child("-midi2-array", yaml, identifiers)?)
    } else if let Some(yaml) = node.get("-midi2-union")? {
        node.with_child("-midi2-union", yaml, union)?
    } else if literal::is_identifier(value) {
        DerivedKind::Field(value.to_owned())
    } else {
        return Err(node.error(
            "A derived value needs a `-midi2-*` key saying how it is built, unless its `value` is one field",
        ));
    };
    let optional = match node.get("-midi2-optional")? {
        Some(yaml) => Some(node.with_child("-midi2-optional", yaml, optional)?),
        None => None,
    };
    Ok(Derived {
        id: id.to_owned(),
        doc: node.text_at("doc")?.map(str::to_owned),
        kind,
        optional,
    })
}

/// A `-midi2-union`.
fn union(node: Node<'_, '_>) -> Result<DerivedKind, Error> {
    node.check_keys(&["discriminant", "payload", "absent"])?;
    Ok(DerivedKind::Union {
        discriminant: node.require_text("discriminant")?.to_owned(),
        payload: node.require_text("payload")?.to_owned(),
        absent: node.text_at("absent")?.map(str::to_owned),
    })
}

/// A derived value's `-midi2-optional`.
fn optional(node: Node<'_, '_>) -> Result<Optional, Error> {
    node.check_keys(&["selector", "present", "absent"])?;
    Ok(Optional {
        selector: node.require_text("selector")?.to_owned(),
        present: literal_value(node, node.require_text("present")?)?,
        absent: literal_value(node, node.require_text("absent")?)?,
    })
}

/// The enumerations in a file's `enums`.
fn enums(root: Node<'_, '_>) -> Result<Vec<Enum>, Error> {
    let Some(yaml) = root.get("enums")? else {
        return Ok(Vec::new());
    };
    root.with_child("enums", yaml, |enums| {
        let mut out = Vec::new();
        for (id, yaml) in enums.entries()? {
            out.push(enums.with_child(id, yaml, |node| enumeration(node, id))?);
        }
        Ok(out)
    })
}

/// One enumeration.
fn enumeration(node: Node<'_, '_>, id: &str) -> Result<Enum, Error> {
    check_identifier(node, id)?;
    let mut values = Vec::new();
    for (key, yaml) in node.entries()? {
        let value = literal::int(key)
            .ok_or_else(|| node.error(format!("`{key}` is not an integer literal")))?;
        values.push(node.with_child(key, yaml, |n| enum_value(n, value))?);
    }
    Ok(Enum {
        id: id.to_owned(),
        values,
    })
}

/// One value of an enumeration, in the short (`0x1: id`) or verbose form.
fn enum_value(node: Node<'_, '_>, value: u64) -> Result<EnumValue, Error> {
    if !node.is_mapping() {
        let id = node.text()?;
        check_identifier(node, id)?;
        return Ok(EnumValue {
            value,
            id: id.to_owned(),
            doc: None,
            doc_ref: None,
            default: false,
            payload: None,
        });
    }
    node.check_keys(ENUM_VALUE_KEYS)?;
    let id = node.require_text("id")?;
    check_identifier(node, id)?;
    let payload = match node.get("-midi2-payload")? {
        Some(yaml) => Some(node.with_child("-midi2-payload", yaml, payload)?),
        None => None,
    };
    Ok(EnumValue {
        value,
        id: id.to_owned(),
        doc: node.text_at("doc")?.map(str::to_owned),
        doc_ref: node.text_at("doc-ref")?.map(str::to_owned),
        default: optional_bool(node, "-midi2-default")?,
        payload,
    })
}

/// An enum value's `-midi2-payload`.
fn payload(node: Node<'_, '_>) -> Result<Payload, Error> {
    node.check_keys(&["fixed"])?;
    let fixed = node.require("fixed")?;
    node.with_child("fixed", fixed, |fixed| {
        fixed.check_keys(&["int", "frac"])?;
        Ok(Payload::Fixed {
            int: int_at(fixed, "int")?,
            frac: int_at(fixed, "frac")?,
        })
    })
}

/// The cases of the `switch-on` in a group's top-level `seq`. Empty for a
/// group of one message.
fn cases(root: Node<'_, '_>) -> Result<Cases, Error> {
    let seq = root.require("seq")?;
    root.with_child("seq", seq, |seq| {
        let [message] = seq.items()? else {
            return Err(seq.error("A group's `seq` is one field, `message`"));
        };
        seq.with_child("0", message, |message| {
            let ty = message.require("type")?;
            message.with_child("type", ty, |ty| {
                if !ty.is_mapping() {
                    return Ok(Vec::new());
                }
                let cases = ty.require("cases")?;
                ty.with_child("cases", cases, switch_cases)
            })
        })
    })
}

/// The entries of a `switch-on`'s `cases`.
fn switch_cases(cases: Node<'_, '_>) -> Result<Cases, Error> {
    let mut out = Vec::new();
    for (key, yaml) in cases.entries()? {
        let value = literal::int(key)
            .ok_or_else(|| cases.error(format!("Case `{key}` is not an integer literal")))?;
        let ty = cases.with_child(key, yaml, |n| n.text())?;
        out.push((value, ty.to_owned()));
    }
    Ok(out)
}

/// The identifiers in a sequence of scalars.
fn identifiers(node: Node<'_, '_>) -> Result<Vec<String>, Error> {
    let mut out = Vec::new();
    for item in node.items()? {
        let text = yaml::scalar_text(item).ok_or_else(|| node.error("Expected identifiers"))?;
        check_identifier(node, text)?;
        out.push(text.to_owned());
    }
    Ok(out)
}

/// A literal: an integer, or an enum value as `enum::value` or
/// `file::enum::value`.
fn literal_value(node: Node<'_, '_>, text: &str) -> Result<Literal, Error> {
    if let Some(value) = literal::int(text) {
        return Ok(Literal::Int(value));
    }
    let Some((enum_name, value)) = text.rsplit_once("::") else {
        return Err(node.error(format!("`{text}` is not a literal")));
    };
    Ok(Literal::Enum {
        enum_ref: enum_ref(node.file, enum_name),
        value: value.to_owned(),
    })
}

/// A reference to an enumeration, as `enum` or `file::enum`.
fn enum_ref(file: &str, name: &str) -> EnumRef {
    match name.split_once("::") {
        Some((file, id)) => EnumRef {
            file: file.to_owned(),
            id: id.to_owned(),
        },
        None => EnumRef {
            file: file.to_owned(),
            id: name.to_owned(),
        },
    }
}

/// Fails unless `id` is a valid identifier.
fn check_identifier(node: Node<'_, '_>, id: &str) -> Result<(), Error> {
    if literal::is_identifier(id) {
        Ok(())
    } else {
        Err(node.error(format!("`{id}` is not a snake_case identifier")))
    }
}

/// The integer literal at `key`.
fn int_at(node: Node<'_, '_>, key: &str) -> Result<u32, Error> {
    let text = node.require_text(key)?;
    literal::int(text)
        .and_then(|v| u32::try_from(v).ok())
        .ok_or_else(|| node.error(format!("`{key}` is not a 32-bit integer literal: `{text}`")))
}

/// The integer literal at `key`, if present.
fn optional_int(node: Node<'_, '_>, key: &str) -> Result<Option<u64>, Error> {
    match node.text_at(key)? {
        Some(text) => literal::int(text)
            .map(Some)
            .ok_or_else(|| node.error(format!("`{key}` is not an integer literal: `{text}`"))),
        None => Ok(None),
    }
}

/// The boolean at `key`, false if absent.
fn optional_bool(node: Node<'_, '_>, key: &str) -> Result<bool, Error> {
    match node.text_at(key)? {
        Some(text) => bool_literal(node, text),
        None => Ok(false),
    }
}

/// The value of a boolean literal.
fn bool_literal(node: Node<'_, '_>, text: &str) -> Result<bool, Error> {
    literal::bool(text).ok_or_else(|| node.error(format!("`{text}` is not `true` or `false`")))
}
