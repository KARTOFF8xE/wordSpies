use actix::Actor;
use actix::prelude::*;
use std::io::{Error as IoError, ErrorKind};

use crate::messages::internal::{
    GetGameViewInternal, GetGameViewResponseInternal, InitGameRequestInternal,
    InitGameResponseInternal, InitParticipantRequestInternal, InitParticipantResponseInternal,
    LeaveParticipantInternal, ParticipantJoinView, SkipTurnInternal, SkipTurnResponseInternal,
    SubmitClueInternal, SubmitClueResponseInternal, SubmitGuessInternal,
    SubmitGuessResponseInternal,
};
use crate::models::common::{Game, GameState, Participant};

#[derive(Debug)]
pub struct ServerActor {
    pub games: Vec<Game>,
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

        let mut counter: usize = 0;
        let mut id_already_exists: bool;

        loop {
            id_already_exists = false;
            for game in self.games.iter() {
                if counter == game.id {
                    counter += 1;
                    id_already_exists = true;
                    break;
                }
            }

            if !id_already_exists {
                break;
            }

            if counter == size_of::<usize>() {
                return Err(IoError::new(
                    ErrorKind::OutOfMemory,
                    "all valid game_ids are taken",
                ));
            }
        }
        log::info!("creating new game with id: {}", counter);
        self.games.push(Game {
            id: counter,
            participants: Vec::new(),
            state,
        });

        msg.requesting_actor_address
            .do_send(InitGameResponseInternal {
                game_id: Ok(counter),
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
            log::error!("{}", err_msg);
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
        let online_count = game.online_participant_count(msg.team_id, &msg.part);
        log::info!(
            "team {} now has {online_count} online {:?} participant(s)",
            msg.team_id.0,
            msg.part
        );
        msg.address.do_send(InitParticipantResponseInternal {
            join: Ok(ParticipantJoinView {
                view: game.view_for(&msg.part),
                participant_id,
            }),
            part: msg.part,
            team_id: msg.team_id,
        });

        Ok(true)
    }
}

impl Handler<LeaveParticipantInternal> for ServerActor {
    type Result = ();

    fn handle(&mut self, msg: LeaveParticipantInternal, _: &mut Self::Context) {
        if let Some(game) = self.games.iter_mut().find(|game| game.id == msg.game_id)
            && game.mark_participant_offline(msg.participant_id)
        {
            log::info!(
                "participant {} left game {}",
                msg.participant_id.0,
                msg.game_id
            );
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
        msg.address.do_send(SubmitGuessResponseInternal { result });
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
        msg.address.do_send(SkipTurnResponseInternal { result });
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
