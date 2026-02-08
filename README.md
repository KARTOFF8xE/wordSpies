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

* blue has always 9 words, red only 8. But blue always starts

## Objects
    * RequestGame {}
    * Field { index: u32, word: String }
    * Game { Fields: Vec<Field>, RedPoints: u16, BluePoints: u16, Turn: State }

## Enum
    * State { BluesTurn, RedsTurn }
