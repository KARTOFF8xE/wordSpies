use actix::prelude::*;
use actix::{Actor, StreamHandler};
use actix_web_actors::ws;

use crate::handlers::server_actor::ServerActor;
use crate::messages::external::{Requests, Responses};
use crate::messages::internal::{
    GameViewPushInternal, GetGameViewInternal, GetGameViewResponseInternal,
    InitGameRequestInternal, InitGameResponseInternal, InitParticipantRequestInternal,
    InitParticipantResponseInternal, LeaveParticipantInternal, SkipTurnInternal,
    SkipTurnResponseInternal, SubmitClueInternal, SubmitClueResponseInternal, SubmitGuessInternal,
    SubmitGuessResponseInternal,
};
use crate::models::common::ParticipantId;
pub struct MyWs {
    pub server_address: Addr<ServerActor>,
    pub participant_session: Option<(usize, ParticipantId)>,
    pub participant_join_pending: bool,
}

impl Actor for MyWs {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, _: &mut Self::Context) {
        log::info!("Registering new Actor at ServerActor",);
    }

    fn stopped(&mut self, _: &mut Self::Context) {
        if let Some((game_id, participant_id)) = self.participant_session {
            self.server_address.do_send(LeaveParticipantInternal {
                game_id,
                participant_id,
            });
        }
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for MyWs {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Text(text)) => {
                let Ok(message) = serde_json::from_str::<Requests>(&text) else {
                    return;
                };
                log::debug!("ws received {message:?}");

                match message {
                    Requests::Ping => {
                        ctx.text(
                            serde_json::to_string(&Responses::ServerNotice {
                                text: "Pong".into(),
                            })
                            .unwrap(),
                        );
                    }
                    Requests::Hello { name } => {
                        let greet: String = "Hello ".to_string() + &name;
                        ctx.text(
                            serde_json::to_string(&Responses::ServerNotice { text: greet })
                                .unwrap(),
                        );
                    }
                    Requests::InitGameRequest {
                        team_count,
                        width,
                        height,
                        cards_per_team,
                        hardcore,
                    } => {
                        log::info!(
                            "requesting a new game with {team_count} teams on a {width}x{height} board"
                        );
                        self.server_address.do_send(InitGameRequestInternal {
                            requesting_actor_address: ctx.address(),
                            team_count,
                            width,
                            height,
                            cards_per_team,
                            hardcore,
                        });
                    }
                    Requests::InitParticipantRequest {
                        part,
                        game_id,
                        team_id,
                    } => {
                        if self.participant_join_pending || self.participant_session.is_some() {
                            ctx.text(
                                serde_json::to_string(&Responses::ErrorResponse {
                                    text: "this WebSocket has already joined a game".into(),
                                })
                                .unwrap(),
                            );
                            return;
                        }
                        let team_label = team_id
                            .map(|team_id| team_id.0.to_string())
                            .unwrap_or_else(|| "shared".into());
                        log::info!(
                            "new {:?} from team {} requests participation in game with id {}",
                            part,
                            team_label,
                            game_id
                        );
                        self.participant_join_pending = true;
                        self.server_address.do_send(InitParticipantRequestInternal {
                            address: ctx.address(),
                            game_id,
                            part,
                            team_id,
                        });
                    }
                    Requests::SubmitClueRequest {
                        game_id,
                        clue,
                        word_count,
                    } => {
                        let Some((joined_game_id, participant_id)) = self.participant_session
                        else {
                            ctx.text(
                                serde_json::to_string(&Responses::ErrorResponse {
                                    text: "join a game before submitting a clue".into(),
                                })
                                .unwrap(),
                            );
                            return;
                        };
                        if joined_game_id != game_id {
                            ctx.text(
                                serde_json::to_string(&Responses::ErrorResponse {
                                    text: "this WebSocket has joined a different game".into(),
                                })
                                .unwrap(),
                            );
                            return;
                        }

                        self.server_address.do_send(SubmitClueInternal {
                            address: ctx.address(),
                            game_id,
                            participant_id,
                            clue,
                            word_count,
                        });
                    }
                    Requests::SubmitGuessRequest {
                        game_id,
                        field_index,
                    } => {
                        let Some((joined_game_id, participant_id)) = self.participant_session
                        else {
                            ctx.text(
                                serde_json::to_string(&Responses::ErrorResponse {
                                    text: "join a game before submitting a guess".into(),
                                })
                                .unwrap(),
                            );
                            return;
                        };
                        if joined_game_id != game_id {
                            ctx.text(
                                serde_json::to_string(&Responses::ErrorResponse {
                                    text: "this WebSocket has joined a different game".into(),
                                })
                                .unwrap(),
                            );
                            return;
                        }

                        self.server_address.do_send(SubmitGuessInternal {
                            address: ctx.address(),
                            game_id,
                            participant_id,
                            field_index,
                        });
                    }
                    Requests::SkipTurnRequest { game_id } => {
                        let Some((joined_game_id, participant_id)) = self.participant_session
                        else {
                            ctx.text(
                                serde_json::to_string(&Responses::ErrorResponse {
                                    text: "join a game before skipping the turn".into(),
                                })
                                .unwrap(),
                            );
                            return;
                        };
                        if joined_game_id != game_id {
                            ctx.text(
                                serde_json::to_string(&Responses::ErrorResponse {
                                    text: "this WebSocket has joined a different game".into(),
                                })
                                .unwrap(),
                            );
                            return;
                        }

                        self.server_address.do_send(SkipTurnInternal {
                            address: ctx.address(),
                            game_id,
                            participant_id,
                        });
                    }
                    Requests::GetGameViewRequest { game_id } => {
                        let Some((joined_game_id, participant_id)) = self.participant_session
                        else {
                            ctx.text(
                                serde_json::to_string(&Responses::ErrorResponse {
                                    text: "join a game before requesting its view".into(),
                                })
                                .unwrap(),
                            );
                            return;
                        };
                        if joined_game_id != game_id {
                            ctx.text(
                                serde_json::to_string(&Responses::ErrorResponse {
                                    text: "this WebSocket has joined a different game".into(),
                                })
                                .unwrap(),
                            );
                            return;
                        }

                        self.server_address.do_send(GetGameViewInternal {
                            address: ctx.address(),
                            game_id,
                            participant_id,
                        });
                    }
                }
            }
            Ok(ws::Message::Ping(bytes)) => ctx.pong(&bytes),
            Ok(ws::Message::Close(reason)) => {
                ctx.close(reason);
                ctx.stop();
            }
            _ => {}
        }
    }
}

