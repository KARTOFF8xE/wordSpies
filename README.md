```mermaid
sequenceDiagram
    participant Server
    participant Player
    participant Gamemaster

    Player ->> Server: request Game
    Note over  Server: requests 25 random words from wordlist <br> and assigns 8/9 words to each team
    Server -->> Player: sends 25 words
    Server -->> Gamemaster: sends 25 words with respective assignments

    Note over Server, Gamemaster: starting Game
    Server ->> Player: blues turn
    Server ->> Gamemaster: blues turn
    Gamemaster ->> Server: defines num of words
    Server -->> Player: num of words + 1
    loop blues turn
        Player ->> Server: enters word
        Note over Server: evaluates correctness of word
        alt word is correct
            Server -->> Player: loop continuous
            Server -->> Gamemaster: loop continuous
        else word is not correct
            Server -->> Player: break loop, reds turn starts
            Server -->> Gamemaster: break loop, reds turn starts
        else black field
            Server -->> Player: black field -> red wins
            Server -->> Gamemaster: black field -> red wins
        end
    end
    Server ->> Player: reds turn
    Server ->> Gamemaster: reds turn
    Gamemaster ->> Server: defines num of words
    Server -->> Player: num of words + 1
    loop reds turn
        Player ->> Server: enters word
        Note over Server: evaluates correctness of word
        alt word is correct
            Server -->> Player: loop continuous
            Server -->> Gamemaster: loop continuous
        else word is not correct
            Server -->> Player: break loop, blues turn starts
            Server -->> Gamemaster: break loop, blues turn starts
        else black field
            Server -->> Player: black field -> blue wins
            Server -->> Gamemaster: black field -> blue wins
        end
    end

```

In the classic two-team setup, the starting team has one extra word and starts
the game.

## Current game state model

Each game starts in the lobby with its teams, turn order, and board configured.
Fields can be assigned to any team, neutral or the assassin. The phase is
either `Lobby`, `InProgress` with an active team, or `Finished` with winner
teams and an optional losing team.

When creating a game, the client chooses between two and four teams, board
width and height (each 5–7), and the base number of cards per team (at least
six). The first half of the teams, rounded down, receive one extra card. Teams
are assigned fixed colors (blue, red, green, yellow) in turn order.

At least one cell is reserved for the assassin. Remaining cells are neutral,
or all become assassin cards in hardcore mode. Setup is rejected if the chosen
team cards do not leave room for an assassin.

At game creation, unique lemmas are read from `wordlist/words.csv`, shuffled,
and the first entries needed to fill the board are used. Affixes and duplicate
lemmas are excluded. Team, neutral, and assassin assignments are then shuffled
across the selected words.

When joining a game, the requested participant role determines the initial
view: game masters receive all assignments, while players receive assignments
only for revealed cards. Hidden assignments are omitted from the player JSON.
Each join request must also include a `team_id` belonging to the game. The
server stores participant IDs, roles, teams, and online status; the WebSocket
close event marks a participant offline. Roles are currently client-selected
and are not authenticated.

The first team in turn order (blue) is always the next team to act. Its online
team leader can submit a non-empty clue and a positive word count. The game
stores a guess allowance of `word_count + 1`; the updated view includes the
next team and current clue. Participants can request the latest role-filtered
view with `GetGameViewRequest`. A player from the active team submits a
`SubmitGuessRequest` with a field index. The response identifies the result as
`Correct`, `Incorrect`, `Assassin`, or `Ignored`. Correct guesses reveal the
team's card and consume one guess; guessing all of the team's cards wins.
Neutral or opposing-team cards end the turn. Clicking an already revealed card
is ignored without changing the state. An assassin ends the game: the active
team loses and all other teams win. An active-team player can also skip the
rest of the turn with `SkipTurnRequest`, without revealing a card. Live
broadcasts are not implemented yet.

Create a game by sending a WebSocket request such as
`{"type":"InitGameRequest","payload":{"team_count":3,"width":6,"height":7,"cards_per_team":6,"hardcore":false}}`.

Join a team with a request such as
`{"type":"InitParticipantRequest","payload":{"part":"Player","game_id":0,"team_id":1}}`.

The active team leader can submit a clue with
`{"type":"SubmitClueRequest","payload":{"game_id":0,"clue":"Wald","word_count":3}}`.
An active-team player can guess a field with
`{"type":"SubmitGuessRequest","payload":{"game_id":0,"field_index":12}}`.
An active-team player can end the turn without another guess with
`{"type":"SkipTurnRequest","payload":{"game_id":0}}`.
The active player team can request its current view with
`{"type":"GetGameViewRequest","payload":{"game_id":0}}`.

## Docker

Build the runtime image and start the server with:

```sh
docker build -t wordspies .
docker run --rm -p 8080:8080 wordspies
```

The WebSocket endpoint is available at `ws://localhost:8080/ws`. CI runs all
tests in the Docker `test` stage and also builds the runtime image.
