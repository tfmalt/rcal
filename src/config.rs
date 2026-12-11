//! Defaults from `~/.config/rcal/config.toml`.
//!
//! Every key is a long option's name, so the file reads like the command line:
//!
//! ```toml
//! layout = "ncal"
//! week = true
//! holidays = "norway"
//! ```
//!
//! Precedence: command line, then environment variables, then this file, then
//! built-in defaults.

use std::env;
use std::fmt;
use std::path::PathBuf;

use clap::ValueEnum;
use toml::{Table, Value};

/// Settings the file may contain, in the order `--help` shows them.
pub const KEYS: [&str; 9] = [
    "layout",
    "week-start",
    "week",
    "holidays",
    "color",
    "theme",
    "background",
    "today-style",
    "format",
];

pub struct Config {
    path: PathBuf,
    table: Table,
}

#[derive(Debug)]
pub struct Error {
    path: Option<PathBuf>,
    message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.path {
            Some(path) => write!(f, "{}: {}", path.display(), self.message),
            None => f.write_str(&self.message),
        }
    }
}

/// `RCAL_CONFIG` if set (empty turns the file off), else
/// `$XDG_CONFIG_HOME/rcal/config.toml`, else `~/.config/rcal/config.toml`.
pub fn path() -> Option<PathBuf> {
    if let Some(path) = env::var_os("RCAL_CONFIG") {
        return (!path.is_empty()).then(|| PathBuf::from(path));
    }
    let base = env::var_os("XDG_CONFIG_HOME")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("rcal").join("config.toml"))
}

impl Config {
    /// Read the file if there is one. A missing file is not an error.
    pub fn load() -> Result<Option<Self>, Error> {
        let Some(path) = path() else {
            return Ok(None);
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(Error {
                    path: Some(path),
                    message: error.to_string(),
                });
            }
        };
        Self::parse(path, &text).map(Some)
    }

    fn parse(path: PathBuf, text: &str) -> Result<Self, Error> {
        let table = text.parse::<Table>().map_err(|error| Error {
            path: Some(path.clone()),
            message: error.to_string().trim_end().to_owned(),
        })?;
        let config = Self { path, table };
        if let Some(key) = config
            .table
            .keys()
            .find(|key| !KEYS.contains(&key.as_str()))
        {
            return Err(config.error(format!(
                "unknown setting `{key}` (expected one of: {})",
                KEYS.join(", ")
            )));
        }
        Ok(config)
    }

    fn error(&self, message: String) -> Error {
        Error {
            path: Some(self.path.clone()),
            message,
        }
    }

    /// A choice such as `layout = "ncal"`, checked against the option's values.
    pub fn value<T: ValueEnum>(&self, key: &str) -> Result<Option<T>, Error> {
        let Some(text) = self.string(key)? else {
            return Ok(None);
        };
        T::from_str(&text, true).map(Some).map_err(|_| {
            let possible: Vec<_> = T::value_variants()
                .iter()
                .filter_map(|value| value.to_possible_value())
                .map(|value| value.get_name().to_owned())
                .collect();
            self.error(format!(
                "invalid value `{text}` for `{key}` (possible values: {})",
                possible.join(", ")
            ))
        })
    }

    pub fn string(&self, key: &str) -> Result<Option<String>, Error> {
        match self.table.get(key) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text.clone())),
            Some(_) => Err(self.error(format!("`{key}` must be a string"))),
        }
    }

    pub fn bool(&self, key: &str) -> Result<Option<bool>, Error> {
        match self.table.get(key) {
            None => Ok(None),
            Some(Value::Boolean(value)) => Ok(Some(*value)),
            Some(_) => Err(self.error(format!("`{key}` must be true or false"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::Layout;

    fn config(text: &str) -> Result<Config, Error> {
        Config::parse(PathBuf::from("config.toml"), text)
    }

    #[test]
    fn reads_choices_flags_and_strings() {
        let config = config("layout = \"ncal\"\nweek = true\nformat = \"%d.%m\"\n").unwrap();
        assert_eq!(
            config.value::<Layout>("layout").unwrap(),
            Some(Layout::Ncal)
        );
        assert_eq!(config.bool("week").unwrap(), Some(true));
        assert_eq!(config.string("format").unwrap().as_deref(), Some("%d.%m"));
        assert_eq!(config.value::<Layout>("theme").unwrap(), None);
    }

    #[test]
    fn explains_mistakes() {
        let unknown = config("layot = \"ncal\"").err().unwrap().to_string();
        assert!(
            unknown.starts_with("config.toml: unknown setting `layot`"),
            "{unknown}"
        );

        let invalid = config("layout = \"grid\"").unwrap();
        let message = invalid.value::<Layout>("layout").err().unwrap().to_string();
        assert_eq!(
            message,
            "config.toml: invalid value `grid` for `layout` (possible values: classic, ncal, linear)"
        );

        let wrong_type = config("week = \"yes\"").unwrap();
        assert!(
            wrong_type
                .bool("week")
                .err()
                .unwrap()
                .to_string()
                .ends_with("must be true or false")
        );

        let syntax = config("layout = ").err().unwrap().to_string();
        assert!(syntax.starts_with("config.toml: "), "{syntax}");
    }
}
