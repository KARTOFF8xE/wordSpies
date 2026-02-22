use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub enum Participant {
    Player,
    GameMaster,
}

#[derive(Debug)]
pub struct Game {
    pub id: usize,
    pub participants: Vec<Participant>,
}
