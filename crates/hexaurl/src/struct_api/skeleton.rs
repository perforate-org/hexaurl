use super::core::HexaUrlCore;
use crate::encode::encode_core;

/// What a name looks like: names that are easily taken for one another have equal skeletons.
///
/// A program that lets people pick names keeps the skeleton of each beside it, under a unique
/// constraint, and so refuses a name that looks like one that is taken. The name itself does not
/// change: it is compared, stored and shown as before.
///
/// Two names have the same skeleton exactly when they are the same after
///
/// 1. leaving out hyphens,
/// 2. reading `0` as `o`, and `1` and `i` as `l`, and
/// 3. reading `m` as `rn`, and `w` as `vv`.
///
/// The name and the idea are those of [Unicode UTS #39](https://www.unicode.org/reports/tr39/),
/// whose data has `0`, `1`, capital `I` and `m`. The case of a name is not kept, so a small `i`
/// may have been typed, or be shown, as a capital one.
///
/// A skeleton is not a name and is not for showing, so it does not turn into text. These rules are
/// part of what is stored: a version that changes them says so as a breaking change, and stored
/// skeletons are then made again from the names.
///
/// # Examples
///
/// ```rust
/// use hexaurl::HexaUrl;
/// use std::collections::HashMap;
///
/// let mut taken = HashMap::new();
/// let name = HexaUrl::new("modern-mail").unwrap();
/// taken.insert(name.skeleton(), name);
///
/// let other = HexaUrl::new("modemmai1").unwrap();
/// assert_ne!(other, name);
/// assert_eq!(taken.get(&other.skeleton()), Some(&name));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Skeleton<const N: usize>([u8; N]);

impl<const N: usize> Skeleton<N> {
    /// Returns the bytes to store. They are equal exactly when the skeletons are.
    #[inline(always)]
    pub const fn as_bytes(&self) -> &[u8; N] {
        &self.0
    }
}

impl<const N: usize> AsRef<[u8]> for Skeleton<N> {
    #[inline(always)]
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl<const N: usize, const S: usize> HexaUrlCore<N, S> {
    /// Returns what this name looks like, to find names that are easily taken for it.
    pub fn skeleton(&self) -> Skeleton<N> {
        let mut name = [0; S];
        let mut seen = Seen {
            text: [0; S],
            len: 0,
        };
        for byte in self.decode_into(&mut name).bytes() {
            seen.push(byte);
        }
        Skeleton(encode_core(seen.text()))
    }
}

/// The skeleton as text, written with `m` for `rn` and `w` for `vv`, as that never takes more
/// room than the name.
struct Seen<const S: usize> {
    text: [u8; S],
    len: usize,
}

impl<const S: usize> Seen<S> {
    fn text(&self) -> &[u8] {
        &self.text[..self.len]
    }

    fn push(&mut self, byte: u8) {
        let byte = match byte {
            b'-' => return,
            b'0' => b'o',
            b'1' | b'i' => b'l',
            other => other,
        };
        match (self.text[..self.len].last_mut(), byte) {
            (Some(last @ b'r'), b'n') => *last = b'm',
            (Some(last @ b'v'), b'v') => *last = b'w',
            (Some(last @ b'v'), b'w') => {
                // Three strokes of `v`: the first two are the `w`.
                *last = b'w';
                self.append(b'v');
            }
            _ => self.append(byte),
        }
    }

    fn append(&mut self, byte: u8) {
        self.text[self.len] = byte;
        self.len += 1;
    }
}

#[cfg(test)]
mod tests {
    use crate::HexaUrl;
    use std::collections::HashMap;

    /// The definition, word for word.
    fn read(name: &str) -> String {
        name.replace('-', "")
            .replace('0', "o")
            .replace(['1', 'i'], "l")
            .replace('m', "rn")
            .replace('w', "vv")
    }

    fn alike(a: &str, b: &str) -> bool {
        let [a, b] = [a, b].map(|name| HexaUrl::new(name).unwrap().skeleton());
        a == b
    }

    #[test]
    fn names_that_look_alike() {
        for (a, b) in [
            ("foo", "f00"),
            ("mail", "MAIL"),
            ("mail", "mall"),
            ("mail", "mai1"),
            ("modern", "modem"),
            ("vvhite", "white"),
            ("foo-bar", "foobar"),
            ("bar-name", "barname"),
            ("vvw", "wvv"),
        ] {
            assert!(alike(a, b), "{a} {b}");
        }
    }

    #[test]
    fn names_that_do_not() {
        for (a, b) in [
            ("clock", "dock"),
            ("cat", "car"),
            ("face", "fac3"),
            ("bus5", "buss"),
            ("live", "love"),
        ] {
            assert!(!alike(a, b), "{a} {b}");
        }
    }

    /// Every name of 3 to 6 characters over those that take part in a rule, and one that does not.
    #[test]
    fn equal_exactly_when_the_definition_says_so() {
        const CHARACTERS: [char; 9] = ['-', '0', 'o', 'i', 'r', 'n', 'm', 'v', 'w'];
        let mut skeletons = HashMap::new();
        let mut readings = HashMap::new();
        let mut names = vec![String::new()];
        for len in 1..=6 {
            names = names
                .iter()
                .flat_map(|name| CHARACTERS.map(|c| format!("{name}{c}")))
                .collect();
            for name in names.iter().filter(|_| len >= 3) {
                let Ok(value) = HexaUrl::new(name) else {
                    continue;
                };
                let (skeleton, reading) = (value.skeleton(), read(name));
                let known = skeletons.entry(skeleton).or_insert_with(|| reading.clone());
                assert_eq!(*known, reading, "{name}");
                let known = readings.entry(reading).or_insert(skeleton);
                assert_eq!(*known, skeleton, "{name}");
            }
        }
        assert!(readings.len() > 1000);
    }

    #[test]
    fn a_full_name_has_a_skeleton() {
        for full in ["w", "m", "v", "a", "0"] {
            let name = HexaUrl::new(&full.repeat(21)).unwrap();
            assert_ne!(name.skeleton().as_bytes(), &[0; 16]);
        }
    }

    /// The bytes are stored, so they must not change.
    #[test]
    fn layout() {
        let skeleton = HexaUrl::new("0-1irnvv").unwrap().skeleton();
        // SAFETY: the text is a name.
        let written = unsafe { HexaUrl::new_unchecked("ollmw") };
        assert_eq!(skeleton.as_bytes(), written.as_bytes());
        assert_eq!(skeleton.as_ref(), written.as_bytes());
    }
}
