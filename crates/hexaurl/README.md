# hexaurl

Core encoding and decoding functionality for the HexaURL format, designed for performance and safety.

## Features

This crate delivers a robust implementation that includes:

- Encoding names into fixed-size bytes, and decoding them
- The `HexaUrl` types, which always hold a name (feature `struct-api`, on by default)
- `serde` (on by default), `candid`, `ic-stable` and `arbitrary` support

## Usage

```rust
use hexaurl::{encode, decode};
# fn main() -> Result<(), hexaurl::Error> {

// Encode a string with built-in validation
let input = "hello-world";
let encoded: [u8; 16] = encode(input)?;

// Decode back to a string with validation
let decoded = decode::<16, 21>(&encoded)?;
assert_eq!(decoded, input);
# Ok(())
# }
```

### Struct Usage

A `HexaUrl` is a key of 16 bytes that is compared, hashed and ordered without decoding it:

```rust
use std::collections::HashMap;
use hexaurl::HexaUrl;

let mut map = HashMap::new();
map.insert(HexaUrl::new("abc123").unwrap(), 42);

let key = HexaUrl::new("ABC123").unwrap();
assert_eq!(map.get(&key), Some(&42));

// Not a name, so not a key.
assert!(HexaUrl::new("abc_123").is_err());
```

## Implementation Details

The encoder transforms strings into a compact binary format through the following process:

- Maps each character to a 6-bit value using SIXBIT encoding.
- Packs four characters into three bytes.
- Fills the rest of the fixed size with zeros.

The decoder reverses this process to recover the original string:

- Unpacks three bytes into four characters.
- Correctly handles any partial chunks at the end of the input.
- Returns lowercase text.

## Safety

`encode` and `decode` check their input against the one rule for names, and `decode` also refuses bytes that `encode` does not give. The unchecked functions are for input that is already known to pass:

- `encode_unchecked`, `HexaUrl::new_unchecked` and `HexaUrl::from_bytes_unchecked` are `unsafe`, because other input makes a value that breaks what the types promise.
- `decode_unchecked` and `decode_unchecked_into` read any bytes, but the text is a name only if the bytes are the encoding of one.

For a complete guide, please refer to [the root README.md](https://github.com/perforate-org/hexaurl#readme).
