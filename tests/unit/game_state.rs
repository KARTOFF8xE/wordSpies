use super::*;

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
    let state = GameState::with_setup(2, 5, 5, 8, false).unwrap();

    assert_eq!(state.team_card_counts(), vec![9, 8]);
    assert_eq!(state.neutral_card_count(), 7);
    assert_eq!(state.black_card_count(), 1);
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
    let state = GameState::with_setup(4, 6, 5, 6, true).unwrap();

    assert_eq!(state.neutral_card_count(), 0);
    assert_eq!(state.black_card_count(), 4);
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
