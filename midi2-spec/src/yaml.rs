//! A view of a YAML document that keeps each scalar's source text and tracks
//! the path to each node, for error messages.

use crate::model::Error;
use saphyr::YamlOwned;

/// Parses a YAML document, keeping scalars as their source text.
pub fn parse(file: &str, source: &str) -> Result<YamlOwned, Error> {
    let mut loader = saphyr::YamlLoader::<YamlOwned>::default();
    // NOTE: integer literals follow Kaitai's rules (`0b`, `_` separators), not
    // YAML's, so scalars stay unparsed.
    loader.early_parse(false);
    let mut parser = saphyr_parser::Parser::new_from_str(source);
    parser.load(&mut loader, true).map_err(|e| Error {
        file: file.to_owned(),
        path: String::new(),
        message: e.to_string(),
    })?;
    if let Some(e) = loader.error() {
        return Err(Error {
            file: file.to_owned(),
            path: String::new(),
            message: e.to_string(),
        });
    }
    loader
        .into_documents()
        .into_iter()
        .next()
        .ok_or_else(|| Error {
            file: file.to_owned(),
            path: String::new(),
            message: "The file is empty".to_owned(),
        })
}

/// A node of a parsed document, with its path from the document root.
#[derive(Clone, Copy)]
pub struct Node<'a, 'p> {
    pub file: &'a str,
    yaml: &'a YamlOwned,
    path: &'p Path<'p>,
}

/// A path from the document root, as a linked list of steps.
pub enum Path<'a> {
    Root,
    Step(&'a Path<'a>, String),
}

impl core::fmt::Display for Path<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Path::Root => Ok(()),
            Path::Step(Path::Root, step) => write!(f, "{step}"),
            Path::Step(parent, step) => write!(f, "{parent}/{step}"),
        }
    }
}

impl<'a, 'p> Node<'a, 'p> {
    pub fn root(file: &'a str, yaml: &'a YamlOwned) -> Self {
        Node {
            file,
            yaml,
            path: &Path::Root,
        }
    }

    /// An error at this node.
    pub fn error(&self, message: impl Into<String>) -> Error {
        Error {
            file: self.file.to_owned(),
            path: self.path.to_string(),
            message: message.into(),
        }
    }

    /// Calls `f` with the child `yaml` at `step` below this node.
    pub fn with_child<T>(
        &self,
        step: &str,
        yaml: &'a YamlOwned,
        f: impl FnOnce(Node<'a, '_>) -> T,
    ) -> T {
        let path = Path::Step(self.path, step.to_owned());
        f(Node {
            file: self.file,
            yaml,
            path: &path,
        })
    }

    /// The scalar's source text.
    pub fn text(&self) -> Result<&'a str, Error> {
        match self.yaml {
            YamlOwned::Representation(text, _, _) => Ok(text),
            _ => Err(self.error("Expected a scalar")),
        }
    }

    /// Whether the node is a mapping.
    pub fn is_mapping(&self) -> bool {
        matches!(self.yaml, YamlOwned::Mapping(_))
    }

    /// The mapping's entries, in document order, keyed by their source text.
    pub fn entries(&self) -> Result<Vec<(&'a str, &'a YamlOwned)>, Error> {
        let YamlOwned::Mapping(mapping) = self.yaml else {
            return Err(self.error("Expected a mapping"));
        };
        mapping
            .iter()
            .map(|(key, value)| match key {
                YamlOwned::Representation(text, _, _) => Ok((text.as_str(), value)),
                _ => Err(self.error("Expected scalar keys")),
            })
            .collect()
    }

    /// The sequence's items.
    pub fn items(&self) -> Result<&'a [YamlOwned], Error> {
        match self.yaml {
            YamlOwned::Sequence(items) => Ok(items),
            _ => Err(self.error("Expected a sequence")),
        }
    }

    /// The value at `key` of the mapping, if present.
    pub fn get(&self, key: &str) -> Result<Option<&'a YamlOwned>, Error> {
        Ok(self
            .entries()?
            .into_iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v))
    }

    /// The value at `key` of the mapping.
    pub fn require(&self, key: &str) -> Result<&'a YamlOwned, Error> {
        self.get(key)?
            .ok_or_else(|| self.error(format!("Missing key `{key}`")))
    }

    /// The scalar text at `key` of the mapping, if present.
    pub fn text_at(&self, key: &str) -> Result<Option<&'a str>, Error> {
        match self.get(key)? {
            Some(yaml) => self.with_child(key, yaml, |n| n.text()).map(Some),
            None => Ok(None),
        }
    }

    /// The scalar text at `key` of the mapping.
    pub fn require_text(&self, key: &str) -> Result<&'a str, Error> {
        self.text_at(key)?
            .ok_or_else(|| self.error(format!("Missing key `{key}`")))
    }

    /// Fails if the mapping has a key not in `known`.
    pub fn check_keys(&self, known: &[&str]) -> Result<(), Error> {
        for (key, _) in self.entries()? {
            if !known.contains(&key) {
                return Err(self.error(format!("Unknown key `{key}`")));
            }
        }
        Ok(())
    }
}

/// The source text of a scalar, if `yaml` is one.
pub fn scalar_text(yaml: &YamlOwned) -> Option<&str> {
    match yaml {
        YamlOwned::Representation(text, _, _) => Some(text),
        _ => None,
    }
}
