use super::*;
use std::collections::HashSet;
use std::io::Cursor;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temporary_wordlist_directory() -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "wordspies-wordlists-{}-{nonce}",
        std::process::id()
    ));
    std::fs::create_dir(&path).unwrap();
    path
}

fn game_with_active_turn(assignments: Vec<FieldAssignment>) -> (Game, ParticipantId) {
    let mut state = GameState::with_setup(3, 5, 5, 6, false).unwrap();
    state.fields = assignments
        .into_iter()
        .enumerate()
        .map(|(index, assignment)| Field {
            index: index as u32,
            word: format!("word-{index}"),
            assignment,
            revealed: false,
            guessed: false,
        })
        .collect();
    state.current_turn = Some(TurnState {
        team_id: TeamId(0),
        clue: "test".into(),
        word_count: 2,
        guesses_remaining: 3,
    });
    state.phase = GamePhase::InProgress {
        active_team: TeamId(0),
    };

    let mut game = Game {
        id: 7,
        participants: Vec::new(),
        state,
    };
    let player_id = game
        .add_participant(Participant::Player, Some(TeamId(0)))
        .unwrap();
    (game, player_id)
}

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
        .add_participant(Participant::Player, Some(TeamId(0)))
        .unwrap();
    game.add_participant(Participant::GameMaster, Some(TeamId(0)))
        .unwrap();
    game.add_participant(Participant::Player, Some(TeamId(1)))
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
        game.add_participant(Participant::Player, Some(TeamId(2))),
        Err(GameJoinError::UnknownTeam(TeamId(2)))
    );
}

#[test]
fn game_views_report_online_players_and_game_masters_per_team() {
    let mut game = Game {
        id: 7,
        participants: Vec::new(),
        state: GameState::with_setup(2, 5, 5, 8, false).unwrap(),
    };

    game.add_participant(Participant::Player, Some(TeamId(0)))
        .unwrap();
    let offline_player = game
        .add_participant(Participant::Player, Some(TeamId(0)))
        .unwrap();
    game.add_participant(Participant::GameMaster, Some(TeamId(0)))
        .unwrap();
    game.add_participant(Participant::Player, Some(TeamId(1)))
        .unwrap();
    game.mark_participant_offline(offline_player);

    let view = game.view_for(&Participant::Player);

    assert_eq!(
        view.online_counts,
        vec![
            TeamOnlineCounts {
                team_id: TeamId(0),
                players: 1,
                game_masters: 1,
            },
            TeamOnlineCounts {
                team_id: TeamId(1),
                players: 1,
                game_masters: 0,
            },
        ]
    );
    assert_eq!(
        view.shared_online_counts,
        SharedOnlineCounts {
            players: 0,
            game_masters: 0,
        }
    );
}

