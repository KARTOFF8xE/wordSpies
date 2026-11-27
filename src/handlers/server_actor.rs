use actix::Actor;
use actix::prelude::*;
use std::io::{Error as IoError, ErrorKind};

use crate::messages::internal::{
    InitGameRequestInternal, InitGameResponseInternal, InitParticipantRequestInternal,
    InitParticipantResponseInternal,
};
use crate::models::common::Participant;
use crate::models::common::{Game, GameState};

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

        let mut game_exists = false;
        for game in &mut self.games {
            if game.id == msg.game_id {
                game_exists = true;
                log::info!("found game with id {}. adding {:?}", msg.game_id, msg.part);
                game.participants.push(match msg.part {
                    Participant::GameMaster => Participant::GameMaster,
                    Participant::Player => Participant::Player,
                });
            }
        }

        if !game_exists {
            let err_msg: String =
                format!("the requested game with id {} does not exist", msg.game_id);
            log::error!("{}", err_msg);
            msg.address.do_send(InitParticipantResponseInternal {
                game_id: Err(IoError::new(ErrorKind::NotFound, err_msg.clone())),
                part: msg.part,
            });
            return Err(IoError::new(ErrorKind::NotFound, err_msg.as_str()));
        }

        msg.address.do_send(InitParticipantResponseInternal {
            game_id: Ok(msg.game_id),
            part: msg.part,
        });

        Ok(true)
    }
}
