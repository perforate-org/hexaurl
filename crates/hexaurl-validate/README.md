# hexaurl-validate

What a HexaURL name is, without the encoding.

```rust
use hexaurl_validate::{Error, validate};

assert_eq!(validate::<16>("Hello-World"), Ok(()));
assert_eq!(validate::<16>("hello_world"), Err(Error::InvalidCharacter));
```

`N` in `validate::<N>` is the byte size of the encoded name. A name

- has 3 to `N * 4 / 3` characters,
- has only letters, digits and hyphens (`-`),
- does not start or end with a hyphen, and
- does not have two hyphens in a row.

There is one rule and nothing to configure. A program that wants fewer names,
such as longer ones only, checks that on top.

See [the root README.md](https://github.com/perforate-org/hexaurl#readme) for the encoding.