#[test]
fn team_errors_use_color_names_instead_of_team_ids() {
    assert_eq!(
        GameJoinError::UnknownTeam(TeamId(2)).to_string(),
        "Team Grün existiert nicht"
    );
    assert_eq!(
        TurnError::WrongTeam {
            expected: TeamId(0),
            actual: TeamId(1),
        }
        .to_string(),
        "Team Rot ist nicht an der Reihe; erwartet wird Team Blau"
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
        .add_participant(Participant::Player, Some(TeamId(0)))
        .unwrap();
    assert_eq!(
        game.submit_clue(player_id, "Wald".into(), 2),
        Err(TurnError::TeamLeaderRequired)
    );

    let leader_id = game
        .add_participant(Participant::GameMaster, Some(TeamId(0)))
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
fn correct_guess_reveals_card_and_reduces_remaining_guesses() {
    let (mut game, player_id) = game_with_active_turn(vec![
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Neutral,
    ]);

    assert_eq!(game.submit_guess(player_id, 0), Ok(GuessOutcome::Correct));
    assert!(game.state.fields[0].revealed);
    assert_eq!(
        game.state.current_turn.as_ref().unwrap().guesses_remaining,
        2
    );
    assert_eq!(game.state.teams()[0].score, 1);
    assert_eq!(game.state.next_team(), Some(TeamId(0)));
}

#[test]
fn clicking_a_revealed_card_is_ignored_without_changing_game_state() {
    let (mut game, player_id) = game_with_active_turn(vec![
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Neutral,
    ]);

    assert_eq!(game.submit_guess(player_id, 0), Ok(GuessOutcome::Correct));
    let state_after_first_guess = game.state.clone();

    assert_eq!(game.submit_guess(player_id, 0), Ok(GuessOutcome::Ignored));
    assert_eq!(game.state, state_after_first_guess);
}

#[test]
fn a_neutral_or_opponent_card_ends_the_active_turn() {
    for assignment in [FieldAssignment::Neutral, FieldAssignment::Team(TeamId(1))] {
        let (mut game, player_id) = game_with_active_turn(vec![
            assignment,
            FieldAssignment::Team(TeamId(1)),
            FieldAssignment::Team(TeamId(0)),
        ]);

        assert_eq!(game.submit_guess(player_id, 0), Ok(GuessOutcome::Incorrect));
        assert!(game.state.fields[0].revealed);
        assert!(game.state.current_turn.is_none());
        assert_eq!(game.state.next_team(), Some(TeamId(1)));
    }
}

#[test]
fn revealing_an_opponent_card_increments_that_teams_counter() {
    let (mut game, player_id) = game_with_active_turn(vec![
        FieldAssignment::Team(TeamId(1)),
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Team(TeamId(1)),
    ]);

    assert_eq!(game.submit_guess(player_id, 0), Ok(GuessOutcome::Incorrect));
    assert_eq!(game.state.teams()[0].score, 0);
    assert_eq!(game.state.teams()[1].score, 1);
    assert_eq!(game.state.teams()[2].score, 0);
    assert!(game.state.current_turn.is_none());
    assert_eq!(game.state.next_team(), Some(TeamId(1)));

    assert_eq!(
        game.submit_guess(player_id, 1),
        Err(TurnError::NoActiveTurn)
    );
    assert_eq!(game.state.teams()[0].score, 0);
}

#[test]
fn revealing_the_last_card_of_an_opponent_makes_that_team_win() {
    let (mut game, player_id) = game_with_active_turn(vec![
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Team(TeamId(1)),
    ]);

    assert_eq!(game.submit_guess(player_id, 1), Ok(GuessOutcome::Incorrect));
    assert_eq!(game.state.teams()[0].score, 0);
    assert_eq!(game.state.teams()[1].score, 1);
    assert_eq!(game.state.current_turn, None);
    assert_eq!(game.state.next_team(), None);
    assert_eq!(
        game.state.phase,
        GamePhase::Finished {
            winners: vec![TeamId(1)],
            losing_team: None,
        }
    );
}

#[test]
fn finishing_reveals_all_cards_and_assignments_for_players() {
    let (mut game, player_id) = game_with_active_turn(vec![
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Neutral,
        FieldAssignment::Assassin,
    ]);

    assert_eq!(game.submit_guess(player_id, 0), Ok(GuessOutcome::Correct));
    assert!(game.state.fields.iter().all(|field| field.revealed));
    let player_view = game.view_for(&Participant::Player);
    assert!(
        player_view
            .fields
            .iter()
            .all(|field| field.revealed && field.assignment.is_some())
    );
    assert!(player_view.fields[0].guessed);
    assert!(!player_view.fields[1].guessed);
    assert!(!player_view.fields[2].guessed);
}

#[test]
fn assassin_ends_game_and_all_other_teams_win() {
    let (mut game, player_id) = game_with_active_turn(vec![
        FieldAssignment::Assassin,
        FieldAssignment::Team(TeamId(0)),
    ]);

    assert_eq!(game.submit_guess(player_id, 0), Ok(GuessOutcome::Assassin));
    assert!(game.state.fields[0].revealed);
    assert!(game.state.current_turn.is_none());
    assert_eq!(game.state.next_team(), None);
    assert_eq!(
        game.state.phase,
        GamePhase::Finished {
            winners: vec![TeamId(1), TeamId(2)],
            losing_team: Some(TeamId(0)),
        }
    );
}

#[test]
fn revealing_all_own_cards_wins_and_exhausting_guesses_ends_turn() {
    let (mut game, player_id) = game_with_active_turn(vec![
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Neutral,
    ]);

    assert_eq!(game.submit_guess(player_id, 0), Ok(GuessOutcome::Correct));
    assert_eq!(
        game.state.phase,
        GamePhase::Finished {
            winners: vec![TeamId(0)],
            losing_team: None,
        }
    );

    let (mut game, player_id) = game_with_active_turn(vec![
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Team(TeamId(0)),
    ]);
    game.state.current_turn.as_mut().unwrap().guesses_remaining = 1;
    assert_eq!(game.submit_guess(player_id, 0), Ok(GuessOutcome::Correct));
    assert!(game.state.current_turn.is_none());
    assert_eq!(game.state.next_team(), Some(TeamId(1)));
}

#[test]
fn active_team_player_can_skip_without_revealing_a_card() {
    let (mut game, player_id) = game_with_active_turn(vec![
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Neutral,
    ]);
    let fields_before_skip = game.state.fields.clone();

    assert_eq!(game.skip_turn(player_id), Ok(()));
    assert_eq!(game.state.fields, fields_before_skip);
    assert!(game.state.current_turn.is_none());
    assert_eq!(game.state.next_team(), Some(TeamId(1)));
}

#[test]
fn only_a_player_from_the_active_team_can_skip() {
    let (mut game, _) = game_with_active_turn(vec![
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Neutral,
    ]);
    let other_team_player = game
        .add_participant(Participant::Player, Some(TeamId(1)))
        .unwrap();
    let game_master = game
        .add_participant(Participant::GameMaster, Some(TeamId(0)))
        .unwrap();

    assert_eq!(
        game.skip_turn(other_team_player),
        Err(TurnError::WrongTeam {
            expected: TeamId(0),
            actual: TeamId(1),
        })
    );
    assert_eq!(game.skip_turn(game_master), Err(TurnError::PlayerRequired));
    assert!(game.state.current_turn.is_some());
}

#[test]
fn word_list_loader_returns_unique_nonempty_trimmed_lines() {
    let source = Cursor::new("  Stern  \n\n-weise\nMond\nStern\nEC-Karte\n");

    let words =
        crate::wordlist::random_words_from_readers([(PathBuf::from("reader"), source)], 4).unwrap();

    assert_eq!(
        words.into_iter().collect::<HashSet<_>>(),
        HashSet::from([
            "Stern".into(),
            "-weise".into(),
            "Mond".into(),
            "EC-Karte".into(),
        ])
    );
}

#[test]
fn word_list_loader_reports_when_there_are_not_enough_unique_words() {
    let source = Cursor::new("Stern\nStern\n\n");

    assert!(matches!(
        crate::wordlist::random_words_from_readers([(PathBuf::from("reader"), source)], 2),
        Err(crate::wordlist::WordListError::NotEnoughWords {
            required: 2,
            available: 1
        })
    ));
}

#[test]
fn directory_loader_combines_all_visible_files_and_skips_hidden_files() {
    let directory = temporary_wordlist_directory();
    std::fs::write(directory.join("A1"), "Birne\nApfel\n").unwrap();
    std::fs::write(directory.join("A2"), "Apfel\nWolke\n").unwrap();
    std::fs::write(directory.join(".keep"), "").unwrap();

    let result = crate::wordlist::load_random_words_from_directory(&directory, 3);
    std::fs::remove_dir_all(&directory).unwrap();
    let words = result.unwrap();

    assert_eq!(
        words.into_iter().collect::<HashSet<_>>(),
        HashSet::from(["Birne".into(), "Apfel".into(), "Wolke".into()])
    );
}

#[test]
fn directory_loader_rejects_csv_formatted_files() {
    let directory = temporary_wordlist_directory();
    std::fs::write(directory.join("valid"), "Birne\nApfel\n").unwrap();
    std::fs::write(directory.join("invalid"), "Lemma,URL,Wortart\n").unwrap();

    let result = crate::wordlist::load_random_words_from_directory(&directory, 1);
    std::fs::remove_dir_all(&directory).unwrap();

    assert!(matches!(
        result,
        Err(crate::wordlist::WordListError::InvalidFormat { line: 1, .. })
    ));
}

#[test]
fn directory_loader_rejects_empty_files() {
    let directory = temporary_wordlist_directory();
    std::fs::write(directory.join("empty"), "").unwrap();

    let result = crate::wordlist::load_random_words_from_directory(&directory, 1);
    std::fs::remove_dir_all(&directory).unwrap();

    assert!(matches!(
        result,
        Err(crate::wordlist::WordListError::EmptyList { .. })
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
        team_id: Some(TeamId(1)),
    };

    assert_eq!(
        serde_json::to_string(&request).unwrap(),
        r#"{"type":"InitParticipantRequest","payload":{"part":"Player","game_id":7,"team_id":1}}"#
    );

    let shared_request = crate::messages::external::Requests::InitParticipantRequest {
        part: Participant::Player,
        game_id: 7,
        team_id: None,
    };

    assert_eq!(
        serde_json::to_string(&shared_request).unwrap(),
        r#"{"type":"InitParticipantRequest","payload":{"part":"Player","game_id":7,"team_id":null}}"#
    );
    match serde_json::from_str::<crate::messages::external::Requests>(
        r#"{"type":"InitParticipantRequest","payload":{"part":"Player","game_id":7}}"#,
    )
    .unwrap()
    {
        crate::messages::external::Requests::InitParticipantRequest { team_id, .. } => {
            assert_eq!(team_id, None);
        }
        other => panic!("unexpected request: {other:?}"),
    }
}

#[test]
fn guess_request_includes_field_index() {
    let request = crate::messages::external::Requests::SubmitGuessRequest {
        game_id: 7,
        field_index: 12,
    };

    assert_eq!(
        serde_json::to_string(&request).unwrap(),
        r#"{"type":"SubmitGuessRequest","payload":{"game_id":7,"field_index":12}}"#
    );
}

#[test]
fn skip_turn_request_includes_game_id() {
    let request = crate::messages::external::Requests::SkipTurnRequest { game_id: 7 };

    assert_eq!(
        serde_json::to_string(&request).unwrap(),
        r#"{"type":"SkipTurnRequest","payload":{"game_id":7}}"#
    );
}

#[test]
fn shared_participants_act_for_the_current_team() {
    let (mut game, _) = game_with_active_turn(vec![
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Team(TeamId(1)),
        FieldAssignment::Team(TeamId(0)),
        FieldAssignment::Team(TeamId(1)),
        FieldAssignment::Neutral,
    ]);
    let shared_master = game.add_participant(Participant::GameMaster, None).unwrap();
    let shared_player = game.add_participant(Participant::Player, None).unwrap();

    assert_eq!(
        game.submit_clue(shared_master, "Wald".into(), 2),
        Err(TurnError::ClueAlreadySubmitted)
    );
    assert_eq!(
        game.submit_guess(shared_player, 0),
        Ok(GuessOutcome::Correct)
    );
    assert_eq!(
        game.submit_guess(shared_player, 1),
        Ok(GuessOutcome::Incorrect)
    );
    assert_eq!(game.state.next_team(), Some(TeamId(1)));

    game.state.current_turn = Some(TurnState {
        team_id: TeamId(1),
        clue: "Mond".into(),
        word_count: 1,
        guesses_remaining: 2,
    });
    game.state.phase = GamePhase::InProgress {
        active_team: TeamId(1),
    };
    assert_eq!(game.skip_turn(shared_player), Ok(()));
    assert_eq!(game.state.next_team(), Some(TeamId(2)));
    game.submit_clue(shared_master, "Stern".into(), 1).unwrap();
    assert_eq!(game.state.current_turn.as_ref().unwrap().team_id, TeamId(2));
}

#[test]
fn shared_game_master_coexists_with_team_specific_participants() {
    let mut game = Game {
        id: 7,
        participants: Vec::new(),
        state: GameState::with_setup(2, 5, 5, 8, false).unwrap(),
    };

    game.add_participant(Participant::GameMaster, Some(TeamId(0)))
        .unwrap();
    game.add_participant(Participant::GameMaster, None).unwrap();
    game.add_participant(Participant::Player, None).unwrap();
    assert_eq!(
        game.add_participant(Participant::GameMaster, None),
        Err(GameJoinError::SharedTeamLeaderAlreadyOnline)
    );

    let view = game.view_for(&Participant::Player);
    assert_eq!(view.online_counts[0].game_masters, 1);
    assert_eq!(view.online_counts[1].game_masters, 0);
    assert_eq!(
        view.shared_online_counts,
        SharedOnlineCounts {
            players: 1,
            game_masters: 1,
        }
    );
}
