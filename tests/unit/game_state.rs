use super::*;
use std::collections::HashSet;
use std::io::Cursor;

#[test]
fn game_setup_assigns_colors_and_extra_cards_to_first_half_of_teams() {
    let mut state = GameState::with_setup(4, 6, 5, 6, false).unwrap();

    assert_eq!(
        state
            .teams()
            .iter()
            .map(|team| team.color)
            .collect::<Vec<_>>(),
        TeamColor::ALL.to_vec()
    );
    assert_eq!(state.team_card_counts(), vec![7, 7, 6, 6]);
    assert_eq!(
        state.turn_order,
        vec![TeamId(0), TeamId(1), TeamId(2), TeamId(3)]
    );
    assert_eq!(state.add_team(), Err(GameSetupError::TeamLimitReached));
}

#[test]
fn game_setup_reproduces_classic_two_team_board() {
    let mut state = GameState::with_setup(2, 5, 5, 8, false).unwrap();

    assert_eq!(state.team_card_counts(), vec![9, 8]);
    assert_eq!(state.neutral_card_count(), 7);
    assert_eq!(state.black_card_count(), 1);

    let words = (0..25).map(|index| format!("word-{index}")).collect();
    state.deal_words(words).unwrap();

    assert_eq!(state.fields.len(), 25);
    assert_eq!(
        state
            .fields
            .iter()
            .filter(|field| field.assignment == FieldAssignment::Team(TeamId(0)))
            .count(),
        9
    );
    assert_eq!(
        state
            .fields
            .iter()
            .filter(|field| field.assignment == FieldAssignment::Team(TeamId(1)))
            .count(),
        8
    );
    assert_eq!(
        state
            .fields
            .iter()
            .filter(|field| field.assignment == FieldAssignment::Neutral)
            .count(),
        7
    );
    assert_eq!(
        state
            .fields
            .iter()
            .filter(|field| field.assignment == FieldAssignment::Assassin)
            .count(),
        1
    );
    assert_eq!(
        state
            .fields
            .iter()
            .map(|field| field.word.as_str())
            .collect::<HashSet<_>>()
            .len(),
        25
    );
}

#[test]
fn game_setup_supports_three_teams_on_rectangular_board() {
    let state = GameState::with_setup(3, 6, 7, 6, false).unwrap();

    assert_eq!(state.team_card_counts(), vec![7, 6, 6]);
    assert_eq!(state.board.total_cards(), 42);
    assert_eq!(state.neutral_card_count(), 22);
    assert_eq!(state.black_card_count(), 1);
}

#[test]
fn hardcore_turns_every_neutral_card_into_an_assassin() {
    let mut state = GameState::with_setup(4, 6, 5, 6, true).unwrap();

    assert_eq!(state.neutral_card_count(), 0);
    assert_eq!(state.black_card_count(), 4);

    let words = (0..30).map(|index| format!("word-{index}")).collect();
    state.deal_words(words).unwrap();
    assert_eq!(
        state
            .fields
            .iter()
            .filter(|field| field.assignment == FieldAssignment::Assassin)
            .count(),
        4
    );
}

#[test]
fn game_views_hide_unrevealed_assignments_from_players() {
    let mut state = GameState::with_setup(2, 5, 5, 8, false).unwrap();
    let words = (0..25).map(|index| format!("word-{index}")).collect();
    state.deal_words(words).unwrap();
    state.fields[0].revealed = true;

    let game = Game {
        id: 7,
        participants: Vec::new(),
        state,
    };
    let player_view = game.view_for(&Participant::Player);
    let game_master_view = game.view_for(&Participant::GameMaster);

    assert!(player_view.fields[0].assignment.is_some());
    assert!(
        player_view.fields[1..]
            .iter()
            .all(|field| field.assignment.is_none())
    );
    assert!(
        game_master_view
            .fields
            .iter()
            .all(|field| field.assignment.is_some())
    );

    let serialized_player_view = serde_json::to_value(player_view).unwrap();
    let hidden_field = &serialized_player_view["fields"][1];
    assert!(hidden_field.get("assignment").is_none());
}

#[test]
fn participants_are_assigned_to_existing_teams_and_track_online_state() {
    let mut game = Game {
        id: 7,
        participants: Vec::new(),
        state: GameState::with_setup(2, 5, 5, 8, false).unwrap(),
    };

    let blue_player = game
        .add_participant(Participant::Player, TeamId(0))
        .unwrap();
    game.add_participant(Participant::GameMaster, TeamId(0))
        .unwrap();
    game.add_participant(Participant::Player, TeamId(1))
        .unwrap();

    assert_eq!(
        game.online_participant_count(TeamId(0), &Participant::Player),
        1
    );
    assert_eq!(
        game.online_participant_count(TeamId(0), &Participant::GameMaster),
        1
    );
    assert!(game.mark_participant_offline(blue_player));
    assert_eq!(
        game.online_participant_count(TeamId(0), &Participant::Player),
        0
    );
    assert_eq!(
        game.add_participant(Participant::Player, TeamId(2)),
        Err(GameJoinError::UnknownTeam(TeamId(2)))
    );
}

