use crate::answers::{Code, Failure};
use crate::kinds::Kind;

pub const ALPHABET: &str = "0123456789abcdefghjkmnpqrstvwxyz";
pub const ID_CHARS: usize = 4;
pub const MOST_ID_ATTEMPTS: usize = 8;
pub const NO_FREE_ID: &str = "no free id: run the command again";

pub const ADJECTIVES: [&str; 16] = [
    "amber", "brisk", "calm", "deft", "eager", "fair", "gentle", "hardy", "keen", "lively", "mellow", "nimble",
    "quiet", "rapid", "steady", "witty",
];

pub const NOUNS: [&str; 16] = [
    "badger", "crane", "finch", "fox", "hare", "heron", "ibis", "kite", "lynx", "marten", "newt", "otter", "owl",
    "raven", "stoat", "wren",
];

const BITS: u32 = 5;
const MASK: u64 = 31;
const WORD_MASK: u64 = 15;

#[must_use]
pub const fn splitmix64(seed: u64) -> u64 {
    let mut mixed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

pub fn mint(kind: Kind, entropy: u64, ordinal: usize, attempt: usize) -> Result<String, Failure> {
    if attempt >= MOST_ID_ATTEMPTS {
        return Err(Failure::new(Code::Exists, NO_FREE_ID));
    }
    let ordinal = u64::try_from(ordinal).unwrap_or_default();
    let attempt = u64::try_from(attempt).unwrap_or_default();
    let mixed = splitmix64(splitmix64(splitmix64(entropy) ^ ordinal) ^ attempt);
    Ok(format!("{}-{}", kind.prefix(), characters(mixed)))
}

#[must_use]
pub fn nickname(entropy: u64) -> String {
    let mixed = splitmix64(entropy);
    let adjective = word(&ADJECTIVES, mixed);
    let noun = word(&NOUNS, mixed >> 4);
    format!("{adjective}-{noun}-{}", characters(mixed >> 8))
}

fn word(words: &[&'static str; 16], bits: u64) -> &'static str {
    words
        .get(usize::try_from(bits & WORD_MASK).unwrap_or_default())
        .copied()
        .unwrap_or_default()
}

fn characters(bits: u64) -> String {
    (0..ID_CHARS)
        .map(|place| {
            let shift = u32::try_from(place).unwrap_or_default() * BITS;
            let index = usize::try_from((bits >> shift) & MASK).unwrap_or_default();
            ALPHABET.chars().nth(index).unwrap_or_default()
        })
        .collect()
}
