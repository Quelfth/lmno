use std::num::ParseIntError;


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
