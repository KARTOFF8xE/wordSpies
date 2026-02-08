use csv::ReaderBuilder;
use rand::{rng, seq::SliceRandom};

use crate::endpoints::{self, messages::Field};

fn read_csv(path: String) -> Result<Vec<String>, String> {
    let mut rdr = ReaderBuilder::new()
        .from_path(path)
        .map_err(|e| e.to_string())?;

    let mut v: Vec<String> = Vec::new();
    for result in rdr.records() {
        let record = result.map_err(|e| e.to_string())?;
        if let Some(entry) = record.get(0) {
            let c = entry.to_string().chars().next().unwrap_or('-');
            let n = c as u16;
            if (65..=90).contains(&n) || (97..=122).contains(&n) {
                v.push(entry.to_string())
            }
        }
    }
    if v.len() < 25 {
        panic!("too less words in file");
    }
    v.shuffle(&mut rng());

    v.resize(25, "".to_string());
    Ok(v)
}

pub fn get_fields() -> Result<Vec<Field>, String> {
    let mut fields: Vec<endpoints::messages::Field> = Vec::new();

    let words = read_csv("./wordlist/words.csv".to_string()).unwrap();
    for (i, word) in (0_u32..).zip(words.into_iter()) {
        fields.push(Field {
            index: i,
            word: word.clone(),
        });
        println!("{} -> word: {}", i, word);
    }

    Ok(fields)
}
