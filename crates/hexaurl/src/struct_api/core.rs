use crate::{
    Error, MASK_FOUR_BITS, MASK_SIX_BITS, MASK_TWO_BITS,
    decode::{decode_into, decode_unchecked, decode_unchecked_into},
    encode::{encode, encode_unchecked},
    utils::len,
};
use std::{fmt, str};

/// A name, kept as its encoding in `N` bytes.
///
/// Every value is a name, as [`validate`](crate::validate::validate()) defines it, and a name has
/// one value: `==` on values is `==` on names, letter case aside. `Ord` is the order of the
/// lowercase names.
///
/// It is used through the aliases [`HexaUrl8`](super::HexaUrl8) to
/// [`HexaUrl256`](super::HexaUrl256), and is public itself with the `pub-struct-core` feature.
///
/// # Generic Parameters
///
/// - `N`: The number of bytes.
/// - `S`: The most characters a name has, `N * 4 / 3`. The compiler cannot derive it until
///   [generic_const_exprs](https://github.com/rust-lang/rust/issues/76560) is stable; decoding
///   with another `S` does not compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HexaUrlCore<const N: usize, const S: usize>([u8; N]);

// Without the feature the type is not public, and the lint does not look at it.
#[cfg_attr(
    feature = "pub-struct-core",
    expect(
        clippy::len_without_is_empty,
        reason = "a name is never empty, so there is nothing to ask"
    )
)]
impl<const N: usize, const S: usize> HexaUrlCore<N, S> {
    /// Encodes a name. `TryFrom`, `FromStr` and deserialization do the same.
    ///
    /// # Errors
    ///
    /// Returns an error if `input` is not a name; see
    /// [`validate`](crate::validate::validate()).
    #[inline]
    pub fn new(input: &str) -> Result<Self, Error> {
        encode(input).map(Self)
    }

    /// Encodes a name without checking that it is one.
    ///
    /// # Safety
    ///
    /// [`validate::<N>(input)`](crate::validate::validate()) must be `Ok`.
    #[inline(always)]
    pub unsafe fn new_unchecked(input: &str) -> Self {
        // SAFETY: the caller upholds the same condition.
        Self(unsafe { encode_unchecked(input) })
    }

    /// Takes the bytes of a name, as [`as_bytes`](Self::as_bytes) gives them.
    ///
    /// # Errors
    ///
    /// Returns an error if the bytes are not the encoding of a name. Bytes that only look like
    /// one when decoded, with bits set after the end of the name, are refused too.
    #[inline]
    pub fn try_from_bytes(bytes: &[u8; N]) -> Result<Self, Error> {
        decode_into::<N, S>(bytes, &mut [0; S])?;
        Ok(Self(*bytes))
    }

    /// Takes the bytes of a name without checking them.
    ///
    /// # Safety
    ///
    /// The bytes must come from [`as_bytes`](Self::as_bytes) of a value of this size.
    #[inline]
    pub const unsafe fn from_bytes_unchecked(bytes: &[u8; N]) -> Self {
        Self(*bytes)
    }

    /// Returns the name, in lowercase.
    #[inline]
    pub fn decode(&self) -> String {
        decode_unchecked::<N, S>(&self.0)
    }

    /// Writes the name, in lowercase, into a caller's buffer, without allocating.
    #[inline]
    pub fn decode_into<'a>(&self, dst: &'a mut [u8; S]) -> &'a str {
        decode_unchecked_into::<N, S>(&self.0, dst)
    }

    /// Returns the encoding.
    #[inline(always)]
    pub const fn as_bytes(&self) -> &[u8; N] {
        &self.0
    }

    /// Returns the most characters a name of this size has.
    #[inline(always)]
    pub const fn capacity() -> usize {
        S
    }

    /// Returns the number of characters of the name.
    ///
    /// O(log N)
    #[inline(always)]
    pub fn len(&self) -> usize {
        let byte_len = len(&self.0);

        // Calculate base length from full 3-byte chunks
        let base_len = byte_len / 3 * 4;

        // Handle remaining bytes and trailing zeros
        let remainder = byte_len % 3;
        let last_byte = self.0[byte_len - 1];

        match remainder {
            0 if last_byte & MASK_SIX_BITS == 0 => base_len - 1,
            0 => base_len,
            1 if last_byte & MASK_TWO_BITS == 0 => base_len + 1,
            1 => base_len + 2,
            _ if last_byte & MASK_FOUR_BITS == 0 => base_len + 2,
            _ => base_len + 3,
        }
    }

    /// Returns the same name in `M` bytes.
    ///
    /// # Errors
    ///
    /// Returns [`Error::StringTooLong`] if the name does not fit.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use hexaurl::{Error, struct_api::{HexaUrl8, HexaUrl16}};
    ///
    /// let short = HexaUrl16::new("hello").unwrap();
    /// assert_eq!(short.resize(), HexaUrl8::new("hello"));
    ///
    /// let long = HexaUrl16::new("hello-world").unwrap();
    /// assert_eq!(long.resize::<8, 10>(), Err(Error::StringTooLong(10)));
    /// ```
    pub fn resize<const M: usize, const T: usize>(&self) -> Result<HexaUrlCore<M, T>, Error> {
        if self.len() > T {
            return Err(Error::StringTooLong(T));
        }
        let mut bytes = [0; M];
        let kept = N.min(M);
        bytes[..kept].copy_from_slice(&self.0[..kept]);
        Ok(HexaUrlCore(bytes))
    }
}

