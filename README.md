# WordSpies

Ein konfigurierbares WordSpies-Backend mit einer kleinen React-Oberfläche.
Spiele unterstützen zwei bis vier Teams, rechteckige Spielfelder von 5×5 bis
7×7, zufällig verteilte Wörter und Rollen, Hinweise, Rateversuche und das
Überspringen eines Zuges. Jedes Spiel erhält einen zufälligen, eindeutigen
9-stelligen Spielcode.

## Inspiration

WordSpies ist von **Codenames** inspiriert. Ein großes Dankeschön an die
Entwickler:innen von Codenames und Czech Games Edition für die Inspiration!
WordSpies ist ein unabhängiges Projekt und steht in keiner Verbindung zu Czech
Games Edition und Codenames.

## Projektstruktur

- `backend/` — Rust-/Actix-WebSocket-Server, Tests und Wortliste
- `frontend/` — React-, TypeScript- und Vite-Weboberfläche

## Eigene Wortliste

Vor dem Start muss mindestens eine eigene Wortliste im Verzeichnis
`backend/wordlist/` angelegt werden. Das Verzeichnis ist von Git ausgeschlossen;
die Listen werden nicht mit dem Projekt ausgeliefert und müssen in jeder lokalen
oder Deployment-Umgebung selbst bereitgestellt werden. Das Backend lädt
automatisch alle nicht versteckten regulären Dateien direkt in diesem Verzeichnis;
die Dateiendung ist dabei unerheblich. Versteckte Dateien wie `.keep` werden
ignoriert.

Jede Wortlistendatei enthält **einen Eintrag pro Zeile**, zum Beispiel:

```text
Stern
Mond
EC-Karte
```

Leere Zeilen werden ignoriert, Leerzeichen am Zeilenanfang und -ende entfernt
und doppelte Einträge über alle Dateien hinweg nur einmal verwendet. Die kombinierten
Listen müssen mindestens so viele unterschiedliche Einträge enthalten wie das Spielfeld
Karten hat: 25 für das Standardbrett (5×5), bis zu 49 für das größte Brett (7×7).
Beim Erstellen eines Spiels werden daraus zufällige Wörter ausgewählt.

## Lokal starten

Voraussetzungen: Rust/Cargo sowie Node.js 22 oder neuer und npm.

Terminal 1 — Backend:

```sh
cd backend
cargo run
```

Der Server lauscht auf `ws://localhost:8080/ws`.

Terminal 2 — React-Oberfläche:

```sh
cd frontend
npm ci
npm run dev
```

Vite zeigt die lokale URL (standardmäßig `http://localhost:5173`) an und leitet
die WebSocket-Verbindung zum Backend weiter.

Um die gebaute Oberfläche lokal vorzuschauen:

```sh
cd frontend
npm run build
npm run preview
```

## Spielablauf in der UI

1. Neues Spiel mit Teamzahl, Brettgröße, Kartenanzahl und optionalem
   Hardcore-Modus erstellen. Die erstellende Verbindung tritt automatisch als
   teamübergreifende Spielleitung bei.
2. Spielnummer mit Mitspielenden teilen. Diese treten mit Spielnummer, Team
   und Rolle bei. Statt eines Teams kann `-` (teamübergreifend, `team_id: null`)
   gewählt werden: damit genügen bei beliebiger Teamzahl zwei Geräte — eines
   für die Spielleitung und eines für die Spieler:innen, die abwechselnd für
   das jeweils aktive Team handeln. Teamgebundene und teamübergreifende
   Teilnehmende können sich beliebig mischen; pro Spiel ist höchstens eine
   teamübergreifende Spielleitung online.
3. Die Spielleitung gibt für das aktive Team einen Hinweis und eine Zahl ein.
   Spielende tippen auf Karten oder überspringen den restlichen Zug.
4. Änderungen (Hinweise, Rateversuche, Zugwechsel) werden per `GameViewPush`
   sofort an alle verbundenen Clients übertragen, jeweils mit der passenden
   rollenabhängigen Spielansicht; eine Abfrage alle 10 Sekunden dient nur als
   Fallback.

Spieler sehen nur die Zuordnung bereits aufgedeckter Karten. Die Spielleitung
sieht den vollständigen Schlüssel. Ein Symbol in der Kartenecke kennzeichnet die
Zuordnung unabhängig von der Farbe (◆ Blau, ▲ Rot, ● Grün, ■ Gelb, — Neutral,
Flagge Assassine). **Rollen sind aktuell nicht authentifiziert und werden vom
Client gewählt** — daher ist die Oberfläche für private Runden,
nicht für vertrauensunwürdige öffentliche Spiele gedacht.

## Nachrichtenbeispiele

Alle Nachrichten laufen über die WebSocket-Verbindung `/ws`.

