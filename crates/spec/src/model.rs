//! A normalized model of the messages, for generators.
//!
//! [`load`](crate::load) builds it from the `.ksy` files and validates it
//! against the profile in the crate's README. Positions are resolved, and
//! every reference names something that exists.

/// Every group of messages, in message type order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    /// The groups, one per `.ksy` file of messages.
    pub groups: Vec<Group>,
    /// The enumerations shared by several groups (`common.ksy`).
    pub common_enums: Vec<Enum>,
}

/// The messages of one UMP message type, from one `.ksy` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// The file's `meta/id`, e.g. `channel_voice2`.
    pub id: String,
    /// The file's `meta/title`.
    pub title: String,
    pub doc: Option<String>,
    pub doc_ref: Option<String>,
    /// The fields whose constant values tell the group's messages apart, most
    /// significant first. Empty for a group of one message.
    pub dispatch: Vec<String>,
    pub messages: Vec<Message>,
    pub enums: Vec<Enum>,
}

/// One message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// The message's Kaitai type id, e.g. `note_on`.
    pub id: String,
    pub doc: Option<String>,
    pub doc_ref: Option<String>,
    pub size: Size,
    /// For a repeated message, the field saying where each packet sits in the
    /// message (an enum of `common::packet_format`).
    pub format_field: Option<String>,
    /// Every field of one UMP packet, most significant first.
    pub fields: Vec<Field>,
    /// Values derived from fields.
    pub derived: Vec<Derived>,
    /// The MIDI 1.0 byte stream form of the message, if it has one.
    pub bytes: Option<BytesForm>,
}

/// The size of a message's UMP form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    /// Exactly one packet of `ump_words` words.
    Fixed { ump_words: u32 },
    /// One or more packets of `ump_words` words each.
    Repeated { ump_words: u32 },
}

impl Size {
    /// The number of words in one packet.
    pub fn packet_words(self) -> u32 {
        match self {
            Size::Fixed { ump_words } | Size::Repeated { ump_words } => ump_words,
        }
    }
}

/// The MIDI 1.0 byte stream form of a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytesForm {
    /// The Kaitai type id of the byte form, e.g. `note_on_bytes`.
    pub id: String,
    pub size: BytesSize,
    /// Every field, most significant first. Positions count bits from the
    /// most significant bit of the first byte.
    pub fields: Vec<Field>,
}

/// The size of a message's byte form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BytesSize {
    Fixed(u32),
    Min(u32),
}

/// A field of a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub id: String,
    pub doc: Option<String>,
    /// The offset of the field's most significant bit from the message's most
    /// significant bit.
    pub offset: u32,
    /// The field's width in bits. Zero for a field that runs to a terminator.
    pub bits: u32,
    pub kind: FieldKind,
    /// A raw part of a derived value, not a value in its own right.
    pub hidden: bool,
    pub valid: Option<Valid>,
    /// Data with an algorithmic encoding (`-midi2-encoding`).
    pub encoding: Option<Encoding>,
    /// The expression for the number of valid bytes in an encoded field
    /// (`-midi2-length`), e.g. `number_of_bytes - 1`.
    pub length: Option<String>,
    /// The enum value that means the field is absent (`-midi2-optional`).
    pub absent: Option<String>,
    /// Whether the field is a two's complement signed integer (`-midi2-signed`).
    pub signed: bool,
}

impl Field {
    /// The index of the 32-bit word holding the field.
    pub fn word(&self) -> u32 {
        self.offset / 32
    }

    /// The field's most significant bit in its word, 31 being the word's most
    /// significant.
    pub fn msb(&self) -> u32 {
        31 - self.offset % 32
    }

    /// The field's least significant bit in its word.
    pub fn lsb(&self) -> u32 {
        self.msb() + 1 - self.bits
    }

    /// The index of the byte holding the field, in a byte form.
    pub fn byte(&self) -> u32 {
        self.offset / 8
    }

    /// The field's most significant bit in its byte, 7 being the byte's most
    /// significant.
    pub fn byte_msb(&self) -> u32 {
        7 - self.offset % 8
    }

    /// The field's least significant bit in its byte.
    pub fn byte_lsb(&self) -> u32 {
        self.byte_msb() + 1 - self.bits
    }

