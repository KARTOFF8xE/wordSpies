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
    assert_eq!(
        state.add_team(),
        Err(TeamCreationError::TeamLimitReached)
    );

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