#[test]
fn game_tracks_next_team_and_clue_plus_one_guess() {
    let mut state = GameState::with_setup(3, 5, 5, 6, false).unwrap();
    assert_eq!(state.next_team(), Some(TeamId(0)));

    state.submit_clue(TeamId(0), "  Wald  ".into(), 4).unwrap();
    let turn = state.current_turn.as_ref().unwrap();
    assert_eq!(turn.clue, "Wald");
    assert_eq!(turn.word_count, 4);
    assert_eq!(turn.guesses_remaining, 5);
    assert_eq!(
        state.phase,
        GamePhase::InProgress {
            active_team: TeamId(0)
        }
    );

    assert_eq!(
        state.submit_clue(TeamId(0), "Baum".into(), 2),
        Err(TurnError::ClueAlreadySubmitted)
    );
    assert_eq!(state.advance_turn(), Ok(TeamId(1)));
    assert_eq!(state.next_team(), Some(TeamId(1)));
    assert!(state.current_turn.is_none());
}

#[test]
fn only_the_online_team_leader_of_the_next_team_can_submit_a_clue() {
    let mut game = Game {
        id: 7,
        participants: Vec::new(),
        state: GameState::with_setup(2, 5, 5, 8, false).unwrap(),
    };
    let player_id = game
        .add_participant(Participant::Player, TeamId(0))
        .unwrap();
    assert_eq!(
        game.submit_clue(player_id, "Wald".into(), 2),
        Err(TurnError::TeamLeaderRequired)
    );

    let leader_id = game
        .add_participant(Participant::GameMaster, TeamId(0))
        .unwrap();
    game.submit_clue(leader_id, "Wald".into(), 2).unwrap();
    assert_eq!(
        game.state.current_turn.as_ref().unwrap().guesses_remaining,
        3
    );
}

#[test]
fn clue_requires_nonempty_text_and_positive_word_count() {
    let mut state = GameState::with_setup(2, 5, 5, 8, false).unwrap();
    assert_eq!(
        state.submit_clue(TeamId(0), "  ".into(), 1),
        Err(TurnError::EmptyClue)
    );
    assert_eq!(
        state.submit_clue(TeamId(0), "Wald".into(), 0),
        Err(TurnError::InvalidWordCount)
    );
}

#[test]
fn word_list_loader_returns_unique_non_affix_lemmas() {
    let source = Cursor::new(
        "Lemma,URL,Wortart\nStern,url,Substantiv\n-weise,url,Affix\nMond,url,Substantiv\nStern,url,Substantiv\nEC-Karte,url,Substantiv\n",
    );

    let words = crate::wordlist::random_words_from_reader(source, 3).unwrap();

    assert_eq!(
        words.into_iter().collect::<HashSet<_>>(),
        HashSet::from(["Stern".into(), "Mond".into(), "EC-Karte".into()])
    );
}

#[test]
fn word_list_loader_reports_when_there_are_not_enough_unique_words() {
    let source = Cursor::new("Lemma,Wortart\nStern,Substantiv\nStern,Substantiv\n");

    assert!(matches!(
        crate::wordlist::random_words_from_reader(source, 2),
        Err(crate::wordlist::WordListError::NotEnoughWords {
            required: 2,
            available: 1
        })
    ));
}

#[test]
fn game_setup_rejects_dimensions_outside_five_to_seven() {
    assert_eq!(
        GameState::with_setup(2, 4, 5, 6, false),
        Err(GameSetupError::InvalidBoardDimensions {
            width: 4,
            height: 5,
        })
    );
    assert_eq!(
        GameState::with_setup(2, 5, 8, 6, false),
        Err(GameSetupError::InvalidBoardDimensions {
            width: 5,
            height: 8,
        })
    );
}

#[test]
fn game_setup_requires_six_cards_per_team_and_room_for_an_assassin() {
    assert_eq!(
        GameState::with_setup(2, 5, 5, 5, false),
        Err(GameSetupError::TooFewCardsPerTeam(5))
    );
    assert_eq!(
        GameState::with_setup(4, 5, 5, 6, false),
        Err(GameSetupError::BoardTooSmall {
            required: 27,
            available: 25,
        })
    );
}

#[test]
fn init_game_request_includes_board_and_team_settings() {
    let request = crate::messages::external::Requests::InitGameRequest {
        team_count: 3,
        width: 6,
        height: 7,
        cards_per_team: 6,
        hardcore: true,
    };

    assert_eq!(
        serde_json::to_string(&request).unwrap(),
        r#"{"type":"InitGameRequest","payload":{"team_count":3,"width":6,"height":7,"cards_per_team":6,"hardcore":true}}"#
    );
}

#[test]
fn participant_join_request_includes_team_id() {
    let request = crate::messages::external::Requests::InitParticipantRequest {
        part: Participant::Player,
        game_id: 7,
        team_id: TeamId(1),
    };

    assert_eq!(
        serde_json::to_string(&request).unwrap(),
        r#"{"type":"InitParticipantRequest","payload":{"part":"Player","game_id":7,"team_id":1}}"#
    );
}
