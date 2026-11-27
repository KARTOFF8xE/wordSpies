use crate::models::common::Participant;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum Requests {
    Ping,
    Hello { name: String },
    InitGameRequest { team_count: usize },
    InitParticipantRequest { part: Participant, game_id: usize },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum Responses {
    ServerNotice { text: String },
    InitGameResponse { game_id: usize },
    InitParticipantResponse { game_id: usize, part: Participant },
    ErrorResponse { text: String },
}
