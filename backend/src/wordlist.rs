use rand::seq::SliceRandom;
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::io::{BufRead, BufReader};

#[derive(Debug)]
pub enum WordListError {
    Io(std::io::Error),
    NotEnoughWords { required: usize, available: usize },
}

impl std::fmt::Display for WordListError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "could not read word list: {err}"),
            Self::NotEnoughWords {
                required,
                available,
            } => write!(
                f,
                "word list has {available} unique usable words, but the board needs {required}"
            ),
        }
    }
}

impl std::error::Error for WordListError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::NotEnoughWords { .. } => None,
        }
    }
}

pub fn load_random_words(word_count: usize) -> Result<Vec<String>, WordListError> {
    let file = File::open("./wordlist/words.txt").map_err(WordListError::Io)?;
    random_words_from_reader(file, word_count)
}

pub fn random_words_from_reader<R: Read>(
    source: R,
    word_count: usize,
) -> Result<Vec<String>, WordListError> {
    let reader = BufReader::new(source);
    let mut seen = HashSet::new();
    let mut words = Vec::new();
    for line in reader.lines() {
        let line = line.map_err(WordListError::Io)?;
        let word = line.trim();
        if word.is_empty() {
            continue;
        }
        if seen.insert(word.to_owned()) {
            words.push(word.to_owned());
        }
    }

    if words.len() < word_count {
        return Err(WordListError::NotEnoughWords {
            required: word_count,
            available: words.len(),
        });
    }

    words.shuffle(&mut rand::rng());
    words.truncate(word_count);
    Ok(words)
}
