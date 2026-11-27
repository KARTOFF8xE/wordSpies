use super::*;

#[test]
fn game_state_supports_more_than_two_teams() {
    let mut state = GameState::default();
    let team_ids: Vec<_> = (0..GameState::MAX_TEAMS)
        .map(|_| state.add_team().unwrap())
        .collect();

    assert_eq!(
        state
            .teams()
            .iter()
            .map(|team| team.color)
            .collect::<Vec<_>>(),
        TeamColor::ALL.to_vec()
    );
    assert_eq!(state.add_team(), Err(TeamCreationError::TeamLimitReached));

    state.turn_order = team_ids.clone();
    state.fields = vec![
        Field {
            index: 0,
            word: "Stern".into(),
            assignment: FieldAssignment::Team(team_ids[2]),
            revealed: false,
        },
        Field {
            index: 1,
            word: "Mond".into(),
            assignment: FieldAssignment::Neutral,
            revealed: true,
        },
        Field {
            index: 2,
            word: "Nacht".into(),
            assignment: FieldAssignment::Assassin,
            revealed: false,
        },
    ];
    state.phase = GamePhase::InProgress {
        active_team: team_ids[0],
    };

    let encoded = serde_json::to_string(&state).unwrap();
    let decoded: GameState = serde_json::from_str(&encoded).unwrap();

    assert_eq!(decoded, state);
}

#[test]
fn game_creation_configures_requested_team_count_and_order() {
    let state = GameState::with_team_count(3).unwrap();

    assert_eq!(state.teams().len(), 3);
    assert_eq!(state.turn_order, vec![TeamId(0), TeamId(1), TeamId(2)]);
    assert_eq!(
        state
            .teams()
            .iter()
            .map(|team| team.color)
            .collect::<Vec<_>>(),
        vec![TeamColor::Blue, TeamColor::Red, TeamColor::Green]
    );
}

#[test]
fn game_creation_rejects_team_counts_outside_two_to_four() {
    assert_eq!(
        GameState::with_team_count(1),
        Err(TeamCreationError::InvalidTeamCount(1))
    );
    assert_eq!(
        GameState::with_team_count(5),
        Err(TeamCreationError::InvalidTeamCount(5))
    );
}

#[test]
fn init_game_request_includes_team_count() {
    let request = crate::messages::external::Requests::InitGameRequest { team_count: 3 };

    assert_eq!(
        serde_json::to_string(&request).unwrap(),
        r#"{"type":"InitGameRequest","payload":{"team_count":3}}"#
    );
}
