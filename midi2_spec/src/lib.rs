#![doc = include_str!("../README.md")]

#[cfg(feature = "model")]
mod literal;
#[cfg(feature = "model")]
mod load;
#[cfg(feature = "model")]
pub mod model;
#[cfg(feature = "model")]
mod validate;
#[cfg(feature = "model")]
mod yaml;

#[cfg(feature = "model")]
pub use load::{load, load_files};
#[cfg(feature = "model")]
pub use model::Error;

/// One file of the description.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct File {
    /// The file's name in `ksy/`, without the `.ksy` extension. It is also
    /// the file's Kaitai `meta/id`.
    pub id: &'static str,
    /// The file's contents.
    pub source: &'static str,
}

macro_rules! ksy {
    ($id:literal) => {
        File {
            id: $id,
            source: include_str!(concat!("../ksy/", $id, ".ksy")),
        }
    };
}

/// Every file of the description: the shared enumerations, each group of
/// messages in message type order, then the UMP stream entry point.
pub const FILES: &[File] = &[
    ksy!("common"),
    ksy!("utility"),
    ksy!("system_common"),
    ksy!("channel_voice1"),
    ksy!("sysex7"),
    ksy!("channel_voice2"),
    ksy!("sysex8"),
    ksy!("flex_data"),
    ksy!("ump_stream"),
    ksy!("ump"),
];