impl<const N: usize, const S: usize> fmt::Display for HexaUrlCore<N, S> {
    /// Formats the `HexaUrlCore` as its decoded string representation.
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.decode_into(&mut [0; S]))
    }
}

impl<const N: usize, const S: usize> From<HexaUrlCore<N, S>> for String {
    /// Converts the `HexaUrlCore` into its decoded string representation.
    #[inline]
    fn from(value: HexaUrlCore<N, S>) -> String {
        value.decode()
    }
}

impl<const N: usize, const S: usize> TryFrom<String> for HexaUrlCore<N, S> {
    type Error = Error;

    /// Attempts to create a `HexaUrlCore` from a String.
    ///
    /// # Errors
    ///
    /// Returns an `Error` if validation fails or conversion is impossible.
    #[inline]
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from(&value)
    }
}

impl<const N: usize, const S: usize> TryFrom<&String> for HexaUrlCore<N, S> {
    type Error = Error;

    /// Attempts to create a `HexaUrlCore` from a String reference.
    ///
    /// # Errors
    ///
    /// Returns an `Error` if validation fails or conversion is impossible.
    #[inline]
    fn try_from(value: &String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl<const N: usize, const S: usize> TryFrom<&str> for HexaUrlCore<N, S> {
    type Error = Error;

    /// Attempts to create a `HexaUrlCore` from a String reference.
    ///
    /// # Errors
    ///
    /// Returns an `Error` if validation fails or conversion is impossible.
    #[inline]
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl<const N: usize, const S: usize> TryFrom<&[u8]> for HexaUrlCore<N, S> {
    type Error = Error;

    /// Attempts to create a `HexaUrlCore` from a byte slice.
    ///
    /// # Errors
    ///
    /// Returns an `Error` if:
    /// - The slice length doesn't match N
    /// - The bytes fail validation
    #[inline]
    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        let bytes = value.try_into().map_err(|_| Error::InvalidLength)?;
        Self::try_from_bytes(bytes)
    }
}

impl<const N: usize, const S: usize> TryFrom<[u8; N]> for HexaUrlCore<N, S> {
    type Error = Error;

    /// Attempts to create a `HexaUrlCore` from a fixed-size byte array.
    ///
    /// # Errors
    ///
    /// Returns an `Error` if the bytes fail validation.
    #[inline(always)]
    fn try_from(bytes: [u8; N]) -> Result<Self, Self::Error> {
        Self::try_from_bytes(&bytes)
    }
}

impl<const N: usize, const S: usize> TryFrom<&[u8; N]> for HexaUrlCore<N, S> {
    type Error = Error;

    /// Attempts to create a `HexaUrlCore` from a reference to a fixed-size byte array.
    ///
    /// # Errors
    ///
    /// Returns an `Error` if the bytes fail validation.
    #[inline(always)]
    fn try_from(bytes: &[u8; N]) -> Result<Self, Self::Error> {
        Self::try_from_bytes(bytes)
    }
}

impl<const N: usize, const S: usize> AsRef<[u8; N]> for HexaUrlCore<N, S> {
    /// Provides a reference to the underlying fixed-size byte array.
    #[inline(always)]
    fn as_ref(&self) -> &[u8; N] {
        &self.0
    }
}

impl<const N: usize, const S: usize> AsRef<[u8]> for HexaUrlCore<N, S> {
    /// Provides a reference to the underlying bytes as a slice.
    #[inline(always)]
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl<const N: usize, const S: usize> str::FromStr for HexaUrlCore<N, S> {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[cfg(feature = "serde")]
mod serde_impl {
    use super::*;

    #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
    impl<const N: usize, const S: usize> serde::Serialize for HexaUrlCore<N, S> {
        fn serialize<Ser: serde::Serializer>(
            &self,
            serializer: Ser,
        ) -> Result<Ser::Ok, Ser::Error> {
            if serializer.is_human_readable() {
                self.to_string().serialize(serializer)
            } else {
                serializer.serialize_bytes(self.as_bytes())
            }
        }
    }

    pub(crate) mod deserialize {
        use super::HexaUrlCore;
        use std::convert::TryFrom;

        #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
        pub(crate) struct HexaUrlVisitor<const N: usize, const S: usize>;

        #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
        #[allow(clippy::needless_lifetimes)]
        impl<'de, const N: usize, const S: usize> serde::de::Visitor<'de> for HexaUrlVisitor<N, S> {
            type Value = HexaUrlCore<N, S>;

            #[cfg_attr(coverage_nightly, coverage(off))]
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "a HexaURL name, or its {N} bytes")
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                HexaUrlCore::new(value).map_err(E::custom)
            }

            fn visit_bytes<E>(self, value: &[u8]) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                HexaUrlCore::try_from(value).map_err(E::custom)
            }
        }
    }

    #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
    impl<'de, const N: usize, const S: usize> serde::Deserialize<'de> for HexaUrlCore<N, S> {
        fn deserialize<D: serde::Deserializer<'de>>(
            deserializer: D,
        ) -> Result<HexaUrlCore<N, S>, D::Error> {
            use serde::de::Error;
            if deserializer.is_human_readable() {
                deserializer
                    .deserialize_str(deserialize::HexaUrlVisitor)
                    .map_err(D::Error::custom)
            } else {
                deserializer
                    .deserialize_bytes(deserialize::HexaUrlVisitor)
                    .map_err(D::Error::custom)
            }
        }
    }
}

