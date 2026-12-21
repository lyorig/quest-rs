use std::fmt::{Debug, Display, Formatter};

use sandlot::str::Str;

/// Enumerates all the things that can go wrong while running this game.
pub enum Error {
    Sandlot(sandlot::error::Error),
    Io(std::io::Error),
}

impl Error {
    pub fn as_str(&'_ self) -> Str<'_> {
        match self {
            Error::Sandlot(e) => e.as_str(),
            Error::Io(_) => sandlot::s!("IO error"),
        }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        match self {
            Error::Sandlot(e) => Display::fmt(e, f),
            Error::Io(e) => Display::fmt(e, f),
        }
    }
}

impl Debug for Error {
    fn fmt(&self, f: &mut Formatter) -> std::fmt::Result {
        match self {
            Error::Sandlot(e) => Debug::fmt(e, f),
            Error::Io(e) => Debug::fmt(e, f),
        }
    }
}

impl std::error::Error for Error {}

impl From<sandlot::error::Error> for Error {
    fn from(value: sandlot::error::Error) -> Self {
        Self::Sandlot(value)
    }
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}
