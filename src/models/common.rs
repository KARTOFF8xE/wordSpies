use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Participant {
    Player,
    GameMaster,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TeamId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ParticipantId(pub usize);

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
pub enum GameSetupError {
    InvalidTeamCount(usize),
    InvalidBoardDimensions { width: usize, height: usize },
    TooFewCardsPerTeam(usize),
    BoardTooSmall { required: usize, available: usize },
    TeamLimitReached,
    WrongWordCount { expected: usize, actual: usize },
}

impl std::fmt::Display for GameSetupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTeamCount(count) => {
                write!(f, "team count must be between 2 and 4, got {count}")
            }
            Self::InvalidBoardDimensions { width, height } => {
                write!(
                    f,
                    "board dimensions must both be between 5 and 7, got {width}x{height}"
                )
            }
            Self::TooFewCardsPerTeam(count) => {
                write!(f, "each team must have at least 6 cards, got {count}")
            }
            Self::BoardTooSmall {
                required,
                available,
            } => write!(
                f,
                "board needs at least {required} cells for team cards and one assassin, but has {available}"
            ),
            Self::TeamLimitReached => write!(f, "a game can have at most four teams"),
            Self::WrongWordCount { expected, actual } => {
                write!(f, "expected {expected} words for the board, got {actual}")
            }
        }
    }
}

impl std::error::Error for GameSetupError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameJoinError {
    UnknownTeam(TeamId),
}

impl std::fmt::Display for GameJoinError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownTeam(team_id) => write!(f, "team {} does not exist", team_id.0),
        }
    }
}

impl std::error::Error for GameJoinError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardConfig {
    pub width: usize,
    pub height: usize,
    pub cards_per_team: usize,
    pub hardcore: bool,
}