#[cfg(feature = "arbitrary")]
#[cfg_attr(docsrs, doc(cfg(feature = "arbitrary")))]
impl<'a, const N: usize, const S: usize> arbitrary::Arbitrary<'a> for HexaUrlCore<N, S> {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        use crate::validate::MIN_LENGTH;

        const LETTERS_AND_DIGITS: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";

        let len = u.int_in_range(MIN_LENGTH..=S)?;
        let mut name = String::with_capacity(len);
        for at in 0..len {
            let inner = at > 0 && at < len - 1 && !name.ends_with('-');
            let byte = if inner && u.ratio(1, 8)? {
                b'-'
            } else {
                *u.choose(LETTERS_AND_DIGITS)?
            };
            name.push(char::from(byte));
        }
        Self::new(&name).map_err(|_| arbitrary::Error::IncorrectFormat)
    }
}

#[cfg(feature = "candid")]
mod candid {
    use super::HexaUrlCore;
    use candid::{
        CandidType,
        types::{Serializer, Type, TypeInner},
    };

    #[cfg_attr(docsrs, doc(cfg(feature = "candid")))]
    impl<const N: usize, const S: usize> CandidType for HexaUrlCore<N, S> {
        fn _ty() -> Type {
            TypeInner::Vec(TypeInner::Nat8.into()).into()
        }
        fn idl_serialize<Ser>(&self, serializer: Ser) -> Result<(), Ser::Error>
        where
            Ser: Serializer,
        {
            serializer.serialize_blob(self.as_bytes())
        }
    }
}

#[cfg(feature = "ic-stable")]
mod ic {
    use super::HexaUrlCore;
    use ic_stable_structures::storable::{Bound, Storable};
    use std::borrow::Cow;

    /// Implements the [`Storable`] trait for [`HexaUrlCore`] for use with Internet Computer stable structures.
    #[cfg_attr(docsrs, doc(cfg(feature = "ic-stable")))]
    impl<const N: usize, const S: usize> Storable for HexaUrlCore<N, S> {
        fn to_bytes(&self) -> Cow<'_, [u8]> {
            Cow::Borrowed(&self.0[..])
        }

        fn into_bytes(self) -> Vec<u8> {
            self.0.to_vec()
        }

        /// # Panics
        ///
        /// Panics if the bytes are not the encoding of a name. The trait has no way to return
        /// an error, and [`to_bytes`](Self::to_bytes) never wrote such bytes.
        fn from_bytes(bytes: Cow<[u8]>) -> Self {
            Self::try_from(&*bytes).expect("stored bytes are the encoding of a name")
        }

