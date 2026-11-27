use rand::seq::SliceRandom;
use std::collections::HashSet;
use std::fs::File;
use std::io::Read;

#[derive(Debug)]
pub enum WordListError {
    Io(std::io::Error),
    Csv(csv::Error),
    MissingColumn(&'static str),
    NotEnoughWords { required: usize, available: usize },
}

impl std::fmt::Display for WordListError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "could not read word list: {err}"),
            Self::Csv(err) => write!(f, "could not parse word list: {err}"),
            Self::MissingColumn(column) => {
                write!(f, "word list is missing the {column} column")
            }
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
            Self::Csv(err) => Some(err),
            Self::MissingColumn(_) | Self::NotEnoughWords { .. } => None,
        }
    }
}

impl From<csv::Error> for WordListError {
    fn from(err: csv::Error) -> Self {
        Self::Csv(err)
    }
}

pub fn load_random_words(word_count: usize) -> Result<Vec<String>, WordListError> {
    let file = File::open("./wordlist/words.csv").map_err(WordListError::Io)?;
    random_words_from_reader(file, word_count)
}

pub fn random_words_from_reader<R: Read>(
    source: R,
    word_count: usize,
) -> Result<Vec<String>, WordListError> {
    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_reader(source);
    let headers = reader.headers()?.clone();
    let lemma_column = headers
        .iter()
        .position(|header| header == "Lemma")
        .ok_or(WordListError::MissingColumn("Lemma"))?;
    let type_column = headers
        .iter()
        .position(|header| header == "Wortart")
        .ok_or(WordListError::MissingColumn("Wortart"))?;

    let mut seen = HashSet::new();
    let mut words = Vec::new();
    for row in reader.records() {
        let row = row?;
        if row.get(type_column) == Some("Affix") {
            continue;
        }
        let Some(word) = row.get(lemma_column).filter(|word| !word.is_empty()) else {
            continue;
        };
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