impl BoardConfig {
    pub fn total_cards(&self) -> usize {
        self.width * self.height
    }
}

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
    pub board: BoardConfig,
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
    pub const MIN_BOARD_DIMENSION: usize = 5;
    pub const MAX_BOARD_DIMENSION: usize = 7;
    pub const MIN_CARDS_PER_TEAM: usize = 6;

    pub fn with_setup(
        team_count: usize,
        width: usize,
        height: usize,
        cards_per_team: usize,
        hardcore: bool,
    ) -> Result<Self, GameSetupError> {
        if !(Self::MIN_TEAMS..=Self::MAX_TEAMS).contains(&team_count) {
            return Err(GameSetupError::InvalidTeamCount(team_count));
        }

        if !(Self::MIN_BOARD_DIMENSION..=Self::MAX_BOARD_DIMENSION).contains(&width)
            || !(Self::MIN_BOARD_DIMENSION..=Self::MAX_BOARD_DIMENSION).contains(&height)
        {
            return Err(GameSetupError::InvalidBoardDimensions { width, height });
        }

        if cards_per_team < Self::MIN_CARDS_PER_TEAM {
            return Err(GameSetupError::TooFewCardsPerTeam(cards_per_team));
        }

        let bonus_team_count = team_count / 2;
        let team_card_count = team_count * cards_per_team + bonus_team_count;
        let required_cells = team_card_count + 1;
        let available_cells = width * height;
        if required_cells > available_cells {
            return Err(GameSetupError::BoardTooSmall {
                required: required_cells,
                available: available_cells,
            });
        }

        let mut state = Self {
            teams: Vec::new(),
            board: BoardConfig {
                width,
                height,
                cards_per_team,
                hardcore,
            },
            turn_order: Vec::new(),
            fields: Vec::new(),
            phase: GamePhase::Lobby,
        };
        for _ in 0..team_count {
            let team_id = state.add_team()?;
            state.turn_order.push(team_id);
        }

        Ok(state)
    }

    pub fn team_card_counts(&self) -> Vec<usize> {
        (0..self.teams.len())
            .map(|index| self.board.cards_per_team + usize::from(index < self.teams.len() / 2))
            .collect()
    }

    pub fn neutral_card_count(&self) -> usize {
        if self.board.hardcore {
            0
        } else {
            self.remaining_unassigned_cards()
        }
    }

    pub fn black_card_count(&self) -> usize {
        1 + if self.board.hardcore {
            self.remaining_unassigned_cards()
        } else {
            0
        }
    }

    fn remaining_unassigned_cards(&self) -> usize {
        self.board.total_cards() - self.team_card_counts().iter().sum::<usize>() - 1
    }

    pub fn deal_words(&mut self, words: Vec<String>) -> Result<(), GameSetupError> {
        let expected = self.board.total_cards();
        if words.len() != expected {
            return Err(GameSetupError::WrongWordCount {
                expected,
                actual: words.len(),
            });
        }

        let mut assignments = Vec::with_capacity(expected);
        for (team, card_count) in self.teams.iter().zip(self.team_card_counts()) {
            assignments.extend(std::iter::repeat_n(
                FieldAssignment::Team(team.id),
                card_count,
            ));
        }
        assignments.extend(std::iter::repeat_n(
            FieldAssignment::Neutral,
            self.neutral_card_count(),
        ));
        assignments.extend(std::iter::repeat_n(
            FieldAssignment::Assassin,
            self.black_card_count(),
        ));
        assignments.shuffle(&mut rand::rng());

        self.fields = words
            .into_iter()
            .zip(assignments)
            .enumerate()
            .map(|(index, (word, assignment))| Field {
                index: index as u32,
                word,
                assignment,
                revealed: false,
            })
            .collect();

        Ok(())
    }

    pub fn teams(&self) -> &[Team] {
        &self.teams
    }

    pub fn add_team(&mut self) -> Result<TeamId, GameSetupError> {
        if self.teams.len() >= Self::MAX_TEAMS {
            return Err(GameSetupError::TeamLimitReached);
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    pub id: usize,
    pub participants: Vec<GameParticipant>,
    pub state: GameState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameParticipant {
    pub id: ParticipantId,
    pub role: Participant,
    pub team_id: TeamId,
    pub online: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameView {
    pub game_id: usize,
    pub board: BoardConfig,
    pub teams: Vec<Team>,
    pub turn_order: Vec<TeamId>,
    pub fields: Vec<FieldView>,
    pub phase: GamePhase,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldView {
    pub index: u32,
    pub word: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignment: Option<FieldAssignment>,
    pub revealed: bool,
}

impl Game {
    pub fn add_participant(
        &mut self,
        role: Participant,
        team_id: TeamId,
    ) -> Result<ParticipantId, GameJoinError> {
        if !self.state.teams.iter().any(|team| team.id == team_id) {
            return Err(GameJoinError::UnknownTeam(team_id));
        }

        let id = ParticipantId(self.participants.len());
        self.participants.push(GameParticipant {
            id,
            role,
            team_id,
            online: true,
        });
        Ok(id)
    }

    pub fn mark_participant_offline(&mut self, participant_id: ParticipantId) -> bool {
        let Some(participant) = self
            .participants
            .iter_mut()
            .find(|participant| participant.id == participant_id)
        else {
            return false;
        };

        participant.online = false;
        true
    }

    pub fn online_participant_count(&self, team_id: TeamId, role: &Participant) -> usize {
        self.participants
            .iter()
            .filter(|participant| {
                participant.online && participant.team_id == team_id && &participant.role == role
            })
            .count()
    }

    pub fn view_for(&self, participant: &Participant) -> GameView {
        let is_game_master = matches!(participant, Participant::GameMaster);

        GameView {
            game_id: self.id,
            board: self.state.board.clone(),
            teams: self.state.teams.clone(),
            turn_order: self.state.turn_order.clone(),
            fields: self
                .state
                .fields
                .iter()
                .map(|field| FieldView {
                    index: field.index,
                    word: field.word.clone(),
                    assignment: (is_game_master || field.revealed)
                        .then(|| field.assignment.clone()),
                    revealed: field.revealed,
                })
                .collect(),
            phase: self.state.phase.clone(),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/game_state.rs"]
mod tests;