impl Handler<InitGameResponseInternal> for MyWs {
    type Result = Result<bool, std::io::Error>;

    fn handle(&mut self, msg: InitGameResponseInternal, ctx: &mut Self::Context) -> Self::Result {
        match msg.game_id {
            Err(err) => {
                ctx.text(
                    serde_json::to_string(&Responses::ErrorResponse {
                        text: err.to_string(),
                    })
                    .unwrap(),
                );
            }
            Ok(game_id) => {
                ctx.text(serde_json::to_string(&Responses::InitGameResponse { game_id }).unwrap());
            }
        };

        Ok(true)
    }
}

impl Handler<InitParticipantResponseInternal> for MyWs {
    type Result = Result<bool, std::io::Error>;

    fn handle(
        &mut self,
        msg: InitParticipantResponseInternal,
        ctx: &mut Self::Context,
    ) -> Self::Result {
        match msg.join {
            Err(err) => {
                self.participant_join_pending = false;
                ctx.text(
                    serde_json::to_string(&Responses::ErrorResponse {
                        text: err.to_string(),
                    })
                    .unwrap(),
                );
            }
            Ok(join) => {
                self.participant_join_pending = false;
                self.participant_session = Some((join.view.game_id, join.participant_id));
                ctx.text(
                    serde_json::to_string(&Responses::InitParticipantResponse {
                        game_id: join.view.game_id,
                        part: msg.part,
                        team_id: msg.team_id,
                        view: join.view,
                    })
                    .unwrap(),
                );
            }
        }

        Ok(true)
    }
}

impl Handler<SubmitClueResponseInternal> for MyWs {
    type Result = Result<bool, std::io::Error>;

    fn handle(&mut self, msg: SubmitClueResponseInternal, ctx: &mut Self::Context) -> Self::Result {
        match msg.result {
            Err(err) => {
                ctx.text(
                    serde_json::to_string(&Responses::ErrorResponse {
                        text: err.to_string(),
                    })
                    .unwrap(),
                );
            }
            Ok(view) => {
                ctx.text(serde_json::to_string(&Responses::SubmitClueResponse { view }).unwrap());
            }
        }

        Ok(true)
    }
}

impl Handler<SubmitGuessResponseInternal> for MyWs {
    type Result = Result<bool, std::io::Error>;

    fn handle(
        &mut self,
        msg: SubmitGuessResponseInternal,
        ctx: &mut Self::Context,
    ) -> Self::Result {
        match msg.result {
            Err(err) => {
                ctx.text(
                    serde_json::to_string(&Responses::ErrorResponse {
                        text: err.to_string(),
                    })
                    .unwrap(),
                );
            }
            Ok((outcome, view)) => {
                ctx.text(
                    serde_json::to_string(&Responses::SubmitGuessResponse { outcome, view })
                        .unwrap(),
                );
            }
        }

        Ok(true)
    }
}

impl Handler<SkipTurnResponseInternal> for MyWs {
    type Result = Result<bool, std::io::Error>;

    fn handle(&mut self, msg: SkipTurnResponseInternal, ctx: &mut Self::Context) -> Self::Result {
        match msg.result {
            Err(err) => {
                ctx.text(
                    serde_json::to_string(&Responses::ErrorResponse {
                        text: err.to_string(),
                    })
                    .unwrap(),
                );
            }
            Ok(view) => {
                ctx.text(serde_json::to_string(&Responses::SkipTurnResponse { view }).unwrap());
            }
        }

        Ok(true)
    }
}

impl Handler<GetGameViewResponseInternal> for MyWs {
    type Result = Result<bool, std::io::Error>;

    fn handle(
        &mut self,
        msg: GetGameViewResponseInternal,
        ctx: &mut Self::Context,
    ) -> Self::Result {
        match msg.result {
            Err(err) => {
                ctx.text(
                    serde_json::to_string(&Responses::ErrorResponse {
                        text: err.to_string(),
                    })
                    .unwrap(),
                );
            }
            Ok(view) => {
                ctx.text(serde_json::to_string(&Responses::GetGameViewResponse { view }).unwrap());
            }
        }

        Ok(true)
    }
}

impl Handler<GameViewPushInternal> for MyWs {
    type Result = Result<bool, std::io::Error>;

    fn handle(&mut self, msg: GameViewPushInternal, ctx: &mut Self::Context) -> Self::Result {
        ctx.text(serde_json::to_string(&Responses::GameViewPush { view: msg.view }).unwrap());
        Ok(true)
    }
}
