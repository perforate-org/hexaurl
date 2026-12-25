/// Why a string or a byte array is not a HexaURL name.
#[derive(thiserror::Error, Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The string is longer than the byte size can hold.
    #[error("a name of this size has at most {0} characters")]
    StringTooLong(usize),

    /// The string is shorter than [`MIN_LENGTH`](crate::MIN_LENGTH).
    #[error("a name has at least {0} characters")]
    StringTooShort(usize),

    /// The string has a character other than a letter, a digit or a hyphen.
    #[error("a name has only letters, digits and hyphens")]
    InvalidCharacter,

    /// The string starts or ends with a hyphen.
    #[error("a name does not start or end with a hyphen")]
    LeadingTrailingHyphen,

    /// The string has two hyphens in a row.
    #[error("a name does not have two hyphens in a row")]
    ConsecutiveHyphens,

    /// The byte slice does not have the byte size of the type.
    #[error("the number of bytes is not the size of this type")]
    InvalidLength,

    /// The bytes are not what encoding the name they spell gives: they have a
    /// code outside the alphabet, or something after the end of the name.
    #[error("the bytes are not the encoding of a name")]
    NonCanonicalBytes,
}
