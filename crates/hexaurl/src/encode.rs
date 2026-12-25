//! Encoding names into fixed-size bytes.

use crate::{Error, MASK_FOUR_BITS, MASK_TWO_BITS, validate::validate};

/// Encodes a name.
///
/// # Errors
///
/// Returns an error if `input` is not a name; see [`validate`].
///
/// # Examples
///
/// ```rust
/// use hexaurl::{Error, encode};
///
/// let encoded: [u8; 16] = encode("hello").unwrap();
/// assert_eq!(encode("HELLO"), Ok(encoded));
/// assert_eq!(encode::<16>("hello_world"), Err(Error::InvalidCharacter));
/// ```
#[inline]
pub fn encode<const N: usize>(input: &str) -> Result<[u8; N], Error> {
    validate::<N>(input)?;
    Ok(encode_core(input.as_bytes()))
}

/// Encodes a name without checking that it is one.
///
/// # Safety
///
/// [`validate::<N>(input)`](validate) must be `Ok`.
///
/// # Examples
///
/// ```rust
/// use hexaurl::{encode, encode_unchecked};
///
/// // SAFETY: "hello" is a name.
/// let encoded: [u8; 16] = unsafe { encode_unchecked("hello") };
/// assert_eq!(encode("hello"), Ok(encoded));
/// ```
#[inline(always)]
pub unsafe fn encode_unchecked<const N: usize>(input: &str) -> [u8; N] {
    encode_core(input.as_bytes())
}

/// The six-bit code of each byte: its uppercase ASCII code less 32, or 0 for a
/// byte that is not in the alphabet.
const CODES: [u8; 256] = {
    let mut codes = [0; 256];
    let mut byte = 0;
    while byte < 256 {
        let ascii = byte as u8;
        if ascii.is_ascii_alphanumeric() || ascii == b'-' {
            codes[byte] = ascii.to_ascii_uppercase() - 32;
        }
        byte += 1;
    }
    codes
};

#[inline(always)]
fn code(byte: u8) -> u8 {
    CODES[usize::from(byte)]
}

/// Packs every four characters into three bytes, and fills the rest with 0.
///
/// `input` must have at most `max_length(N)` bytes.
#[inline(always)]
pub(crate) fn encode_core<const N: usize>(input: &[u8]) -> [u8; N] {
    let mut bytes = [0u8; N];

    let mut chars = input.chunks_exact(4);
    let mut packed = bytes.chunks_exact_mut(3);
    for (chunk, out) in chars.by_ref().zip(packed.by_ref()) {
        let [a, b, c, d] = [
            code(chunk[0]),
            code(chunk[1]),
            code(chunk[2]),
            code(chunk[3]),
        ];
        out[0] = (a << 2) | (b >> 4);
        out[1] = ((b & MASK_FOUR_BITS) << 4) | (c >> 2);
        out[2] = ((c & MASK_TWO_BITS) << 6) | d;
    }

    let base = input.len() / 4 * 3;
    match *chars.remainder() {
        [a, b, c] => {
            let [a, b, c] = [code(a), code(b), code(c)];
            bytes[base] = (a << 2) | (b >> 4);
            bytes[base + 1] = ((b & MASK_FOUR_BITS) << 4) | (c >> 2);
            bytes[base + 2] = (c & MASK_TWO_BITS) << 6;
        }
        [a, b] => {
            let [a, b] = [code(a), code(b)];
            bytes[base] = (a << 2) | (b >> 4);
            bytes[base + 1] = (b & MASK_FOUR_BITS) << 4;
        }
        [a] => bytes[base] = code(a) << 2,
        _ => {}
    }

    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The layout is a format: stored bytes must keep their meaning.
    #[test]
    fn layout() {
        // a = 33, b = 34, c = 35, - = 13, 0 = 16, z = 58
        assert_eq!(
            encode::<8>("abc-0z"),
            Ok([
                0b1000_0110,
                0b0010_1000,
                0b1100_1101,
                0b0100_0011,
                0b1010_0000,
                0,
                0,
                0
            ])
        );
        assert_eq!(encode::<8>("ABC-0Z"), encode::<8>("abc-0z"));
    }

    #[test]
    fn a_full_name_leaves_the_spare_bits_zero() {
        let encoded = encode::<16>("zzzzzzzzzzzzzzzzzzzzz").unwrap();
        assert_eq!(encoded[15] & MASK_TWO_BITS, 0);
        let encoded = encode::<8>("zzzzzzzzzz").unwrap();
        assert_eq!(encoded[7] & MASK_FOUR_BITS, 0);
    }

    #[test]
    fn only_names_are_encoded() {
        for input in ["", "ab", "a_b", "a--b", "-ab", "ab-", "abc.", "abcé"] {
            assert_eq!(
                encode::<16>(input),
                Err(validate::<16>(input).unwrap_err()),
                "{input}"
            );
        }
    }

    #[test]
    fn unchecked_agrees_with_checked() {
        for input in ["abc", "a-b-c", "hello-world"] {
            // SAFETY: each input is a name.
            let unchecked = unsafe { encode_unchecked::<16>(input) };
            assert_eq!(encode::<16>(input), Ok(unchecked));
        }
    }
}
