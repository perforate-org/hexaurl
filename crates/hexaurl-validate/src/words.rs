//! Reading a name eight bytes at a time.

/// The high bit of every byte.
const HIGH: u64 = repeat(0x80);

const fn repeat(byte: u8) -> u64 {
    u64::from_le_bytes([byte; 8])
}

/// What a name must not have.
#[derive(Clone, Copy)]
pub(crate) struct Found {
    pub(crate) foreign: bool,
    pub(crate) doubled_hyphen: bool,
}

/// High bits that mark bytes of the words read so far.
#[derive(Clone, Copy, Default)]
struct Marks {
    foreign: u64,
    doubled: u64,
}

impl Marks {
    /// Reads one word. Each sum below stays within its byte, as both terms are
    /// at most `0x7f`, so the marks are exact.
    #[inline(always)]
    fn read(&mut self, word: [u8; 8]) {
        let word = u64::from_le_bytes(word);
        let ascii = word & !HIGH;
        let lower = ascii | repeat(0x20);

        let letter = at_least(lower, b'a') & !at_least(lower, b'z' + 1);
        let digit = at_least(ascii, b'0') & !at_least(ascii, b'9' + 1);
        let hyphen = !at_least(ascii ^ repeat(b'-'), 1);

        self.foreign |= (word | !(letter | digit | hyphen)) & HIGH;
        self.doubled |= hyphen & (hyphen >> 8) & HIGH;
    }

    #[inline(always)]
    fn read_half(&mut self, half: [u8; 4]) {
        let [a, b, c, d] = half;
        self.read([a, b, c, d, b'0', b'0', b'0', b'0']);
    }
}

/// Sets the high bit of the bytes of `ascii` that are `least` or more.
#[inline(always)]
const fn at_least(ascii: u64, least: u8) -> u64 {
    ascii.wrapping_add(repeat(0x80 - least))
}

/// Looks through `name`. Each word starts at or before the last byte of the one
/// before, so every pair of neighbours is in some word.
#[inline(always)]
pub(crate) fn scan(name: &[u8]) -> Found {
    let mut marks = Marks::default();
    if let Some(last) = name.last_chunk::<8>() {
        let mut rest = name;
        while let Some(word) = rest.first_chunk::<8>() {
            marks.read(*word);
            rest = &rest[7..];
        }
        marks.read(*last);
    } else if let (Some(first), Some(last)) = (name.first_chunk::<4>(), name.last_chunk::<4>()) {
        marks.read_half(*first);
        marks.read_half(*last);
    } else {
        let mut word = [b'0'; 4];
        for (to, from) in word.iter_mut().zip(name) {
            *to = *from;
        }
        marks.read_half(word);
    }
    Found {
        foreign: marks.foreign != 0,
        doubled_hyphen: marks.doubled != 0,
    }
}
