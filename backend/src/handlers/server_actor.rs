use actix::Actor;
use actix::prelude::*;
use rand::Rng;
use std::io::{Error as IoError, ErrorKind};

use crate::handlers::websocket::MyWs;
use crate::messages::internal::{
    GameViewPushInternal, GetGameViewInternal, GetGameViewResponseInternal,
    InitGameRequestInternal, InitGameResponseInternal, InitParticipantRequestInternal,
    InitParticipantResponseInternal, LeaveParticipantInternal, ParticipantJoinView,
    SkipTurnInternal, SkipTurnResponseInternal, SubmitClueInternal, SubmitClueResponseInternal,
    SubmitGuessInternal, SubmitGuessResponseInternal,
};
use crate::models::common::{Game, GameState, Participant, ParticipantId};

const MIN_GAME_ID: usize = 100_000_000;
const MAX_GAME_ID_EXCLUSIVE: usize = 1_000_000_000;
const GAME_ID_SPACE: usize = MAX_GAME_ID_EXCLUSIVE - MIN_GAME_ID;

fn generate_game_id(games: &[Game]) -> std::io::Result<usize> {
    if games.len() >= GAME_ID_SPACE {
        return Err(IoError::new(
            ErrorKind::OutOfMemory,
            "all nine-digit game IDs are taken",
        ));
    }

    let mut rng = rand::rng();
    loop {
        let game_id = rng.random_range(MIN_GAME_ID..MAX_GAME_ID_EXCLUSIVE);
        if games.iter().all(|game| game.id != game_id) {
            return Ok(game_id);
        }
    }
}

type ClientConnection = (usize, ParticipantId, Addr<MyWs>);

#[derive(Debug)]
pub struct ServerActor {
    pub games: Vec<Game>,
    pub connections: Vec<ClientConnection>,
}

fn broadcast_game_view(
    connections: &[ClientConnection],
    game: &Game,
    exclude: Option<ParticipantId>,
) {
    for (game_id, participant_id, address) in connections {
        if *game_id != game.id || Some(*participant_id) == exclude {
            continue;
        }
        if let Ok(view) = game.view_for_participant(*participant_id) {
            address.do_send(GameViewPushInternal { view });
        }
    }
}

impl Actor for ServerActor {
    type Context = Context<Self>;

    fn started(&mut self, _: &mut Self::Context) {
        log::info!("Started Actor");
    }

    fn stopped(&mut self, _: &mut Self::Context) {
        log::info!("Stopped Actor");
    }
}

impl Handler<InitGameRequestInternal> for ServerActor {
    type Result = Result<bool, std::io::Error>;

    fn handle(&mut self, msg: InitGameRequestInternal, _: &mut Self::Context) -> Self::Result {
        let mut state = match GameState::with_setup(
            msg.team_count,
            msg.width,
            msg.height,
            msg.cards_per_team,
            msg.hardcore,
        ) {
            Ok(state) => state,
            Err(err) => {
                msg.requesting_actor_address
                    .do_send(InitGameResponseInternal {
                        game_id: Err(IoError::new(ErrorKind::InvalidInput, err.to_string())),
                    });
                return Ok(true);
            }
        };

        let words = match crate::wordlist::load_random_words(state.board.total_cards()) {
            Ok(words) => words,
            Err(err) => {
                msg.requesting_actor_address
                    .do_send(InitGameResponseInternal {
                        game_id: Err(IoError::new(ErrorKind::InvalidData, err.to_string())),
                    });
                return Ok(true);
            }
        };
        if let Err(err) = state.deal_words(words) {
            msg.requesting_actor_address
                .do_send(InitGameResponseInternal {
                    game_id: Err(IoError::new(ErrorKind::InvalidData, err.to_string())),
                });
            return Ok(true);
        }

        let game_id = generate_game_id(&self.games)?;
        log::info!("creating new game with id: {game_id}");
        self.games.push(Game {
            id: game_id,
            participants: Vec::new(),
            state,
        });

        msg.requesting_actor_address
            .do_send(InitGameResponseInternal {
                game_id: Ok(game_id),
            });
        Ok(true)
    }
}