    /// Whether the field is reserved: senders set it to zero, receivers
    /// ignore it.
    pub fn is_reserved(&self) -> bool {
        self.id.starts_with("reserved")
    }

    /// The field's constant value, if it has one.
    pub fn constant(&self) -> Option<&Literal> {
        match &self.valid {
            Some(Valid::Eq(literal)) => Some(literal),
            _ => None,
        }
    }
}

/// What a field holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldKind {
    /// A single bit flag.
    Bool,
    /// An unsigned integer of the field's width.
    Uint,
    /// A value of an enumeration.
    Enum(EnumRef),
    /// Raw bytes.
    Bytes,
    /// Text in the given encoding, padded with zeros.
    Str { encoding: String },
}

/// A constraint on a field's value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Valid {
    /// The field always has this value.
    Eq(Literal),
    /// The field's value lies in this inclusive range.
    Range { min: Option<u64>, max: Option<u64> },
}

/// A literal value in the description.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Literal {
    Int(u64),
    Enum { enum_ref: EnumRef, value: String },
}

/// A reference to an enumeration.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnumRef {
    /// The `meta/id` of the file defining the enumeration.
    pub file: String,
    /// The enumeration's id.
    pub id: String,
}

/// An algorithmic encoding of a field's data. The crate's README describes
/// each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Utf8Text,
    Sysex7Payload,
    Sysex8Payload,
}

/// A value derived from one or more fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derived {
    pub id: String,
    pub doc: Option<String>,
    pub kind: DerivedKind,
    /// When the value is absent (`-midi2-optional`).
    pub optional: Option<Optional>,
}

/// How a derived value is built from fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DerivedKind {
    /// Another field's value.
    Field(String),
    /// The fields' bits concatenated, most significant first (`-midi2-concat`).
    Concat(Vec<String>),
    /// The fields' values as an array, in order (`-midi2-array`).
    Array(Vec<String>),
    /// A tagged union (`-midi2-union`): the discriminant's enum value chooses
    /// how the payload is read.
    Union {
        discriminant: String,
        payload: String,
        /// The discriminant's value meaning there is no value.
        absent: Option<String>,
    },
}

/// When a derived value is absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Optional {
    /// The field saying whether the value is present.
    pub selector: String,
    /// The selector's value when the value is present.
    pub present: Literal,
    /// The selector's value when the value is absent.
    pub absent: Literal,
}

/// An enumeration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enum {
    pub id: String,
    pub values: Vec<EnumValue>,
}

impl Enum {
    /// The value marked as the default, if any.
    pub fn default_value(&self) -> Option<&EnumValue> {
        self.values.iter().find(|v| v.default)
    }

    /// The value with the given id.
    pub fn value(&self, id: &str) -> Option<&EnumValue> {
        self.values.iter().find(|v| v.id == id)
    }
}

/// One value of an enumeration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumValue {
    pub value: u64,
    pub id: String,
    pub doc: Option<String>,
    pub doc_ref: Option<String>,
    /// Whether the value is the enumeration's default (`-midi2-default`).
    pub default: bool,
    /// How a union's payload is read when this value is its discriminant
    /// (`-midi2-payload`). A plain unsigned integer when absent.
    pub payload: Option<Payload>,
}

/// How a union's payload is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Payload {
    /// An unsigned fixed point number with `int` integer and `frac`
    /// fractional bits.
    Fixed { int: u32, frac: u32 },
}

impl Spec {
    /// The group with the given id.
    pub fn group(&self, id: &str) -> Option<&Group> {
        self.groups.iter().find(|g| g.id == id)
    }

    /// The enumeration a reference names.
    pub fn resolve(&self, enum_ref: &EnumRef) -> Option<&Enum> {
        let enums = if enum_ref.file == "common" {
            &self.common_enums
        } else {
            &self.group(&enum_ref.file)?.enums
        };
        enums.iter().find(|e| e.id == enum_ref.id)
    }
}

impl Message {
    /// The field with the given id.
    pub fn field(&self, id: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.id == id)
    }
}

/// An error in the description: where it is, and what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    /// The file's `meta/id`.
    pub file: String,
    /// A path to the offending node, e.g. `types/note_on/seq/3`.
    pub path: String,
    pub message: String,
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.ksy: {}: {}", self.file, self.path, self.message)
    }
}

impl std::error::Error for Error {}
