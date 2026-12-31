# HexaURL

![HexaURL logo](https://github.com/perforate-org/hexaurl/blob/main/assets/logo.png?raw=true)

HexaURL is a character code that implements a lightweight text format using six-bit character encoding. It is made for case-insensitive names in URLs and identifiers, and for using them as keys.

## Features

- **Fixed Size**: A name of up to 21 characters is one 16-byte value, and other sizes are there
- **One Value per Name**: Two values are equal exactly when the names are, letter case aside
- **One Rule**: What a name is does not depend on how a value was made: from text, from bytes, or by deserialization
- **Fast**: Comparing, hashing and ordering work on the bytes; encoding and decoding do not allocate

## Installation

```sh
cargo add hexaurl
```

## Quick Start

```rust
use hexaurl::HexaUrl;

fn main() -> Result<(), hexaurl::Error> {
    let input = "Hello-World";

    // Encode the string to HexaURL format
    let encoded = HexaUrl::new(input)?;

    assert_eq!(encoded.to_string(), input.to_lowercase());
    Ok(())
}
```

## Names

A name

- has 3 to 21 characters (`N * 4 / 3` for `N` bytes),
- has only letters (a-z), digits (0-9) and hyphens (`-`),
- does not start or end with a hyphen, and
- does not have two hyphens in a row.

Uppercase letters are accepted and stand for the lowercase ones: decoding gives lowercase.

There is nothing to configure, so a `HexaUrl` means the same everywhere. A program that wants fewer names, such as longer ones only, checks that on top. Names of up to 63 characters are also valid DNS labels, and none of them is a Punycode label (`xn--…`).

The underscore is not in the alphabet: `foo-bar` and `foo_bar` would be two names that people take for one.

## Bytes

A name has one encoding. `HexaUrl::try_from_bytes`, `decode` and the other ways to read bytes refuse everything else: codes outside the alphabet, gaps, and bits set after the end of the name, such as the two bits that 21 characters leave over in 16 bytes. So a unique constraint on the bytes is a unique constraint on the names.

## Names That Look Alike

`name.skeleton()` is equal for names that are easily taken for one another, such as `modern-mail` and `modemmai1`. Put a unique constraint on it to refuse a name that looks like one that is taken; the names themselves stay as they are.

- Hyphens are left out: `foo-bar` and `foobar`
- `0` is `o`; `1` and `i` are `l`: `mail`, `mall` and `mai1`
- `rn` is `m`, and `vv` is `w`: `modern` and `modem`

This also refuses some honest pairs, such as `mail` and `mall`. Among the 9,567 most common English words of three letters or more, registering them all would refuse 18.

## Errors

- `StringTooShort`, `StringTooLong`: The length is out of range
- `InvalidCharacter`: A character is not a letter, a digit or a hyphen
- `ConsecutiveHyphens`: Two hyphens are next to each other
- `LeadingTrailingHyphen`: A hyphen is at the start or the end
- `InvalidLength`: A byte slice does not have the size of the type
- `NonCanonicalBytes`: Something comes after the end of the name in the bytes

## License

This project is licensed under either of [Apache License, Version 2.0](./LICENSE-APACHE) or [MIT License](./LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in
the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any
additional terms or conditions. [`CONTRIBUTING.md`](CONTRIBUTING.md) says more.
