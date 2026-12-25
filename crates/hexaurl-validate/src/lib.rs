#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod error;
mod words;

pub use error::Error;

/// The fewest characters a name has, whatever its byte size.
pub const MIN_LENGTH: usize = 3;

/// The most characters a name encoded in `n` bytes has: four for every three
/// bytes.
#[inline(always)]
pub const fn max_length(n: usize) -> usize {
    n * 4 / 3
}

/// Checks that `input` is a name that fits in `N` encoded bytes.
///
/// This is the only definition of what a name is; encoding and decoding both
/// use it. Uppercase letters are accepted, and stand for the lowercase ones.
///
/// # Errors
///
/// The first of these that holds: the length is out of range, a character is
/// not a letter, a digit or a hyphen, two hyphens are next to each other, or
/// the string starts or ends with a hyphen.
#[inline]
pub fn validate<const N: usize>(input: &str) -> Result<(), Error> {
    if input.len() < MIN_LENGTH {
        return Err(Error::StringTooShort(MIN_LENGTH));
    }
    if input.len() > max_length(N) {
        return Err(Error::StringTooLong(max_length(N)));
    }

    let found = words::scan(input.as_bytes());
    if found.foreign {
        return Err(Error::InvalidCharacter);
    }
    if found.doubled_hyphen {
        return Err(Error::ConsecutiveHyphens);
    }
    if input.starts_with('-') || input.ends_with('-') {
        return Err(Error::LeadingTrailingHyphen);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_letters_digits_and_single_inner_hyphens() {
        for name in ["abc", "ABC", "123", "a-b", "a-b-c", "hello-world-12"] {
            assert_eq!(validate::<16>(name), Ok(()), "{name}");
        }
    }

    #[test]
    fn length_is_bounded_on_both_sides() {
        let short = Err(Error::StringTooShort(3));
        assert_eq!(validate::<16>(""), short);
        assert_eq!(validate::<16>("ab"), short);
        assert_eq!(validate::<16>(&"a".repeat(21)), Ok(()));
        assert_eq!(
            validate::<16>(&"a".repeat(22)),
            Err(Error::StringTooLong(21))
        );
        assert_eq!(validate::<8>(&"a".repeat(10)), Ok(()));
        assert_eq!(
            validate::<8>(&"a".repeat(11)),
            Err(Error::StringTooLong(10))
        );
    }

    #[test]
    fn every_other_ascii_character_is_refused_at_every_place() {
        for byte in 0..128u8 {
            let c = char::from(byte);
            let known = matches!(c, 'a'..='z' | 'A'..='Z' | '0'..='9' | '-');
            for at in 0..5 {
                let name: String = (0..5).map(|i| if i == at { c } else { 'x' }).collect();
                let refused = validate::<16>(&name) == Err(Error::InvalidCharacter);
                assert_eq!(refused, !known, "{name:?}");
            }
        }
        assert_eq!(validate::<16>("a_b"), Err(Error::InvalidCharacter));
        assert_eq!(validate::<16>("abcé"), Err(Error::InvalidCharacter));
    }

    #[test]
    fn hyphens_are_single_and_inside() {
        assert_eq!(validate::<16>("a--b"), Err(Error::ConsecutiveHyphens));
        assert_eq!(validate::<16>("xn--abc"), Err(Error::ConsecutiveHyphens));
        assert_eq!(validate::<16>("-abc"), Err(Error::LeadingTrailingHyphen));
        assert_eq!(validate::<16>("abc-"), Err(Error::LeadingTrailingHyphen));
    }

    /// The rule read one character at a time, for comparison.
    fn reference(name: &str) -> Result<(), Error> {
        if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            Err(Error::InvalidCharacter)
        } else if name.contains("--") {
            Err(Error::ConsecutiveHyphens)
        } else if name.starts_with('-') || name.ends_with('-') {
            Err(Error::LeadingTrailingHyphen)
        } else {
            Ok(())
        }
    }

    /// Whatever the length, no byte and no pair of bytes falls between two words.
    #[test]
    fn every_place_of_every_length_is_read() {
        for len in MIN_LENGTH..=42 {
            for first in 0..len {
                for second in first..len {
                    for c in ['-', '_', '\u{0}'] {
                        let name: String = (0..len)
                            .map(|i| if i == first || i == second { c } else { 'x' })
                            .collect();
                        assert_eq!(validate::<32>(&name), reference(&name), "{name:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn every_byte_beyond_ascii_is_refused() {
        for c in '\u{80}'..='\u{7ff}' {
            for name in [format!("ab{c}"), format!("abcdefgh{c}")] {
                assert_eq!(validate::<16>(&name), Err(Error::InvalidCharacter));
            }
        }
    }

    #[test]
    fn a_foreign_character_is_reported_before_a_hyphen() {
        assert_eq!(validate::<16>("--a_"), Err(Error::InvalidCharacter));
        assert_eq!(validate::<16>("--a"), Err(Error::ConsecutiveHyphens));
    }
}
