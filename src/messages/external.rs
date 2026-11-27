use crate::models::common::{GameView, Participant, TeamId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum Requests {
    Ping,
    Hello {
        name: String,
    },
    InitGameRequest {
        team_count: usize,
        width: usize,
        height: usize,
        cards_per_team: usize,
        hardcore: bool,
    },
    InitParticipantRequest {
        part: Participant,
        game_id: usize,
        team_id: TeamId,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum Responses {
    ServerNotice {
        text: String,
    },
    InitGameResponse {
        game_id: usize,
    },
    InitParticipantResponse {
        game_id: usize,
        part: Participant,
        team_id: TeamId,
        view: GameView,
    },
    ErrorResponse {
        text: String,
    },
}