impl Handler<InitParticipantRequestInternal> for ServerActor {
    type Result = Result<bool, std::io::Error>;

    fn handle(
        &mut self,
        msg: InitParticipantRequestInternal,
        _: &mut Self::Context,
    ) -> Self::Result {
        log::info!("ServerActor received RegisterParticipantMessage");

        let Some(game) = self.games.iter_mut().find(|game| game.id == msg.game_id) else {
            let err_msg: String =
                format!("the requested game with id {} does not exist", msg.game_id);
            log::error!("{err_msg}");
            msg.address.do_send(InitParticipantResponseInternal {
                join: Err(IoError::new(ErrorKind::NotFound, err_msg.clone())),
                part: msg.part,
                team_id: msg.team_id,
            });
            return Err(IoError::new(ErrorKind::NotFound, err_msg.as_str()));
        };

        log::info!("found game with id {}. adding {:?}", msg.game_id, msg.part);
        let participant_id = match game.add_participant(msg.part.clone(), msg.team_id) {
            Ok(participant_id) => participant_id,
            Err(err) => {
                msg.address.do_send(InitParticipantResponseInternal {
                    join: Err(IoError::new(ErrorKind::InvalidInput, err.to_string())),
                    part: msg.part,
                    team_id: msg.team_id,
                });
                return Ok(true);
            }
        };
        let online_count = match msg.team_id {
            Some(team_id) => game.online_participant_count(team_id, &msg.part),
            None => game.shared_online_participant_count(&msg.part),
        };
        let team_label = msg
            .team_id
            .map(|team_id| format!("team {}", team_id.0))
            .unwrap_or_else(|| "shared".into());
        log::info!(
            "{team_label} now has {online_count} online {:?} participant(s)",
            msg.part
        );
        self.connections
            .push((msg.game_id, participant_id, msg.address.clone()));
        msg.address.do_send(InitParticipantResponseInternal {
            join: Ok(ParticipantJoinView {
                view: game.view_for(&msg.part),
                participant_id,
            }),
            part: msg.part,
            team_id: msg.team_id,
        });
        broadcast_game_view(&self.connections, game, Some(participant_id));

        Ok(true)
    }
}

impl Handler<LeaveParticipantInternal> for ServerActor {
    type Result = ();

    fn handle(&mut self, msg: LeaveParticipantInternal, _: &mut Self::Context) {
        self.connections.retain(|(game_id, participant_id, _)| {
            *game_id != msg.game_id || *participant_id != msg.participant_id
        });
        if let Some(game) = self.games.iter_mut().find(|game| game.id == msg.game_id)
            && game.mark_participant_offline(msg.participant_id)
        {
            log::info!(
                "participant {} left game {}",
                msg.participant_id.0,
                msg.game_id
            );
            broadcast_game_view(&self.connections, game, None);
        }
    }
}

impl Handler<SubmitClueInternal> for ServerActor {
    type Result = Result<bool, std::io::Error>;

    fn handle(&mut self, msg: SubmitClueInternal, _: &mut Self::Context) -> Self::Result {
        let Some(game) = self.games.iter_mut().find(|game| game.id == msg.game_id) else {
            msg.address.do_send(SubmitClueResponseInternal {
                result: Err(IoError::new(
                    ErrorKind::NotFound,
                    format!("the requested game with id {} does not exist", msg.game_id),
                )),
            });
            return Ok(true);
        };

        if let Err(err) = game.submit_clue(msg.participant_id, msg.clue, msg.word_count) {
            msg.address.do_send(SubmitClueResponseInternal {
                result: Err(IoError::new(ErrorKind::InvalidInput, err.to_string())),
            });
            return Ok(true);
        }

        msg.address.do_send(SubmitClueResponseInternal {
            result: Ok(game.view_for(&Participant::GameMaster)),
        });
        broadcast_game_view(&self.connections, game, Some(msg.participant_id));
        Ok(true)
    }
}

