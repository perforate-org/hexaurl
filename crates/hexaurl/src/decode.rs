//! Decoding fixed-size bytes into names.
//!
//! Only the bytes that [`encode`](crate::encode()) gives decode, so a name has one encoding.

use crate::{
    Error, MASK_FOUR_BITS, MASK_SIX_BITS, MASK_TWO_BITS,
    validate::{max_length, validate},
};
use std::str;

/// Decodes the encoding of a name.
///
/// `S` is the most characters a name of `N` bytes has, `N * 4 / 3`; any other `S` does not compile.
///
/// # Errors
///
/// Returns an error if [`encode`](crate::encode()) gives `bytes` for no name.
///
/// # Examples
///
/// ```rust
/// use hexaurl::{Error, decode, encode};
///
/// let mut bytes: [u8; 16] = encode("hello").unwrap();
/// assert_eq!(decode::<16, 21>(&bytes).unwrap(), "hello");
///
/// // 21 characters take 126 of the 128 bits. The other two must be 0.
/// bytes[15] |= 1;
/// assert_eq!(decode::<16, 21>(&bytes), Err(Error::NonCanonicalBytes));
/// ```
#[inline]
pub fn decode<const N: usize, const S: usize>(bytes: &[u8; N]) -> Result<String, Error> {
    let mut dst = [0u8; S];
    decode_into::<N, S>(bytes, &mut dst).map(str::to_owned)
}

/// Decodes the encoding of a name into a caller's buffer, without allocating.
///
/// # Errors
///
/// As [`decode`].
#[inline]
pub fn decode_into<'a, const N: usize, const S: usize>(
    bytes: &[u8; N],
    dst: &'a mut [u8; S],
) -> Result<&'a str, Error> {
    let name = decode_unchecked_into::<N, S>(bytes, dst);
    if !is_zero_after(bytes, name.len()) {
        return Err(Error::NonCanonicalBytes);
    }
    validate::<N>(name)?;
    Ok(name)
}

/// Whether every bit after the first `chars` characters is 0.
#[inline(always)]
fn is_zero_after(bytes: &[u8], chars: usize) -> bool {
    let bits = chars * 6;
    let (full, partial) = (bits / 8, bits % 8);
    match &bytes[full..] {
        [] => true,
        [first, rest @ ..] => {
            first << partial == 0 && rest.iter().fold(0, |any, byte| any | byte) == 0
        }
    }
}

/// Decodes bytes that are known to encode a name.
///
/// Other bytes give a text that is no name, or the name of other bytes.
///
/// # Examples
///
/// ```rust
/// use hexaurl::{decode_unchecked, encode};
///
/// let bytes: [u8; 16] = encode("hello").unwrap();
/// assert_eq!(decode_unchecked::<16, 21>(&bytes), "hello");
/// ```
#[inline(always)]
pub fn decode_unchecked<const N: usize, const S: usize>(bytes: &[u8; N]) -> String {
    let mut res: [u8; S] = [0; S];
    decode_unchecked_into::<N, S>(bytes, &mut res).to_owned()
}

/// Decodes bytes that are known to encode a name into a caller's buffer, without allocating.
///
/// Other bytes give a text that is no name, or the name of other bytes.
#[inline(always)]
pub fn decode_unchecked_into<'a, const N: usize, const S: usize>(
    bytes: &[u8; N],
    dst: &'a mut [u8; S],
) -> &'a str {
    let slice = decode_core::<N, S>(bytes, dst);
    // SAFETY: decode_core only emits ASCII bytes from the lookup table, which are always valid UTF-8.
    unsafe { str::from_utf8_unchecked(slice) }
}

// ============================================================
//
//            HexaURL Core Decoding Logic
//
// This section implements the central routines used to decode HexaURL-encoded bytes
// into their corresponding ASCII representations. It processes the input in full 3-byte
// chunks where possible and handles any remaining bytes appropriately, using unsafe
// pointer arithmetic for performance while relying on prior validations for safety.
//
// ============================================================