Spiel erstellen:

```json
{"type":"InitGameRequest","payload":{"team_count":3,"width":6,"height":7,"cards_per_team":6,"hardcore":false}}
```

Beitreten:

```json
{"type":"InitParticipantRequest","payload":{"part":"Player","game_id":123456789,"team_id":1}}
```

Teamübergreifend beitreten (oder `team_id` ganz weglassen):

```json
{"type":"InitParticipantRequest","payload":{"part":"Player","game_id":123456789,"team_id":null}}
```

Die Team-IDs folgen der Reihenfolge Team Blau (`0`), Team Rot (`1`), Team Grün
(`2`) und Team Gelb (`3`). `null` bedeutet „Alle Teams“: Hinweise gelten für
das nächste Team, Rateversuche und Zugüberspringen für das aktive Team.

Hinweis, Versuch und Zug überspringen:

```json
{"type":"SubmitClueRequest","payload":{"game_id":123456789,"clue":"Wald","word_count":3}}
{"type":"SubmitGuessRequest","payload":{"game_id":123456789,"field_index":12}}
{"type":"SkipTurnRequest","payload":{"game_id":123456789}}
```

Die Versuchsantwort enthält `Correct`, `Incorrect`, `Assassin` oder `Ignored`
sowie die aktualisierte rollenabhängige Spielansicht. Alle übrigen verbundenen
Teilnehmenden erhalten bei Änderungen zusätzlich eine `GameViewPush`-Nachricht
mit ihrer eigenen Spielansicht:

```json
{"type":"GameViewPush","payload":{"view":{...}}}
```

Bereits aufgedeckte Karten lösen keine Spielzustandsänderung aus. Ein neutraler
oder gegnerischer Treffer beendet den Zug; ein Assassinen-Treffer beendet das
Spiel.

## Prüfen

```sh
cd backend
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-targets --locked
```

```sh
cd frontend
npm run lint
npm run build
```

GitHub Actions führt Rust-Formatierung, Clippy, Tests in Docker sowie
Frontend-Lint und -Build bei Push und Pull Request aus.

## Versionierung und Releases

Nach Änderungen auf `main` erstellt release-please bei Bedarf einen Release-PR.
Mehrere Änderungen werden dabei zu einem Release zusammengefasst. Nach dem Merge
des Release-PRs aktualisiert der Bot die Version in `backend/Cargo.toml` und
`backend/Cargo.lock` und erstellt ein GitHub Release mit `v`-Tag.

Für jedes veröffentlichte Release baut die Pipeline ein Linux-x86_64-Binary und
hängt ein `.tar.gz`-Archiv, ein AppImage und deren SHA-256-Prüfsummen an. Das
AppImage enthält das Backend, legt aber keine Wortliste bei. Sie muss unter
`$XDG_DATA_HOME/wordspies/wordlist/` abgelegt werden (standardmäßig
`~/.local/share/wordspies/wordlist/`).

Außerdem veröffentlicht die Pipeline ein Docker-Image in der GitHub Container
Registry. Es erhält ausschließlich den jeweiligen Versionstag, zum Beispiel
`ghcr.io/kartoff8xe/codenames:v0.2.0`; ein `latest`-Tag wird nicht veröffentlicht.
Die Wortliste wird zur Laufzeit eingebunden, zum Beispiel:

```sh
VERSION=v0.2.0
docker run --rm -p 8080:8080 \
  -v "$PWD/wordlist:/app/wordlist:ro" \
  "ghcr.io/kartoff8xe/codenames:${VERSION}"
```

Die Wortlistendateien werden nicht in die Release-Artefakte oder das Image
kopiert.

Für korrekte automatische Versionssprünge müssen PR-Titel dem Conventional-
Commits-Format folgen (bei Squash-Merges wird der Titel zum Commit):

- `feat: ...` — Minor
- `fix: ...` — Patch
- `chore: ...` — kein Release
- `feat!: ...` — Major

Da die aktuelle Version `0.2.0` ist, wird ein Major-Bump bei `feat!` zu
`1.0.0`; ein normales `feat` erhöht weiterhin die Minor-Version.
GitHub Actions muss in den Repository-Einstellungen PRs erstellen dürfen. Mit
dem Standard-`GITHUB_TOKEN` werden CI-Workflows auf vom Bot erstellten Release-
PRs nicht automatisch ausgelöst. Dafür kann optional ein Token als
`RELEASE_PLEASE_TOKEN`-Repository-Secret hinterlegt werden.

## Backend-Docker-Image

Das Dockerfile baut das Rust-Backend:

```sh
docker build -t wordspies-backend .
docker run --rm -p 8080:8080 \
  -v "$PWD/wordlist:/app/wordlist:ro" \
  wordspies-backend
```
