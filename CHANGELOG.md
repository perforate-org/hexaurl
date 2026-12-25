# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Breaking Changes

- There is one rule for names, and nothing to configure: 3 or more characters, letters, digits and
  single inner hyphens. `new`, `TryFrom`, `FromStr` and deserialization all use it. Before,
  `TryFrom` took names that `new` refused, and deserialization took any ASCII text and dropped
  what it could not encode, so that `abc.` was read as `abc`.
- The underscore is no longer in the alphabet. Its six-bit code, 63, is refused.
- Only the bytes that encoding gives are read. Before, `try_from_bytes` and `decode` took bytes
  with bits set after the end of the name, or after a gap, as values that spelled the same name
  but were not equal.
- Removed the `hexaurl-config` crate, and with it `Config`, `Composition`, `DelimiterRules` and
  every `*_with_config`, `*_minimal_config` and `compile_config` function.
- Removed `encode_quick`, `HexaUrl::new_quick`, `check_encoding_safe` and `validate_for_lookup`,
  which took text that is not a name. Use `encode` and `HexaUrl::new`.
- `HexaUrl::decode` and `decode_into` no longer return a `Result`, as a value always has a name.
  They replace `HexaUrl::decode_unchecked` and `decode_unchecked_into`.
- `HexaUrl::resize` returns a `Result` and never cuts a name short. It replaces `reallocate`, which
  let some names through that were one character too long.
- `HexaUrl::from_slice` is now `from_bytes_unchecked`.
- Removed `HexaUrl::is_empty`, as no name is empty.
- `Storable::from_bytes` panics on bytes that are not the encoding of a name.
- `Error` is `#[non_exhaustive]`, has `NonCanonicalBytes`, and lost the variants for underscores,
  configurations and byte lengths.
- Removed the `char` feature of `hexaurl-validate` and its `validate_char` module.

### Added

- `HexaUrl::skeleton`, which is equal for names that look alike, for refusing a name that is easily
  taken for another.

### Fixed

- `decode` with an `S` that does not fit `N` is a compile error instead of a panic.

## [0.1.0] - 2026-02-22

### Breaking Changes

- `hexaurl-config`:
  - `Config` is now a compiled, size-typed config: `Config<const N: usize>`.
  - `Config` is built directly via `Config::<N>::builder().build()`.
  - `DelimiterRules` leading/trailing controls are split:
    - removed `allow_leading_trailing_hyphens` / `allow_leading_trailing_underscores`
    - added `allow_leading_hyphens`, `allow_trailing_hyphens`, `allow_leading_underscores`, `allow_trailing_underscores`

- `hexaurl-validate`:
  - `validate_with_config` now accepts `&hexaurl_config::Config<N>`.
  - `compile_config::<N>` now takes/returns `Config<N>` (compatibility helper).
  - `validate_with_compiled_config` is retained as an alias-style entry point for the compiled path.

- `hexaurl`:
  - `decode_with_config` and `decode_into_with_config` now accept `&hexaurl_config::Config<N>`.
  - `encode_with_config` now accepts `&hexaurl_config::Config<N>`.
  - `encode_with_raw_config` has been removed.

### Docs

- Updated `crates/hexaurl-config/README.md` for `Config::<N>::builder()` workflow.
- Updated `crates/hexaurl-validate/README.md` for `Config<N>` validation workflow.

### Build

- Updated Rust edition to `2024`:
  - `hexaurl-config` (`crates/hexaurl-config/Cargo.toml`) from `2018` to `2024`
  - `hexaurl-validate` (`crates/hexaurl-validate/Cargo.toml`) from `2018` to `2024`
  - `hexaurl` (`crates/hexaurl/Cargo.toml`) from `2021` to `2024`
- Updated minimum supported Rust version (`rust-version`) to `1.85.0`:
  - `hexaurl-config` from `1.31.0` to `1.85.0`
  - `hexaurl-validate` from `1.74.0` to `1.85.0`
  - `hexaurl` from `1.71.0` to `1.85.0`
