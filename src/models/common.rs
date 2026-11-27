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

impl TeamColor {
    pub const ALL: [Self; 4] = [Self::Blue, Self::Red, Self::Green, Self::Yellow];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Team {
    pub id: TeamId,
    pub color: TeamColor,
    pub score: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TeamCreationError {
    InvalidTeamCount(usize),
    TeamLimitReached,
}

impl std::fmt::Display for TeamCreationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTeamCount(count) => {
                write!(f, "team count must be between 2 and 4, got {count}")
            }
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
    expect(dead_code, reason = "team access is used by the lobby setup")
)]
impl GameState {
    pub const MIN_TEAMS: usize = 2;
    pub const MAX_TEAMS: usize = TeamColor::ALL.len();

    pub fn with_team_count(team_count: usize) -> Result<Self, TeamCreationError> {
        if !(Self::MIN_TEAMS..=Self::MAX_TEAMS).contains(&team_count) {
            return Err(TeamCreationError::InvalidTeamCount(team_count));
        }

        let mut state = Self::default();
        for _ in 0..team_count {
            let team_id = state.add_team()?;
            state.turn_order.push(team_id);
        }

        Ok(state)
    }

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
