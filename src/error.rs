use std::{fmt::{Formatter, Result}, num::ParseIntError};


#[derive(PartialEq, Debug)]
pub enum Error {
    MixedWhitespace,
    InvalidEscape,
    TrailingContent,
    InvalidLiteral,
    InvalidNumericBase,
    InvalidDigit(ParseIntError),
    MissingValue,
    MismatchedEntry,
    ValueInScalar,
}

#[derive(Debug)]
pub struct MixedWhitespaceError;

impl From<MixedWhitespaceError> for Error {
    fn from(_: MixedWhitespaceError) -> Self {
        Self::MixedWhitespace
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Error::MixedWhitespace => write!(f, "mixed whitespace"),
            Error::InvalidEscape => write!(f, "invalid escape sequence"),
            Error::TrailingContent => write!(f, "expected end of input"),
            Error::InvalidLiteral => write!(f, "invalid literal"),
            Error::InvalidNumericBase => write!(f, "invalid numeric literal base prefix"),
            Error::InvalidDigit(parse_int_error) => write!(f, "{parse_int_error}"),
            Error::MissingValue => write!(f, "expected value"),
            Error::MismatchedEntry => write!(f, "mismatched entry"),
            Error::ValueInScalar => write!(f, "scalars must not have entries"),
        }
    }
}

impl std::error::Error for Error {}
