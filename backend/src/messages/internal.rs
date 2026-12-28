use crate::handlers::websocket::MyWs;
use crate::models::common::{GameView, GuessOutcome, Participant, ParticipantId, TeamId};
use actix::prelude::*;

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct InitGameRequestInternal {
    pub requesting_actor_address: Addr<MyWs>,
    pub team_count: usize,
    pub width: usize,
    pub height: usize,
    pub cards_per_team: usize,
    pub hardcore: bool,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct InitGameResponseInternal {
    pub game_id: Result<usize, std::io::Error>,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct InitParticipantRequestInternal {
    pub address: Addr<MyWs>,
    pub game_id: usize,
    pub part: Participant,
    pub team_id: Option<TeamId>,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct InitParticipantResponseInternal {
    pub join: Result<ParticipantJoinView, std::io::Error>,
    pub part: Participant,
    pub team_id: Option<TeamId>,
}

#[derive(Debug)]
pub struct ParticipantJoinView {
    pub view: GameView,
    pub participant_id: ParticipantId,
}

#[derive(Message, Debug)]
#[rtype(result = "()")]
pub struct LeaveParticipantInternal {
    pub game_id: usize,
    pub participant_id: ParticipantId,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct SubmitClueInternal {
    pub address: Addr<MyWs>,
    pub game_id: usize,
    pub participant_id: ParticipantId,
    pub clue: String,
    pub word_count: u32,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct SubmitClueResponseInternal {
    pub result: Result<GameView, std::io::Error>,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct SubmitGuessInternal {
    pub address: Addr<MyWs>,
    pub game_id: usize,
    pub participant_id: ParticipantId,
    pub field_index: u32,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct SubmitGuessResponseInternal {
    pub result: Result<(GuessOutcome, GameView), std::io::Error>,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct SkipTurnInternal {
    pub address: Addr<MyWs>,
    pub game_id: usize,
    pub participant_id: ParticipantId,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct SkipTurnResponseInternal {
    pub result: Result<GameView, std::io::Error>,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct GetGameViewInternal {
    pub address: Addr<MyWs>,
    pub game_id: usize,
    pub participant_id: ParticipantId,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct GetGameViewResponseInternal {
    pub result: Result<GameView, std::io::Error>,
}

#[derive(Message, Debug)]
#[rtype(result = "Result<bool, std::io::Error>")]
pub struct GameViewPushInternal {
    pub view: GameView,
}
