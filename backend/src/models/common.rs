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

    pub const fn german_name(self) -> &'static str {
        match self {
            Self::Blue => "Blau",
            Self::Red => "Rot",
            Self::Green => "Grün",
            Self::Yellow => "Gelb",
        }
    }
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
    TeamLeaderAlreadyOnline(TeamId),
    SharedTeamLeaderAlreadyOnline,
}

impl std::fmt::Display for GameJoinError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownTeam(team_id) => write!(f, "{} existiert nicht", team_name(*team_id)),
            Self::TeamLeaderAlreadyOnline(team_id) => {
                write!(
                    f,
                    "Für {} ist bereits eine Spielleitung online",
                    team_name(*team_id)
                )
            }
            Self::SharedTeamLeaderAlreadyOnline => {
                write!(
                    f,
                    "Es ist bereits eine teamübergreifende Spielleitung online"
                )
            }
        }
    }
}

impl std::error::Error for GameJoinError {}

fn team_name(team_id: TeamId) -> String {
    usize::try_from(team_id.0)
        .ok()
        .and_then(|index| TeamColor::ALL.get(index))
        .map_or_else(
            || format!("Team {}", team_id.0),
            |color| format!("Team {}", color.german_name()),
        )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnError {
    ParticipantNotOnline,
    TeamLeaderRequired,
    PlayerRequired,
    GameFinished,
    WrongTeam { expected: TeamId, actual: TeamId },
    ClueAlreadySubmitted,
    EmptyClue,
    InvalidWordCount,
    NoActiveTurn,
    InvalidField(u32),
}

impl std::fmt::Display for TurnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ParticipantNotOnline => write!(f, "participant is not online in this game"),
            Self::TeamLeaderRequired => write!(f, "only a team leader can submit a clue"),
            Self::PlayerRequired => write!(f, "only a player can submit a guess"),
            Self::GameFinished => write!(f, "the game is already finished"),
            Self::WrongTeam { expected, actual } => write!(
                f,
                "{} ist nicht an der Reihe; erwartet wird {}",
                team_name(*actual),
                team_name(*expected)
            ),
            Self::ClueAlreadySubmitted => write!(f, "the active team already submitted a clue"),
            Self::EmptyClue => write!(f, "clue must not be empty"),
            Self::InvalidWordCount => write!(f, "clue word count must be a positive number"),
            Self::NoActiveTurn => write!(f, "there is no active turn to end"),
            Self::InvalidField(index) => write!(f, "field {index} does not exist"),
        }
    }
}