impl Handler<SubmitGuessInternal> for ServerActor {
    type Result = Result<bool, std::io::Error>;

    fn handle(&mut self, msg: SubmitGuessInternal, _: &mut Self::Context) -> Self::Result {
        let Some(game) = self.games.iter_mut().find(|game| game.id == msg.game_id) else {
            msg.address.do_send(SubmitGuessResponseInternal {
                result: Err(IoError::new(
                    ErrorKind::NotFound,
                    format!("the requested game with id {} does not exist", msg.game_id),
                )),
            });
            return Ok(true);
        };

        let result = game
            .submit_guess(msg.participant_id, msg.field_index)
            .map_err(|err| IoError::new(ErrorKind::InvalidInput, err.to_string()))
            .and_then(|outcome| {
                game.view_for_participant(msg.participant_id)
                    .map(|view| (outcome, view))
                    .map_err(|err| IoError::new(ErrorKind::PermissionDenied, err.to_string()))
            });
        let changed = result.is_ok();
        msg.address.do_send(SubmitGuessResponseInternal { result });
        if changed {
            broadcast_game_view(&self.connections, game, Some(msg.participant_id));
        }
        Ok(true)
    }
}

impl Handler<SkipTurnInternal> for ServerActor {
    type Result = Result<bool, std::io::Error>;

    fn handle(&mut self, msg: SkipTurnInternal, _: &mut Self::Context) -> Self::Result {
        let Some(game) = self.games.iter_mut().find(|game| game.id == msg.game_id) else {
            msg.address.do_send(SkipTurnResponseInternal {
                result: Err(IoError::new(
                    ErrorKind::NotFound,
                    format!("the requested game with id {} does not exist", msg.game_id),
                )),
            });
            return Ok(true);
        };

        let result = game
            .skip_turn(msg.participant_id)
            .map_err(|err| IoError::new(ErrorKind::InvalidInput, err.to_string()))
            .and_then(|()| {
                game.view_for_participant(msg.participant_id)
                    .map_err(|err| IoError::new(ErrorKind::PermissionDenied, err.to_string()))
            });
        let changed = result.is_ok();
        msg.address.do_send(SkipTurnResponseInternal { result });
        if changed {
            broadcast_game_view(&self.connections, game, Some(msg.participant_id));
        }
        Ok(true)
    }
}

impl Handler<GetGameViewInternal> for ServerActor {
    type Result = Result<bool, std::io::Error>;

    fn handle(&mut self, msg: GetGameViewInternal, _: &mut Self::Context) -> Self::Result {
        let Some(game) = self.games.iter().find(|game| game.id == msg.game_id) else {
            msg.address.do_send(GetGameViewResponseInternal {
                result: Err(IoError::new(
                    ErrorKind::NotFound,
                    format!("the requested game with id {} does not exist", msg.game_id),
                )),
            });
            return Ok(true);
        };

        let result = game
            .view_for_participant(msg.participant_id)
            .map_err(|err| IoError::new(ErrorKind::PermissionDenied, err.to_string()));
        msg.address.do_send(GetGameViewResponseInternal { result });
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_game_ids_are_nine_digits_and_unique() {
        let state = GameState::with_setup(2, 5, 5, 8, false).unwrap();
        let mut games = Vec::new();

        for _ in 0..100 {
            let game_id = generate_game_id(&games).unwrap();
            assert!((MIN_GAME_ID..MAX_GAME_ID_EXCLUSIVE).contains(&game_id));
            assert!(games.iter().all(|game: &Game| game.id != game_id));
            games.push(Game {
                id: game_id,
                participants: Vec::new(),
                state: state.clone(),
            });
        }
    }
}
