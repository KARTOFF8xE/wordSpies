use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum PlayerMessage {
    Ping,
    StartGame,
    LoginWord { field_index: u32, team: u8 },
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum GamemasterMessage {
    LoginNumwords { num_words: u16 },
}

#[derive(Debug, Serialize)]
pub struct Field {
    pub index: u32,
    pub word: String,
}

#[derive(Debug, Serialize)]
pub enum SuccessState {
    Correct,
    Failed,
    Died,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type")]
pub enum ServerMessage {
    Pong,
    StartGameResponse {
        words: Vec<Field>,
    },
    LoginNumWordsReponse {
        num_words: u16,
    },
    LoginWordResponse {
        field_index: u32,
        correct: SuccessState,
    },
}
