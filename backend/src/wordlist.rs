use rand::seq::SliceRandom;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum WordListError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    NoListsFound,
    EmptyList {
        path: PathBuf,
    },
    InvalidFormat {
        path: PathBuf,
        line: usize,
    },
    NotEnoughWords {
        required: usize,
        available: usize,
    },
}

impl std::fmt::Display for WordListError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(f, "could not read {}: {source}", path.display())
            }
            Self::NoListsFound => write!(f, "no word-list files found in wordlist directory"),
            Self::EmptyList { path } => {
                write!(f, "word-list file {} contains no words", path.display())
            }
            Self::InvalidFormat { path, line } => write!(
                f,
                "word-list file {} has an invalid entry at line {line}; expected one entry per line without CSV or tab-separated fields",
                path.display()
            ),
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
            Self::Io { source, .. } => Some(source),
            Self::NoListsFound
            | Self::EmptyList { .. }
            | Self::InvalidFormat { .. }
            | Self::NotEnoughWords { .. } => None,
        }
    }
}

pub fn load_random_words(word_count: usize) -> Result<Vec<String>, WordListError> {
    load_random_words_from_directory(Path::new("./wordlist"), word_count)
}

pub(crate) fn load_random_words_from_directory(
    directory: &Path,
    word_count: usize,
) -> Result<Vec<String>, WordListError> {
    let entries = fs::read_dir(directory).map_err(|source| WordListError::Io {
        path: directory.to_owned(),
        source,
    })?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| WordListError::Io {
            path: directory.to_owned(),
            source,
        })?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        let file_type = entry.file_type().map_err(|source| WordListError::Io {
            path: path.clone(),
            source,
        })?;
        if file_type.is_file() {
            files.push(path);
        }
    }
    files.sort();
    if files.is_empty() {
        return Err(WordListError::NoListsFound);
    }

    let sources = files
        .into_iter()
        .map(|path| {
            File::open(&path)
                .map(|file| (path.clone(), file))
                .map_err(|source| WordListError::Io { path, source })
        })
        .collect::<Result<Vec<_>, _>>()?;
    random_words_from_readers(sources, word_count)
}

pub(crate) fn random_words_from_readers<R: Read>(
    sources: impl IntoIterator<Item = (PathBuf, R)>,
    word_count: usize,
) -> Result<Vec<String>, WordListError> {
    let mut seen = HashSet::new();
    let mut words = Vec::new();
    let mut source_count = 0;
    for (path, source) in sources {
        source_count += 1;
        append_usable_words(source, &path, &mut seen, &mut words)?;
    }
    if source_count == 0 {
        return Err(WordListError::NoListsFound);
    }
    select_random_words(words, word_count)
}

fn append_usable_words<R: Read>(
    source: R,
    path: &Path,
    seen: &mut HashSet<String>,
    words: &mut Vec<String>,
) -> Result<(), WordListError> {
    let reader = BufReader::new(source);
    let mut entries = 0;
    for (index, line) in reader.lines().enumerate() {
        let line = line.map_err(|source| WordListError::Io {
            path: path.to_owned(),
            source,
        })?;
        let word = line.trim();
        if word.is_empty() {
            continue;
        }
        if word.contains(',') || word.contains('\t') {
            return Err(WordListError::InvalidFormat {
                path: path.to_owned(),
                line: index + 1,
            });
        }
        entries += 1;
        if seen.insert(word.to_owned()) {
            words.push(word.to_owned());
        }
    }

    if entries == 0 {
        return Err(WordListError::EmptyList {
            path: path.to_owned(),
        });
    }
    Ok(())
}

fn select_random_words(
    mut words: Vec<String>,
    word_count: usize,
) -> Result<Vec<String>, WordListError> {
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