/// Index-based lookup table mapping encoded 6-bit values to their corresponding ASCII byte values.
/// Invalid indices are set to 0 (null character).
#[rustfmt::skip]
const LOOKUP_TABLE: [u8; 64] = [
      0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,  45,   0,   0,
     48,  49,  50,  51,  52,  53,  54,  55,  56,  57,   0,   0,   0,   0,   0,   0,
      0,  97,  98,  99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111,
    112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122,   0,   0,   0,   0,   0,
];

/// Converts a 6-bit code to its lowercase ASCII byte, or 0 if no character has that code.
///
/// # Safety
///
/// `byte` must be less than 64.
#[inline]
const unsafe fn convert(byte: u8) -> u8 {
    unsafe { LOOKUP_TABLE.as_ptr().add(byte as usize).read() }
}

/// Calculates the number of full 3-byte chunks in the input.
#[inline(always)]
const fn full_chunks(n: usize) -> usize {
    n / 3
}

/// Decodes any bytes, and cuts the text after its last character.
///
/// The text is ASCII. It has a NUL where the bytes have a code outside the alphabet, which
/// no name has; [`decode_into`] refuses it.
#[inline(always)]
pub(crate) fn decode_core<'a, const N: usize, const S: usize>(
    src: &[u8; N],
    dst: &'a mut [u8; S],
) -> &'a [u8] {
    // The pointer writes below rely on this; it is checked when the caller is compiled.
    const { assert!(S == max_length(N), "S must be N * 4 / 3") };

    let src_ptr = src.as_ptr();
    let dst_ptr = dst.as_mut_ptr();
    let chunks = full_chunks(N);
    let mut decoded_len = 0usize;
    let mut rem_base = 0usize;

    // Process full 3-byte chunks first.
    unsafe {
        let mut s = src_ptr;
        let mut r = dst_ptr;
        for _ in 0..chunks {
            if *s == 0 {
                return dst[..decoded_len].as_ref();
            }

            let v0 = convert((*s) >> 2);
            let v1 = convert(((*s & MASK_TWO_BITS) << 4) | (*s.add(1) >> 4));
            let v2 = convert(((*s.add(1) & MASK_FOUR_BITS) << 2) | (*s.add(2) >> 6));
            let v3 = convert(*s.add(2) & MASK_SIX_BITS);

            *r = v0;
            *r.add(1) = v1;
            *r.add(2) = v2;
            *r.add(3) = v3;

            if v0 != 0 {
                decoded_len = rem_base + 1;
            }
            if v1 != 0 {
                decoded_len = rem_base + 2;
            }
            if v2 != 0 {
                decoded_len = rem_base + 3;
            }
            if v3 != 0 {
                decoded_len = rem_base + 4;
            }

            s = s.add(3);
            r = r.add(4);
            rem_base += 4;
        }
    }

    // Process remaining bytes without creating temporary slices.
    let rem = N % 3;
    if rem > 0 {
        unsafe {
            let s = src_ptr.add(chunks * 3);
            let r = dst_ptr.add(rem_base);
            let v0 = convert((*s) >> 2);
            *r = v0;
            if v0 != 0 {
                decoded_len = rem_base + 1;
            }

            if rem == 2 {
                let v1 = convert(((*s & MASK_TWO_BITS) << 4) | (*s.add(1) >> 4));
                *r.add(1) = v1;
                if v1 != 0 {
                    decoded_len = rem_base + 2;
                }
            }
        }
    }
    dst[..decoded_len].as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode::{encode, encode_core};

    const LONGEST: &str = "ultimate-august-champ";

    #[test]
    fn decodes_what_encode_gives() {
        for name in ["abc", "a-b", "a0p", "hello-hexaurl", LONGEST] {
            let bytes: [u8; 16] = encode(&name.to_uppercase()).unwrap();
            assert_eq!(decode::<16, 21>(&bytes).as_deref(), Ok(name));
            assert_eq!(decode_unchecked::<16, 21>(&bytes), name);
        }
    }

    #[test]
    fn every_other_value_of_one_byte_is_another_name_or_refused() {
        for name in ["abc", "hello-hexaurl", LONGEST] {
            let bytes: [u8; 16] = encode(name).unwrap();
            for at in 0..16 {
                for value in 0..=255 {
                    let mut other = bytes;
                    other[at] = value;
                    if let Ok(decoded) = decode::<16, 21>(&other) {
                        assert_eq!(encode(&decoded), Ok(other));
                    }
                }
            }
        }
    }

    /// All 2^24 values of three bytes: a value decodes exactly when encoding its text gives it
    /// back and its text is a name.
    #[test]
    fn exactly_the_encodings_decode() {
        for value in 0..1u32 << 24 {
            let [_, bytes @ ..] = value.to_be_bytes();
            let mut dst = [0; 4];
            let text = decode_unchecked_into::<3, 4>(&bytes, &mut dst);
            let encodes = encode::<3>(text) == Ok(bytes);
            assert_eq!(decode_into::<3, 4>(&bytes, &mut [0; 4]).is_ok(), encodes);
        }
    }

    #[test]
    fn spare_bits_are_refused() {
        let mut bytes: [u8; 16] = encode(LONGEST).unwrap();
        for spare in 1..=3 {
            bytes[15] = (bytes[15] & !MASK_TWO_BITS) | spare;
            assert_eq!(decode::<16, 21>(&bytes), Err(Error::NonCanonicalBytes));
        }
        let mut bytes: [u8; 8] = encode("abcdefghij").unwrap();
        bytes[7] |= 1;
        assert_eq!(decode::<8, 10>(&bytes), Err(Error::NonCanonicalBytes));
    }

    #[test]
    fn gaps_are_refused() {
        // Nothing, then something.
        let mut bytes = [0; 16];
        bytes[7] = 1;
        assert_eq!(decode::<16, 21>(&bytes), Err(Error::NonCanonicalBytes));
        // A name, a gap of a whole chunk, and a name.
        let mut bytes: [u8; 16] = encode("abcd").unwrap();
        bytes[6..9].copy_from_slice(&encode::<3>("efgh").unwrap());
        assert_eq!(decode::<16, 21>(&bytes), Err(Error::NonCanonicalBytes));
        // "a", a gap of one character, "cd".
        let mut bytes: [u8; 16] = encode("abcd").unwrap();
        bytes[0] &= !MASK_TWO_BITS;
        bytes[1] &= MASK_FOUR_BITS;
        assert_eq!(decode::<16, 21>(&bytes), Err(Error::InvalidCharacter));
    }

    #[test]
    fn codes_outside_the_alphabet_are_refused() {
        for code in 0..64u8 {
            let bytes = [code << 2 | 0b10, 0b0001_1000, 0b0110_0001];
            let known = matches!(code, 16..=25 | 33..=58);
            assert_eq!(decode::<3, 4>(&bytes).is_ok(), known, "{code}");
        }
        // 63 was the underscore.
        let bytes = [33 << 2 | 0b11, 0b1111_1000, 0b0110_0001];
        assert_eq!(decode::<3, 4>(&bytes), Err(Error::InvalidCharacter));
    }

    #[test]
    fn bytes_that_spell_no_name_are_refused() {
        assert_eq!(decode::<16, 21>(&[0; 16]), Err(Error::StringTooShort(3)));
        for (text, error) in [
            ("ab", Error::StringTooShort(3)),
            ("a--b", Error::ConsecutiveHyphens),
            ("-ab", Error::LeadingTrailingHyphen),
            ("ab-", Error::LeadingTrailingHyphen),
        ] {
            let bytes: [u8; 16] = encode_core(text.as_bytes());
            assert_eq!(decode::<16, 21>(&bytes), Err(error), "{text}");
        }
    }
}
