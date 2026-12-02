use std::collections::BTreeSet;
use std::error::Error;

use hypha_domain::answers::Code;
use hypha_domain::ids::{ADJECTIVES, ALPHABET, ID_CHARS, MOST_ID_ATTEMPTS, NOUNS, mint, nickname, splitmix64};
use hypha_domain::kinds::{KINDS, Kind};

fn code_of(id: &str) -> &str {
    id.split_once('-').map_or("", |(_, code)| code)
}

#[test]
fn splitmix64_gives_the_published_sequence() {
    assert_eq!(splitmix64(0), 0xE220_A839_7B1D_CDAF);
    assert_eq!(splitmix64(0x9E37_79B9_7F4A_7C15), 0x6E78_9E6A_A1B9_65F4);
}

#[test]
fn an_id_is_the_kind_prefix_a_dash_and_four_characters_of_the_alphabet() -> Result<(), Box<dyn Error>> {
    for kind in KINDS {
        let id = mint(kind, 42, 0, 0)?;
        assert_eq!(Kind::of_id(&id), Some(kind));
        assert_eq!(code_of(&id).chars().count(), ID_CHARS);
        assert!(
            code_of(&id).chars().all(|character| ALPHABET.contains(character)),
            "{id}"
        );
    }
    assert_eq!(ALPHABET.chars().count(), 32);
    Ok(())
}

#[test]
fn the_same_entropy_ordinal_and_attempt_give_the_same_id() -> Result<(), Box<dyn Error>> {
    assert_eq!(mint(Kind::Task, 7, 1, 2)?, mint(Kind::Task, 7, 1, 2)?);
    assert_ne!(mint(Kind::Task, 7, 1, 2)?, mint(Kind::Task, 8, 1, 2)?);
    Ok(())
}

#[test]
fn every_ordinal_of_a_call_gets_its_own_id() -> Result<(), Box<dyn Error>> {
    let ids = (0..16)
        .map(|ordinal| mint(Kind::Finding, 99, ordinal, 0))
        .collect::<Result<BTreeSet<String>, _>>()?;
    assert_eq!(ids.len(), 16);
    Ok(())
}

#[test]
fn every_attempt_tries_another_id() -> Result<(), Box<dyn Error>> {
    let ids = (0..MOST_ID_ATTEMPTS)
        .map(|attempt| mint(Kind::Task, 99, 0, attempt))
        .collect::<Result<BTreeSet<String>, _>>()?;
    assert_eq!(ids.len(), MOST_ID_ATTEMPTS);
    assert_ne!(mint(Kind::Task, 99, 1, 0)?, mint(Kind::Task, 99, 0, 1)?);
    Ok(())
}

#[test]
fn after_the_last_attempt_the_call_is_refused() {
    let failure = mint(Kind::Task, 99, 0, MOST_ID_ATTEMPTS).err();
    let failure = failure.map(|failure| (failure.code, failure.message));
    assert_eq!(
        failure,
        Some((Code::Exists, "no free id: run the command again".to_owned()))
    );
}

#[test]
fn a_nickname_is_an_adjective_a_noun_and_four_characters() {
    for entropy in [0, 1, 2, u64::MAX] {
        let name = nickname(entropy);
        let parts: Vec<&str> = name.split('-').collect();
        let [adjective, noun, code] = parts.as_slice() else {
            assert_eq!(parts.len(), 3, "{name}");
            continue;
        };
        assert!(ADJECTIVES.contains(adjective), "{name}");
        assert!(NOUNS.contains(noun), "{name}");
        assert_eq!(code.chars().count(), ID_CHARS);
        assert!(code.chars().all(|character| ALPHABET.contains(character)), "{name}");
        assert_eq!(nickname(entropy), name);
    }
}

#[test]
fn nicknames_differ_with_the_entropy() {
    let names: BTreeSet<String> = (0..64).map(nickname).collect();
    assert_eq!(names.len(), 64);
    let words: BTreeSet<&str> = ADJECTIVES.iter().chain(NOUNS.iter()).copied().collect();
    assert_eq!(words.len(), 32);
    assert!(
        words
            .iter()
            .all(|word| word.chars().all(|character| character.is_ascii_lowercase()))
    );
}