impl std::error::Error for TurnError {}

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
    pub guessed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GamePhase {
    Lobby,
    InProgress {
        active_team: TeamId,
    },
    Finished {
        winners: Vec<TeamId>,
        losing_team: Option<TeamId>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GuessOutcome {
    Correct,
    Incorrect,
    Assassin,
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameState {
    teams: Vec<Team>,
    pub board: BoardConfig,
    pub turn_order: Vec<TeamId>,
    turn_index: usize,
    pub current_turn: Option<TurnState>,
    pub fields: Vec<Field>,
    pub phase: GamePhase,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnState {
    pub team_id: TeamId,
    pub clue: String,
    pub word_count: u32,
    pub guesses_remaining: u32,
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
            turn_index: 0,
            current_turn: None,
            fields: Vec::new(),
            phase: GamePhase::Lobby,
        };
        for _ in 0..team_count {
            let team_id = state.add_team()?;
            state.turn_order.push(team_id);
        }

        Ok(state)
    }

    pub fn next_team(&self) -> Option<TeamId> {
        if matches!(self.phase, GamePhase::Finished { .. }) {
            return None;
        }

        self.turn_order.get(self.turn_index).copied()
    }

    pub fn submit_clue(
        &mut self,
        team_id: TeamId,
        clue: String,
        word_count: u32,
    ) -> Result<(), TurnError> {
        let clue = clue.trim();
        if clue.is_empty() {
            return Err(TurnError::EmptyClue);
        }
        let guesses_remaining = word_count
            .checked_add(1)
            .filter(|_| word_count > 0)
            .ok_or(TurnError::InvalidWordCount)?;

        let expected_team = self.next_team().ok_or(TurnError::GameFinished)?;
        if team_id != expected_team {
            return Err(TurnError::WrongTeam {
                expected: expected_team,
                actual: team_id,
            });
        }
        if self.current_turn.is_some() {
            return Err(TurnError::ClueAlreadySubmitted);
        }

        self.current_turn = Some(TurnState {
            team_id,
            clue: clue.to_owned(),
            word_count,
            guesses_remaining,
        });
        self.phase = GamePhase::InProgress {
            active_team: team_id,
        };
        Ok(())
    }

    pub fn advance_turn(&mut self) -> Result<TeamId, TurnError> {
        if self.current_turn.is_none() {
            return Err(TurnError::NoActiveTurn);
        }
        if matches!(self.phase, GamePhase::Finished { .. }) {
            return Err(TurnError::GameFinished);
        }

        self.current_turn = None;
        self.turn_index = (self.turn_index + 1) % self.turn_order.len();
        let next_team = self.turn_order[self.turn_index];
        self.phase = GamePhase::InProgress {
            active_team: next_team,
        };
        Ok(next_team)
    }

    pub fn skip_turn(&mut self, team_id: TeamId) -> Result<(), TurnError> {
        if matches!(self.phase, GamePhase::Finished { .. }) {
            return Err(TurnError::GameFinished);
        }

        let turn = self.current_turn.as_ref().ok_or(TurnError::NoActiveTurn)?;
        if turn.team_id != team_id {
            return Err(TurnError::WrongTeam {
                expected: turn.team_id,
                actual: team_id,
            });
        }

        self.advance_turn().map(|_| ())
    }

    pub fn guess(&mut self, team_id: TeamId, field_index: u32) -> Result<GuessOutcome, TurnError> {
        if matches!(self.phase, GamePhase::Finished { .. }) {
            return Err(TurnError::GameFinished);
        }

        let turn = self.current_turn.as_ref().ok_or(TurnError::NoActiveTurn)?;
        if turn.team_id != team_id {
            return Err(TurnError::WrongTeam {
                expected: turn.team_id,
                actual: team_id,
            });
        }

        let field = self
            .fields
            .iter_mut()
            .find(|field| field.index == field_index)
            .ok_or(TurnError::InvalidField(field_index))?;
        if field.revealed {
            return Ok(GuessOutcome::Ignored);
        }

        field.revealed = true;
        field.guessed = true;
        let assignment = field.assignment.clone();
        if let FieldAssignment::Team(assigned_team) = assignment {
            let team = self
                .teams
                .iter_mut()
                .find(|team| team.id == assigned_team)
                .expect("team assignments always reference an existing team");
            team.score += 1;

            if self.fields.iter().all(|field| {
                field.assignment != FieldAssignment::Team(assigned_team) || field.revealed
            }) {
                self.finish_with_winners(vec![assigned_team], None);
                return Ok(if assigned_team == team_id {
                    GuessOutcome::Correct
                } else {
                    GuessOutcome::Incorrect
                });
            }
        }
        match assignment {
            FieldAssignment::Team(assigned_team) if assigned_team == team_id => {
                let turn = self
                    .current_turn
                    .as_mut()
                    .expect("active turn was validated");
                turn.guesses_remaining -= 1;
                if turn.guesses_remaining == 0 {
                    self.advance_turn()?;
                }
                Ok(GuessOutcome::Correct)
            }
            FieldAssignment::Team(_) | FieldAssignment::Neutral => {
                self.advance_turn()?;
                Ok(GuessOutcome::Incorrect)
            }
            FieldAssignment::Assassin => {
                let winners = self
                    .teams
                    .iter()
                    .map(|team| team.id)
                    .filter(|&other_team| other_team != team_id)
                    .collect();
                self.finish_with_winners(winners, Some(team_id));
                Ok(GuessOutcome::Assassin)
            }
        }
    }

    fn finish_with_winners(&mut self, winners: Vec<TeamId>, losing_team: Option<TeamId>) {
        self.current_turn = None;
        for field in &mut self.fields {
            field.revealed = true;
        }
        self.phase = GamePhase::Finished {
            winners,
            losing_team,
        };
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
                guessed: false,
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
    pub team_id: Option<TeamId>,
    pub online: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameView {
    pub game_id: usize,
    pub board: BoardConfig,
    pub teams: Vec<Team>,
    pub online_counts: Vec<TeamOnlineCounts>,
    pub shared_online_counts: SharedOnlineCounts,
    pub turn_order: Vec<TeamId>,
    pub next_team: Option<TeamId>,
    pub current_turn: Option<TurnState>,
    pub fields: Vec<FieldView>,
    pub phase: GamePhase,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamOnlineCounts {
    pub team_id: TeamId,
    pub players: usize,
    pub game_masters: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SharedOnlineCounts {
    pub players: usize,
    pub game_masters: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldView {
    pub index: u32,
    pub word: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignment: Option<FieldAssignment>,
    pub revealed: bool,
    pub guessed: bool,
}

impl Game {
    pub fn add_participant(
        &mut self,
        role: Participant,
        team_id: Option<TeamId>,
    ) -> Result<ParticipantId, GameJoinError> {
        if let Some(team_id) = team_id {
            if !self.state.teams.iter().any(|team| team.id == team_id) {
                return Err(GameJoinError::UnknownTeam(team_id));
            }
            if role == Participant::GameMaster
                && self.participants.iter().any(|participant| {
                    participant.online
                        && participant.team_id == Some(team_id)
                        && participant.role == Participant::GameMaster
                })
            {
                return Err(GameJoinError::TeamLeaderAlreadyOnline(team_id));
            }
        } else if role == Participant::GameMaster
            && self.participants.iter().any(|participant| {
                participant.online
                    && participant.team_id.is_none()
                    && participant.role == Participant::GameMaster
            })
        {
            return Err(GameJoinError::SharedTeamLeaderAlreadyOnline);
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

    pub fn submit_clue(
        &mut self,
        participant_id: ParticipantId,
        clue: String,
        word_count: u32,
    ) -> Result<(), TurnError> {
        let participant = self
            .participants
            .iter()
            .find(|participant| participant.id == participant_id && participant.online)
            .ok_or(TurnError::ParticipantNotOnline)?;
        if participant.role != Participant::GameMaster {
            return Err(TurnError::TeamLeaderRequired);
        }
        let team_id = participant
            .team_id
            .or_else(|| self.state.next_team())
            .ok_or(TurnError::GameFinished)?;

        self.state.submit_clue(team_id, clue, word_count)
    }

    pub fn submit_guess(
        &mut self,
        participant_id: ParticipantId,
        field_index: u32,
    ) -> Result<GuessOutcome, TurnError> {
        let participant = self
            .participants
            .iter()
            .find(|participant| participant.id == participant_id && participant.online)
            .ok_or(TurnError::ParticipantNotOnline)?;
        if participant.role != Participant::Player {
            return Err(TurnError::PlayerRequired);
        }
        let team_id = participant
            .team_id
            .or_else(|| self.state.current_turn.as_ref().map(|turn| turn.team_id))
            .ok_or(TurnError::NoActiveTurn)?;

        self.state.guess(team_id, field_index)
    }

    pub fn skip_turn(&mut self, participant_id: ParticipantId) -> Result<(), TurnError> {
        let participant = self
            .participants
            .iter()
            .find(|participant| participant.id == participant_id && participant.online)
            .ok_or(TurnError::ParticipantNotOnline)?;
        if participant.role != Participant::Player {
            return Err(TurnError::PlayerRequired);
        }
        let team_id = participant
            .team_id
            .or_else(|| self.state.current_turn.as_ref().map(|turn| turn.team_id))
            .ok_or(TurnError::NoActiveTurn)?;

        self.state.skip_turn(team_id)
    }

    pub fn view_for_participant(
        &self,
        participant_id: ParticipantId,
    ) -> Result<GameView, TurnError> {
        let participant = self
            .participants
            .iter()
            .find(|participant| participant.id == participant_id && participant.online)
            .ok_or(TurnError::ParticipantNotOnline)?;

        Ok(self.view_for(&participant.role))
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
                participant.online
                    && participant.team_id == Some(team_id)
                    && &participant.role == role
            })
            .count()
    }

    pub fn shared_online_participant_count(&self, role: &Participant) -> usize {
        self.participants
            .iter()
            .filter(|participant| {
                participant.online && participant.team_id.is_none() && &participant.role == role
            })
            .count()
    }

    pub fn view_for(&self, participant: &Participant) -> GameView {
        let is_game_master = matches!(participant, Participant::GameMaster);

        GameView {
            game_id: self.id,
            board: self.state.board.clone(),
            teams: self.state.teams.clone(),
            online_counts: self
                .state
                .teams
                .iter()
                .map(|team| TeamOnlineCounts {
                    team_id: team.id,
                    players: self.online_participant_count(team.id, &Participant::Player),
                    game_masters: self.online_participant_count(team.id, &Participant::GameMaster),
                })
                .collect(),
            shared_online_counts: SharedOnlineCounts {
                players: self.shared_online_participant_count(&Participant::Player),
                game_masters: self.shared_online_participant_count(&Participant::GameMaster),
            },
            turn_order: self.state.turn_order.clone(),
            next_team: self.state.next_team(),
            current_turn: self.state.current_turn.clone(),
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
                    guessed: field.guessed,
                })
                .collect(),
            phase: self.state.phase.clone(),
        }
    }
}

#[cfg(test)]
#[path = "../../tests/unit/game_state.rs"]
mod tests;