        const BOUND: Bound = Bound::Bounded {
            max_size: N as u32,
            is_fixed_size: true,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::struct_api::{HexaUrl8, HexaUrl256};
    use std::collections::{BTreeMap, HashMap};

    type Name = HexaUrlCore<16, 21>;

    const NAMES: [&str; 6] = [
        "abc",
        "a0p",
        "hello",
        "hello-world",
        "hello-world1",
        "ultimate-august-champ",
    ];
    const NOT_NAMES: [&str; 9] = [
        "", "a", "ab", "a_b", "a-_b", "a--b", "xn--abc", "-abc", "abc.",
    ];

    #[test]
    fn a_name_comes_back_in_lowercase() {
        for name in NAMES {
            let value = Name::new(&name.to_uppercase()).unwrap();
            assert_eq!(value.decode(), name);
            assert_eq!(value.decode_into(&mut [0; 21]), name);
            assert_eq!(value.to_string(), name);
            assert_eq!(String::from(value), name);
            assert_eq!(value.len(), name.len());
        }
    }

    #[test]
    fn every_way_from_text_takes_the_same_names() {
        for text in NAMES.into_iter().chain(NOT_NAMES) {
            let value = Name::new(text);
            assert_eq!(value.is_ok(), NAMES.contains(&text), "{text}");
            assert_eq!(Name::try_from(text), value);
            assert_eq!(Name::try_from(&text.to_owned()), value);
            assert_eq!(Name::try_from(text.to_owned()), value);
            assert_eq!(text.parse(), value);
        }
    }

    #[test]
    fn every_way_from_bytes_takes_the_same_bytes() {
        for name in NAMES {
            let value = Name::new(name).unwrap();
            let bytes: &[u8; 16] = value.as_ref();
            let slice: &[u8] = value.as_ref();
            assert_eq!(Name::try_from_bytes(bytes), Ok(value));
            assert_eq!(Name::try_from(bytes), Ok(value));
            assert_eq!(Name::try_from(*bytes), Ok(value));
            assert_eq!(Name::try_from(slice), Ok(value));
            // SAFETY: the bytes come from a value of this size.
            assert_eq!(unsafe { Name::from_bytes_unchecked(bytes) }, value);

            let mut spare = *bytes;
            spare[15] |= 1;
            let refused = Err(Error::NonCanonicalBytes);
            assert_eq!(Name::try_from_bytes(&spare), refused);
            assert_eq!(Name::try_from(&spare), refused);
            assert_eq!(Name::try_from(spare), refused);
            assert_eq!(Name::try_from(&spare[..]), refused);
        }
        assert_eq!(Name::try_from(&[0; 15][..]), Err(Error::InvalidLength));
        assert_eq!(Name::try_from(&[0; 17][..]), Err(Error::InvalidLength));
    }

    #[test]
    fn unchecked_agrees_with_checked() {
        for name in NAMES {
            // SAFETY: every one is a name.
            let value = unsafe { Name::new_unchecked(name) };
            assert_eq!(Name::new(name), Ok(value));
        }
    }

    #[test]
    fn values_are_keys() {
        let value = Name::new("hello").unwrap();
        assert_eq!(HashMap::from([(value, 1)]).get(&value), Some(&1));
        assert_eq!(BTreeMap::from([(value, 1)]).get(&value), Some(&1));
    }

    #[test]
    fn values_are_ordered_as_names() {
        let mut names = ["abc", "ab-c", "ab0", "abcd", "abz", "b00", "0zz"];
        let mut values = names.map(|name| Name::new(name).unwrap());
        names.sort_unstable();
        values.sort_unstable();
        assert_eq!(values.map(|value| value.decode()), names);
    }

    #[test]
    fn resize_keeps_the_name_or_fails() {
        for name in NAMES {
            let value = Name::new(name).unwrap();
            assert_eq!(value.resize(), HexaUrl256::new(name));
            assert_eq!(value.resize(), HexaUrl8::new(name));
        }
        // 11 characters whose encoding has only 8 bytes that are not 0.
        let value = Name::new("aaaaaaaaaad").unwrap();
        assert_eq!(value.as_bytes()[8], 0);
        assert_eq!(value.resize::<8, 10>(), Err(Error::StringTooLong(10)));
    }

    #[cfg(feature = "serde")]
    mod serde_impl {
        use super::*;
        use serde::{
            Deserialize,
            de::{
                IntoDeserializer,
                value::{BytesDeserializer, Error as ValueError},
            },
        };

        #[test]
        fn text_takes_the_same_names() {
            for text in NAMES.into_iter().chain(NOT_NAMES) {
                let json = serde_json::to_string(text).unwrap();
                let read: Option<Name> = serde_json::from_str(&json).ok();
                assert_eq!(read, Name::new(text).ok(), "{text}");
            }
            let value = Name::new("Hello").unwrap();
            assert_eq!(serde_json::to_string(&value).unwrap(), "\"hello\"");
        }

        #[test]
        fn bytes_take_the_same_bytes() {
            let value = Name::new("hello").unwrap();
            let read = |bytes: &[u8]| {
                let bytes: BytesDeserializer<'_, ValueError> = bytes.into_deserializer();
                Name::deserialize(NotReadable(bytes)).ok()
            };
            assert_eq!(read(value.as_bytes()), Some(value));
            let mut spare = *value.as_bytes();
            spare[15] |= 1;
            assert_eq!(read(&spare), None);
        }

        /// A format that is not human-readable, which `serde_json` is.
        struct NotReadable<D>(D);

        impl<'de, D: serde::Deserializer<'de>> serde::Deserializer<'de> for NotReadable<D> {
            type Error = D::Error;

            fn deserialize_any<V: serde::de::Visitor<'de>>(
                self,
                visitor: V,
            ) -> Result<V::Value, D::Error> {
                self.0.deserialize_any(visitor)
            }

            fn is_human_readable(&self) -> bool {
                false
            }

            serde::forward_to_deserialize_any! {
                bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char str string bytes byte_buf option
                unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier
                ignored_any
            }
        }
    }

    #[cfg(feature = "candid")]
    mod candid_impl {
        use super::*;
        use ::candid::{CandidType, Decode, Encode, types::TypeInner};

        #[test]
        fn is_a_blob() {
            assert_eq!(Name::_ty(), TypeInner::Vec(TypeInner::Nat8.into()).into());
            let value = Name::new("hello").unwrap();
            let encoded = Encode!(&value).unwrap();
            assert_eq!(Decode!(&encoded, Name).unwrap(), value);
        }
    }

    #[cfg(feature = "ic-stable")]
    mod storable_impl {
        use super::*;
        use ic_stable_structures::Storable;

        #[test]
        fn stored_bytes_come_back() {
            let value = Name::new("hello").unwrap();
            assert_eq!(Name::from_bytes(value.to_bytes()), value);
            assert_eq!(value.into_bytes(), value.as_bytes());
        }

        #[test]
        #[should_panic(expected = "stored bytes are the encoding of a name")]
        fn other_bytes_do_not() {
            Name::from_bytes(vec![1; 16].into());
        }
    }

    #[cfg(feature = "arbitrary")]
    mod arbitrary_impl {
        use super::*;
        use arbitrary::Arbitrary;
        use arbtest::arbtest;

        #[test]
        fn arbitrary_values_are_names() {
            fn check<const N: usize, const S: usize>(
                u: &mut arbitrary::Unstructured<'_>,
            ) -> arbitrary::Result<()> {
                let value = HexaUrlCore::<N, S>::arbitrary(u)?;
                let name = value.decode();
                assert_eq!(HexaUrlCore::new(&name), Ok(value));
                assert_eq!(HexaUrlCore::try_from_bytes(value.as_bytes()), Ok(value));
                assert_eq!(value.len(), name.len());

                let other = HexaUrlCore::<N, S>::arbitrary(u)?;
                assert_eq!(value.cmp(&other), name.cmp(&other.decode()));
                Ok(())
            }
            arbtest(check::<8, 10>).budget_ms(300).run();
            arbtest(check::<16, 21>).budget_ms(300).run();
            arbtest(check::<32, 42>).budget_ms(300).run();
        }

        /// The value of any bytes that are taken gives those bytes back.
        #[test]
        fn bytes_that_are_taken_are_the_encoding() {
            arbtest(|u| {
                let bytes: [u8; 3] = u.arbitrary()?;
                if let Ok(value) = HexaUrlCore::<3, 4>::try_from_bytes(&bytes) {
                    assert_eq!(HexaUrlCore::new(&value.decode()), Ok(value));
                    assert_eq!(value.as_bytes(), &bytes);
                }
                Ok(())
            })
            .budget_ms(300)
            .run();
        }
    }
}
