use crate::models::common::{GameView, GuessOutcome, Participant, TeamId};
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
        #[serde(default)]
        team_id: Option<TeamId>,
    },
    SubmitClueRequest {
        game_id: usize,
        clue: String,
        word_count: u32,
    },
    SubmitGuessRequest {
        game_id: usize,
        field_index: u32,
    },
    SkipTurnRequest {
        game_id: usize,
    },
    GetGameViewRequest {
        game_id: usize,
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
        team_id: Option<TeamId>,
        view: GameView,
    },
    SubmitClueResponse {
        view: GameView,
    },
    SubmitGuessResponse {
        outcome: GuessOutcome,
        view: GameView,
    },
    SkipTurnResponse {
        view: GameView,
    },
    GetGameViewResponse {
        view: GameView,
    },
    GameViewPush {
        view: GameView,
    },
    ErrorResponse {
        text: String,
    },
}
