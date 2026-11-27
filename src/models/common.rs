use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Participant {
    Player,
    GameMaster,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TeamId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TeamColor {
    Blue,
    Red,
    Green,
    Yellow,
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "team setup is not wired into the server yet")
)]
impl TeamColor {
    pub const ALL: [Self; 4] = [Self::Blue, Self::Red, Self::Green, Self::Yellow];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Team {
    pub id: TeamId,
    pub color: TeamColor,
    pub score: u16,
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "team setup is not wired into the server yet")
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamCreationError {
    TeamLimitReached,
}

impl std::fmt::Display for TeamCreationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TeamLimitReached => write!(f, "a game can have at most four teams"),
        }
    }
}

impl std::error::Error for TeamCreationError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FieldAssignment {
    Team(TeamId),
    Neutral,
    Assassin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    pub index: u32,
    pub word: String,
    pub assignment: FieldAssignment,
    pub revealed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GamePhase {
    Lobby,
    InProgress { active_team: TeamId },
    Finished { winner: Option<TeamId> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState {
    teams: Vec<Team>,
    pub turn_order: Vec<TeamId>,
    pub fields: Vec<Field>,
    pub phase: GamePhase,
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "team setup is not wired into the server yet")
)]
impl GameState {
    pub const MAX_TEAMS: usize = TeamColor::ALL.len();

    pub fn teams(&self) -> &[Team] {
        &self.teams
    }

    pub fn add_team(&mut self) -> Result<TeamId, TeamCreationError> {
        if self.teams.len() >= Self::MAX_TEAMS {
            return Err(TeamCreationError::TeamLimitReached);
        }

        let id = TeamId(self.teams.len() as u32);
        let color = TeamColor::ALL[self.teams.len()];
        self.teams.push(Team {
            id,
            color,
            score: 0,
        });

        Ok(id)
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            teams: Vec::new(),
            turn_order: Vec::new(),
            fields: Vec::new(),
            phase: GamePhase::Lobby,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub id: usize,
    pub participants: Vec<Participant>,
    pub state: GameState,
}

#[cfg(test)]
#[path = "../../tests/unit/game_state.rs"]
mod tests;
