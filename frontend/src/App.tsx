import { useCallback, useEffect, useRef, useState } from 'react'
import {
  ArrowDownRight,
  ArrowRight,
  Check,
  Circle,
  Clipboard,
  Crown,
  Diamond,
  Eye,
  Flag,
  Lightbulb,
  RotateCw,
  Shield,
  Sparkles,
  Square,
  Triangle,
  Users,
  Wifi,
  WifiOff,
} from 'lucide-react'
import type { CSSProperties, FormEvent } from 'react'
import './App.css'

type SymbolShape = 'diamond' | 'triangle' | 'circle' | 'square'

type Participant = 'Player' | 'GameMaster'
type Assignment = { Team: number } | 'Neutral' | 'Assassin'
type GuessOutcome = 'Correct' | 'Incorrect' | 'Assassin' | 'Ignored'
type ErrorLocation = 'connection' | 'create' | 'join' | 'game'

interface Team {
  id: number
  color: 'Blue' | 'Red' | 'Green' | 'Yellow'
  score: number
}

interface FieldView {
  index: number
  word: string
  assignment?: Assignment
  revealed: boolean
  guessed: boolean
}

interface SharedOnlineCounts {
  players: number
  game_masters: number
}

interface GameView {
  game_id: number
  board: {
    width: number
    height: number
    cards_per_team: number
    hardcore: boolean
  }
  teams: Team[]
  online_counts: {
    team_id: number
    players: number
    game_masters: number
  }[]
  shared_online_counts: SharedOnlineCounts
  turn_order: number[]
  next_team: number | null
  current_turn: {
    team_id: number
    clue: string
    word_count: number
    guesses_remaining: number
  } | null
  fields: FieldView[]
  phase:
    | 'Lobby'
    | { InProgress: { active_team: number } }
    | { Finished: { winners: number[]; losing_team: number | null } }
}

type ServerMessage =
  | { type: 'InitGameResponse'; payload: { game_id: number } }
  | {
      type: 'InitParticipantResponse'
      payload: { game_id: number; part: Participant; team_id: number | null; view: GameView }
    }
  | { type: 'SubmitClueResponse'; payload: { view: GameView } }
  | { type: 'SubmitGuessResponse'; payload: { outcome: GuessOutcome; view: GameView } }
  | { type: 'SkipTurnResponse'; payload: { view: GameView } }
  | { type: 'GetGameViewResponse'; payload: { view: GameView } }
  | { type: 'GameViewPush'; payload: { view: GameView } }
  | { type: 'ErrorResponse'; payload: { text: string } }

interface Session {
  gameId: number
  teamId: number | null
  role: Participant
}

interface ConfettiPiece {
  id: number
  x: number
  y: number
  dx: number
  dy: number
  fall: number
  rot: number
  delay: number
  size: number
  color: string
  shape: SymbolShape
}

const teamColors: Record<Team['color'], string> = {
  Blue: '#3569d4',
  Red: '#d94a3d',
  Green: '#2f9c78',
  Yellow: '#d09222',
}

const teamNames: Record<Team['color'], string> = {
  Blue: 'Blau',
  Red: 'Rot',
  Green: 'Grün',
  Yellow: 'Gelb',
}

const teamSymbols: Record<
  Team['color'],
  { Icon: typeof Diamond; shape: SymbolShape; color: string }
> = {
  Blue: { Icon: Diamond, shape: 'diamond', color: '#244a8f' },
  Red: { Icon: Triangle, shape: 'triangle', color: '#963128' },
  Green: { Icon: Circle, shape: 'circle', color: '#146550' },
  Yellow: { Icon: Square, shape: 'square', color: '#846018' },
}

function teamName(color: Team['color']) {
  return `Team ${teamNames[color]}`
}

function App() {
  const socketRef = useRef<WebSocket | null>(null)
  const boardRef = useRef<HTMLDivElement | null>(null)
  const viewRef = useRef<GameView | null>(null)
  const celebratedFinishRef = useRef<string | null>(null)
  const copyTimerRef = useRef<number | null>(null)
  const pendingActionRef = useRef<Exclude<ErrorLocation, 'connection'>>('join')
  const [connection, setConnection] = useState<'connecting' | 'connected' | 'disconnected'>(
    'connecting',
  )
  const [view, setView] = useState<GameView | null>(null)
  const [session, setSession] = useState<Session | null>(null)
  const [error, setError] = useState('')
  const [errorLocation, setErrorLocation] = useState<ErrorLocation>('connection')
  const [notice, setNotice] = useState('')
  const [busy, setBusy] = useState(false)
  const [gameId, setGameId] = useState('')
  const [role, setRole] = useState<Participant>('Player')
  const [teamId, setTeamId] = useState<number | null>(null)
  const [teamCount, setTeamCount] = useState(2)
  const [width, setWidth] = useState(5)
  const [height, setHeight] = useState(5)
  const [cardsPerTeam, setCardsPerTeam] = useState(8)
  const [hardcore, setHardcore] = useState(false)
  const [clue, setClue] = useState('')
  const [wordCount, setWordCount] = useState('2')
  const [copied, setCopied] = useState(false)
  const [confetti, setConfetti] = useState<ConfettiPiece[]>([])
  const finishedPhase =
    view && view.phase !== 'Lobby' && 'Finished' in view.phase ? view.phase.Finished : null
  const finishKey =
    view && finishedPhase ? `${view.game_id}:${finishedPhase.winners.join(',')}` : ''
  const setupIsValid =
    teamCount * cardsPerTeam + Math.floor(teamCount / 2) + 1 <= width * height

  const sendMessage = useCallback((message: object) => {
    const socket = socketRef.current
    if (!socket || socket.readyState !== WebSocket.OPEN) {
      setError('Keine Verbindung zum Spielserver. Bitte Seite neu laden.')
      setErrorLocation(pendingActionRef.current)
      return false
    }
    setError('')
    socket.send(JSON.stringify(message))
    return true
  }, [])

  useEffect(() => {
    let socket: WebSocket | null = null
    const connectTimer = window.setTimeout(() => {
      const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:'
      socket = new WebSocket(`${protocol}//${window.location.host}/ws`)
      socketRef.current = socket

      socket.addEventListener('open', () => {
        setConnection('connected')
        setError('')
      })
      socket.addEventListener('close', () => setConnection('disconnected'))
      socket.addEventListener('error', () => {
        setConnection('disconnected')
        setError('Verbindung zum Spielserver fehlgeschlagen.')
        setErrorLocation('connection')
      })
      socket.addEventListener('message', (event: MessageEvent<string>) => {
        let message: ServerMessage
        try {
          message = JSON.parse(event.data) as ServerMessage
        } catch {
          setError('Der Server hat eine ungültige Antwort gesendet.')
          setErrorLocation(pendingActionRef.current)
          setBusy(false)
          return
        }

        switch (message.type) {
          case 'InitGameResponse':
            setGameId(String(message.payload.game_id))
            setRole('GameMaster')
            setTeamId(null)
            setNotice(`Spiel #${message.payload.game_id} ist bereit. Du bist die teamübergreifende Spielleitung.`)
            pendingActionRef.current = 'join'
            sendMessage({
              type: 'InitParticipantRequest',
              payload: {
                part: 'GameMaster',
                game_id: message.payload.game_id,
                team_id: null,
              },
            })
            break
          case 'InitParticipantResponse':
            setView(message.payload.view)
            setSession({
              gameId: message.payload.game_id,
              teamId: message.payload.team_id,
              role: message.payload.part,
            })
            setNotice('')
            pendingActionRef.current = 'game'
            setBusy(false)
            break
          case 'SubmitClueResponse':
          case 'GetGameViewResponse':
            setView(message.payload.view)
            setBusy(false)
            break
          case 'GameViewPush':
            setView(message.payload.view)
            break
          case 'SubmitGuessResponse':
          case 'SkipTurnResponse':
            setView(message.payload.view)
            setBusy(false)
            break
          case 'ErrorResponse':
            setError(message.payload.text)
            setErrorLocation(pendingActionRef.current)
            setBusy(false)
            break
        }
      })
    }, 0)

    return () => {
      window.clearTimeout(connectTimer)
      socket?.close()
      if (socketRef.current === socket) socketRef.current = null
    }
  }, [sendMessage])

  useEffect(() => {
    if (!session || connection !== 'connected') return
    const poll = window.setInterval(() => {
      if (busy) return
      pendingActionRef.current = 'game'
      sendMessage({
        type: 'GetGameViewRequest',
        payload: { game_id: session.gameId },
      })
    }, 10000)
    return () => window.clearInterval(poll)
  }, [busy, connection, sendMessage, session])

  useEffect(
    () => () => {
      if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current)
    },
    [],
  )

  useEffect(() => {
    viewRef.current = view
  }, [view])

  useEffect(() => {
    const currentView = viewRef.current
    const finished =
      currentView && currentView.phase !== 'Lobby' && 'Finished' in currentView.phase
        ? currentView.phase.Finished
        : null
    if (!finishKey || !currentView || !finished) {
      setConfetti([])
      celebratedFinishRef.current = null
      return
    }
    if (celebratedFinishRef.current === finishKey) return
    celebratedFinishRef.current = finishKey

    const board = boardRef.current
    if (!board) return
    const cards = new Map(
      Array.from(board.querySelectorAll<HTMLElement>('[data-field-index]')).map((element) => [
        Number(element.dataset.fieldIndex),
        element,
      ]),
    )
    const winnerIds = new Set(finished.winners)
    const boardBottom = Math.max(
      board.offsetHeight + 24,
      window.innerHeight - board.getBoundingClientRect().top + 24,
    )
    const pieces: ConfettiPiece[] = []
    let pieceId = 0
    for (const field of currentView.fields) {
      if (
        !field.assignment ||
        typeof field.assignment !== 'object' ||
        !('Team' in field.assignment) ||
        !winnerIds.has(field.assignment.Team)
      ) {
        continue
      }
      const teamId = field.assignment.Team
      const card = cards.get(field.index)
      const team = currentView.teams.find((item) => item.id === teamId)
      if (!card || !team) continue
      for (let index = 0; index < 7; index += 1) {
        const angle = -Math.PI / 2 + (Math.random() - 0.5) * 1.6
        const distance = 90 + Math.random() * 150
        pieces.push({
          id: pieceId++,
          x: card.offsetLeft + card.offsetWidth / 2,
          y: card.offsetTop + card.offsetHeight / 2,
          dx: Math.cos(angle) * distance,
          dy: Math.sin(angle) * distance,
          fall: boardBottom,
          rot: (Math.random() - 0.5) * 720,
          delay: Math.random() * 260,
          size: 7 + Math.random() * 5,
          color: teamSymbols[team.color].color,
          shape: teamSymbols[team.color].shape,
        })
      }
    }
    setConfetti(pieces)
    const timer = window.setTimeout(() => setConfetti([]), 3300)
    return () => window.clearTimeout(timer)
  }, [finishKey])

  function createGame(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    pendingActionRef.current = 'create'
    setBusy(true)
    setNotice('')
    sendMessage({
      type: 'InitGameRequest',
      payload: {
        team_count: teamCount,
        width,
        height,
        cards_per_team: cardsPerTeam,
        hardcore,
      },
    })
  }

  function joinGame(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (!/^[0-9]{9}$/.test(gameId)) {
      setError('Bitte gib einen 9-stelligen Spielcode ein.')
      setErrorLocation('join')
      return
    }
    const parsedGameId = Number(gameId)
    pendingActionRef.current = 'join'
    setBusy(true)
    setNotice('')
    sendMessage({
      type: 'InitParticipantRequest',
      payload: { part: role, game_id: parsedGameId, team_id: teamId },
    })
  }

  function submitClue(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    if (!session) return
    const parsedWordCount = Number(wordCount)
    if (!Number.isInteger(parsedWordCount) || parsedWordCount < 1 || parsedWordCount > 99) return
    pendingActionRef.current = 'game'
    setBusy(true)
    sendMessage({
      type: 'SubmitClueRequest',
      payload: {
        game_id: session.gameId,
        clue,
        word_count: parsedWordCount,
      },
    })
    setClue('')
  }

  function submitGuess(fieldIndex: number) {
    if (!session || busy) return
    pendingActionRef.current = 'game'
    setBusy(true)
    sendMessage({
      type: 'SubmitGuessRequest',
      payload: { game_id: session.gameId, field_index: fieldIndex },
    })
  }

  function skipTurn() {
    if (!session || busy) return
    pendingActionRef.current = 'game'
    setBusy(true)
    sendMessage({
      type: 'SkipTurnRequest',
      payload: { game_id: session.gameId },
    })
  }

  async function copyGameId() {
    if (!view) return
    const text = String(view.game_id)
    let copiedText = false
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(text)
        copiedText = true
      }
    } catch {
      copiedText = false
    }
    if (!copiedText) {
      const input = document.createElement('textarea')
      input.value = text
      input.setAttribute('readonly', '')
      input.style.position = 'fixed'
      input.style.opacity = '0'
      document.body.appendChild(input)
      input.select()
      input.setSelectionRange(0, text.length)
      try {
        copiedText = document.execCommand('copy')
      } catch {
        copiedText = false
      }
      document.body.removeChild(input)
    }
    if (!copiedText) {
      setError('Spielnummer konnte nicht kopiert werden.')
      setErrorLocation('game')
      return
    }
    setError('')
    setCopied(true)
    if (copyTimerRef.current !== null) window.clearTimeout(copyTimerRef.current)
    copyTimerRef.current = window.setTimeout(() => setCopied(false), 1600)
  }

  if (!view || !session) {
    return (
      <main className="app-shell">
        <Header connection={connection} />
        <section className="welcome-layout">
          <div className="welcome-copy">
            <div className="eyebrow"><Sparkles size={15} /> DAS WORTSPIEL FÜR DEIN TEAM</div>
            <h1>
              Ein Wort.
              <br />
              <span>Ein genialer</span>
              <br />
              Hinweis.
            </h1>
            <p className="welcome-description">
              Finde die Wörter deines Teams. Denk um die Ecke, lies zwischen den
              Zeilen — und pass auf den Assassinen auf.
            </p>
            <div className="welcome-points">
              <span><Users size={16} /> 2–4 Teams</span>
              <span><Eye size={16} /> Geheime Rollen</span>
              <span><Lightbulb size={16} /> Gute Hinweise</span>
            </div>
            <div className="scribble" aria-hidden="true">
              <ArrowDownRight size={35} />
              <span>Bereit für eine Runde?</span>
            </div>
          </div>

          <div className="setup-card">
            <div className="connection-line">
              <span className={`connection-dot connection-dot--${connection}`} />
              {connection === 'connected'
                ? 'Mit dem Spielserver verbunden'
                : connection === 'connecting'
                  ? 'Verbinde mit dem Spielserver …'
                  : 'Spielserver nicht erreichbar'}
            </div>

            <div className="setup-heading">
              <div>
                <span className="section-kicker">LOS GEHT’S</span>
                <h2>Dein Spiel, deine Runde.</h2>
              </div>
              <div className="card-mark"><span /><span /><span /></div>
            </div>

            {notice && <div className="notice-banner"><Check size={17} />{notice}</div>}
            {error && errorLocation === 'connection' && <div className="error-banner" role="alert">{error}</div>}

            <form className="setup-form" onSubmit={createGame}>
              <div className="form-section-title">
                <span className="step-number">01</span>
                <div>
                  <strong>Neues Spiel erstellen</strong>
                  <small>Stelle dein Spielfeld zusammen</small>
                </div>
              </div>

              <div className="field-grid field-grid--three">
                <label>
                  <span>Teams</span>
                  <select value={teamCount} onChange={(event) => setTeamCount(Number(event.target.value))}>
                    {[2, 3, 4].map((count) => <option key={count} value={count}>{count} Teams</option>)}
                  </select>
                </label>
                <label>
                  <span>Breite</span>
                  <select value={width} onChange={(event) => setWidth(Number(event.target.value))}>
                    {[5, 6, 7].map((size) => <option key={size} value={size}>{size} Felder</option>)}
                  </select>
                </label>
                <label>
                  <span>Höhe</span>
                  <select value={height} onChange={(event) => setHeight(Number(event.target.value))}>
                    {[5, 6, 7].map((size) => <option key={size} value={size}>{size} Felder</option>)}
                  </select>
                </label>
              </div>

              <label className="range-label">
                <span>Karten pro Team <b>{cardsPerTeam}</b></span>
                <input
                  type="range"
                  min="6"
                  max="12"
                  value={cardsPerTeam}
                  onChange={(event) => setCardsPerTeam(Number(event.target.value))}
                />
                <span className="range-hint"><span>6 Karten</span><span>12 Karten</span></span>
              </label>

              <label className="toggle-row">
                <span className="toggle-icon"><Shield size={17} /></span>
                <span className="toggle-copy">
                  <strong>Hardcore-Modus</strong>
                  <small>Alle neutralen Felder werden zu Assassinen.</small>
                </span>
                <input
                  type="checkbox"
                  checked={hardcore}
                  onChange={(event) => setHardcore(event.target.checked)}
                />
              </label>

              {!setupIsValid && (
                <p className="setup-warning" role="status">
                  Für diese Team- und Kartenzahl ist das Spielfeld zu klein.
                </p>
              )}
              {error && errorLocation === 'create' && <div className="error-banner" role="alert">{error}</div>}
              <button className="primary-button" type="submit" disabled={busy || connection !== 'connected' || !setupIsValid}>
                {busy ? 'Einen Moment …' : 'Spiel erstellen'}
                <ArrowRight size={18} />
              </button>
            </form>

            <div className="form-divider"><span>ODER MIT CODE BEITRETEN</span></div>

            <form className="join-form" onSubmit={joinGame}>
              <div className="form-section-title">
                <span className="step-number step-number--muted">02</span>
                <div>
                  <strong>Spiel beitreten</strong>
                  <small>Du hast schon eine Spielnummer?</small>
                </div>
              </div>
              <div className="join-fields">
                <label className="game-code-field">
                  <span>Spielnummer</span>
                  <input
                    inputMode="numeric"
                    placeholder="z. B. 123456789"
                    value={gameId}
                    onChange={(event) => setGameId(event.target.value)}
                    minLength={9}
                    maxLength={9}
                    pattern="[0-9]{9}"
                    required
                  />
                </label>
                <label>
                  <span>Dein Team</span>
                  <select
                    value={teamId === null ? '-' : String(teamId)}
                    onChange={(event) =>
                      setTeamId(event.target.value === '-' ? null : Number(event.target.value))
                    }
                  >
                    <option value="-">- Alle Teams (gemeinsames Gerät)</option>
                    {(['Blue', 'Red', 'Green', 'Yellow'] as const).map((color, id) => (
                      <option key={color} value={id}>{teamName(color)}</option>
                    ))}
                  </select>
                </label>
              </div>
              <label className="role-select">
                <span>Ich bin …</span>
                <select value={role} onChange={(event) => setRole(event.target.value as Participant)}>
                  <option value="Player">Spieler:in</option>
                  <option value="GameMaster">Spielleitung</option>
                </select>
              </label>
              <button className="primary-button" type="submit" disabled={busy || connection !== 'connected'}>
                Beitreten <ArrowRight size={17} />
              </button>
              {error && errorLocation === 'join' && <div className="error-banner" role="alert">{error}</div>}
            </form>
            <p className="privacy-note">Dein Team sieht nur aufgedeckte Karten. Versprochen.</p>
          </div>
        </section>
        <footer className="page-footer">
          <span>WORDSPIES <span className="footer-dot">•</span> GUTE WÖRTER, GUTE LEUTE</span>
          <span>Made for curious minds.</span>
        </footer>
        <VersionBadge />
      </main>
    )
  }

  const myTeam = view.teams.find((team) => team.id === session.teamId)
  const activeTeamId = view.current_turn?.team_id ?? view.next_team
  const activeTeam = view.teams.find((team) => team.id === activeTeamId)
  const isGameMaster = session.role === 'GameMaster'
  const isMyTurn =
    !isGameMaster &&
    view.current_turn !== null &&
    (session.teamId === null || view.current_turn.team_id === session.teamId)
  const canGiveClue =
    isGameMaster &&
    view.current_turn === null &&
    (session.teamId === null || view.next_team === session.teamId)
  const finished =
    view.phase !== 'Lobby' && 'Finished' in view.phase ? view.phase.Finished : null
  const isFinished = finished !== null
  const losingTeam =
    finished?.losing_team == null
      ? undefined
      : view.teams.find((team) => team.id === finished.losing_team)
  const winners = finished?.winners
    .map((winnerId) => view.teams.find((team) => team.id === winnerId))
    .filter((team): team is Team => team !== undefined)
  const boardBorder = activeTeam
    ? teamColors[activeTeam.color]
    : winners && winners.length > 0
      ? teamColors[winners[0].color]
      : '#d1dfdd'

  return (
    <main className="app-shell game-shell">
      <Header connection={connection} />

      <section className="game-layout">
        <div className="board-panel">
          <div className="board-topline">
            <div className="board-caption">
              <span className="board-caption-icon"><Eye size={16} /></span>
              <span>
                <strong>{isGameMaster ? 'Geheimer Schlüssel' : 'Das Spielfeld'}</strong>
                <small>{view.board.width} × {view.board.height} Karten</small>
              </span>
            </div>
            {isGameMaster ? (
              <span className="role-badge role-badge--master"><Crown size={13} /> SPIELLEITUNG</span>
            ) : (
              <span className="role-badge role-badge--player"><Users size={13} /> {myTeam ? teamName(myTeam.color).toUpperCase() : 'ALLE TEAMS'}</span>
            )}
          </div>

          <div
            ref={boardRef}
            className={`board-grid ${busy ? 'board-grid--busy' : ''}`}
            style={{
              gridTemplateColumns: `repeat(${view.board.width}, minmax(0, 1fr))`,
              borderColor: boardBorder,
            }}
          >
            {view.fields.map((field) => {
              const assignedTeamId =
                field.assignment &&
                typeof field.assignment === 'object' &&
                'Team' in field.assignment
                  ? field.assignment.Team
                  : null
              const team = assignedTeamId === null
                ? undefined
                : view.teams.find((item) => item.id === assignedTeamId)
              const revealRole = field.revealed || isGameMaster
              const cardClass = field.assignment === 'Assassin'
                ? 'assassin'
                : field.assignment === 'Neutral'
                  ? 'neutral'
                  : team
                    ? team.color.toLowerCase()
                    : 'hidden'
              const symbol = team ? teamSymbols[team.color] : null
              const TeamSymbol = symbol?.Icon ?? null
              const canClick = isMyTurn && !field.revealed && !busy
              const endRevealed = isFinished && !field.guessed
              return (
                <button
                  className={`board-card board-card--${cardClass} ${field.revealed ? 'board-card--revealed' : ''} ${endRevealed ? 'board-card--end-revealed' : ''} ${isGameMaster && field.revealed && !isFinished ? 'board-card--master-guessed' : ''} ${canClick ? 'board-card--clickable' : ''}`}
                  key={field.index}
                  data-field-index={field.index}
                  type="button"
                  onClick={() => submitGuess(field.index)}
                  disabled={!canClick}
                  aria-label={`${field.word}${field.revealed ? ', aufgedeckt' : ''}`}
                >
                  {revealRole && !endRevealed && (
                    <span
                      className={`card-symbol card-symbol--${cardClass}`}
                      style={symbol ? { color: symbol.color } : undefined}
                    >
                      {cardClass === 'assassin' ? (
                        <Flag size={14} />
                      ) : cardClass === 'neutral' ? (
                        '—'
                      ) : TeamSymbol ? (
                        <TeamSymbol size={13} strokeWidth={2.6} />
                      ) : null}
                    </span>
                  )}
                  <span>{field.word}</span>
                </button>
              )
            })}
            {confetti.length > 0 && (
              <div className="confetti-layer" aria-hidden="true">
                {confetti.map((piece) => (
                  <span
                    key={piece.id}
                    className={`confetti-piece confetti-piece--${piece.shape}`}
                    style={
                      {
                        left: piece.x,
                        top: piece.y,
                        width: piece.size,
                        height: piece.size,
                        backgroundColor: piece.color,
                        '--dx': `${piece.dx}px`,
                        '--dy': `${piece.dy}px`,
                        '--dx-end': `${piece.dx * 1.4}px`,
                        '--dy-end': `${piece.fall - piece.y}px`,
                        '--rot': `${piece.rot}deg`,
                        '--rot-mid': `${piece.rot * 0.7}deg`,
                        '--delay': `${piece.delay}ms`,
                      } as CSSProperties
                    }
                  />
                ))}
              </div>
            )}
          </div>
        </div>

        <aside className="game-sidebar">
          <div className="room-pill">
            <span>SPIELNUMMER</span>
            <strong>#{view.game_id}</strong>
            <button type="button" onClick={copyGameId} aria-label="Spielnummer kopieren">
              {copied ? <Check size={16} /> : <Clipboard size={16} />}
            </button>
          </div>
          {error && errorLocation === 'game' && (
            <p className="room-copy-error" role="alert">{error}</p>
          )}

          <section className="sidebar-card turn-card">
            <div className="sidebar-card-head">
              <span className="section-kicker">ZUGSTATUS</span>
              {isFinished ? <span className="status-tag status-tag--finished">BEENDET</span> : <span className="status-tag"><span /> LIVE</span>}
            </div>
            {isFinished ? (
              <div className="finished-state">
                <div className="finished-icon"><Flag size={21} /></div>
                <h2>
                  {finished && finished.losing_team !== null
                    ? 'Runde vorbei.'
                    : winners && winners.length > 0
                      ? `${winners.map((team) => teamName(team.color)).join(' · ')} gewinnt!`
                      : 'Ein Team gewinnt!'}
                </h2>
                <p>
                  {finished && finished.losing_team !== null
                    ? `${losingTeam ? teamName(losingTeam.color) : 'Ein Team'} hat den Assassinen erwischt.`
                    : winners && winners.length === 1
                      ? `Alle Karten von ${teamName(winners[0].color)} wurden aufgedeckt.`
                      : 'Alle Karten des Teams wurden aufgedeckt.'}
                </p>
                {winners && winners.length > 1 && <strong className="winner-list">Sieg: {winners.map((team) => teamName(team.color)).join(' · ')}</strong>}
              </div>
            ) : (
              <>
                <div className="active-team-row">
                  <span className="team-swatch" style={{ backgroundColor: activeTeam ? teamColors[activeTeam.color] : '#b5b6b2' }} />
                  <div>
                    <small>{view.current_turn ? 'JETZT AM RATEN' : 'ALS NÄCHSTES'}</small>
                    <strong>{activeTeam ? teamName(activeTeam.color) : 'Wartet auf Zug'}</strong>
                  </div>
                  <ArrowRight size={19} />
                </div>
                {view.current_turn ? (
                  <div className="clue-display">
                    <span>DER HINWEIS</span>
                    <strong>„{view.current_turn.clue}“</strong>
                    <div
                      className="guess-count"
                      role="group"
                      aria-label={`${view.current_turn.word_count} plus 1 Rateversuche erlaubt, ${view.current_turn.guesses_remaining} übrig`}
                    >
                      <div className="guess-count__group">
                        <strong className="guess-count__allowed">{view.current_turn.word_count}+1</strong>
                        <small>ERLAUBT</small>
                      </div>
                      <span className="guess-count__divider" aria-hidden="true" />
                      <div className="guess-count__group">
                        <span className="guess-count__remaining">{view.current_turn.guesses_remaining}</span>
                        <small>ÜBRIG</small>
                      </div>
                    </div>
                  </div>
                ) : (
                  <p className="turn-hint">
                    {isGameMaster && canGiveClue
                      ? session.teamId === null
                        ? `${activeTeam ? teamName(activeTeam.color) : 'Das nächste Team'} ist dran. Gib einen cleveren Hinweis!`
                        : 'Dein Team ist dran. Gib einen cleveren Hinweis!'
                      : `${activeTeam ? teamName(activeTeam.color) : 'Das nächste Team'} wartet auf einen Hinweis.`}
                  </p>
                )}
              </>
            )}
          </section>

          <section className="sidebar-card teams-card">
            <div className="sidebar-title-row">
              <div><span className="section-kicker">AM TISCH</span><h2>Die Teams</h2></div>
              <span className="people-emoji" aria-hidden="true">👥</span>
            </div>
            <div className="team-list">
              {view.teams.map((team) => {
                const counts = view.online_counts?.find((item) => item.team_id === team.id)
                const playersOnline = counts?.players ?? 0
                const gameMastersOnline = counts?.game_masters ?? 0
                return (
                  <div className={`team-row ${team.id === activeTeamId && !isFinished ? 'team-row--active' : ''}`} key={team.id}>
                    <span className="team-swatch" style={{ backgroundColor: teamColors[team.color] }} />
                    <span className="team-name">
                      {teamName(team.color)}
                      {session.teamId !== null && (
                        <small>{team.id === session.teamId ? 'Dein Team' : 'Gegnerteam'}</small>
                      )}
                    </span>
                    {team.id === activeTeamId && !isFinished && <span className="playing-label">AM ZUG</span>}
                    <strong className="team-score" title="Aufgedeckte Karten dieses Teams">{team.score}</strong>
                    <span
                      className="online-count"
                      aria-label={`${gameMastersOnline} Spielleitung und ${playersOnline} Spieler online`}
                      title={`${gameMastersOnline} Spielleitung | ${playersOnline} Spieler`}
                    >
                      {gameMastersOnline}|{playersOnline}
                    </span>
                  </div>
                )
              })}
              <div className="team-row team-row--shared">
                <span className="team-swatch team-swatch--shared" />
                <span className="team-name">
                  Gemeinsames Gerät
                  <small>Alle Teams</small>
                </span>
                <span
                  className="online-count"
                  aria-label={`${view.shared_online_counts.game_masters} teamübergreifende Spielleitung und ${view.shared_online_counts.players} teamübergreifende Spieler online`}
                  title={`${view.shared_online_counts.game_masters} Spielleitung | ${view.shared_online_counts.players} Spieler`}
                >
                  {view.shared_online_counts.game_masters}|{view.shared_online_counts.players}
                </span>
              </div>
            </div>
          </section>

          {isGameMaster ? (
            <section className="sidebar-card action-card">
              <div className="action-heading">
                <span className="action-icon"><Lightbulb size={18} /></span>
                <div><span className="section-kicker">DEIN EINSATZ</span><h2>Hinweis geben</h2></div>
              </div>
              <form className="clue-form" onSubmit={submitClue}>
                <label>
                  <span>Dein Wort</span>
                  <input
                    value={clue}
                    onChange={(event) => setClue(event.target.value)}
                    placeholder="z. B. Wald"
                    maxLength={40}
                    required
                    disabled={!canGiveClue || busy || isFinished}
                  />
                </label>
                <label>
                  <span>Anzahl Wörter</span>
                  <input
                    type="number"
                    inputMode="numeric"
                    min="1"
                    max="99"
                    value={wordCount}
                    onChange={(event) => setWordCount(event.target.value)}
                    required
                    disabled={!canGiveClue || busy || isFinished}
                  />
                </label>
                <button className="primary-button" type="submit" disabled={!canGiveClue || busy || !clue.trim() || isFinished}>
                  Hinweis senden <ArrowRight size={17} />
                </button>
              </form>
              <p className="action-footnote">Die Zahl gibt euch einen zusätzlichen Rateversuch.</p>
            </section>
          ) : (
            <section className="sidebar-card action-card player-action">
              <div className="action-heading">
                <span className="action-icon"><Eye size={18} /></span>
                <div><span className="section-kicker">DEIN ZUG</span><h2>Gut überlegen.</h2></div>
              </div>
              <p>
                {isMyTurn
                  ? 'Wählt eine Karte aus eurem Hinweis — oder beendet euren Zug, wenn ihr genug geraten habt.'
                  : 'Wenn euer Team dran ist, tippt ihr auf die Karte, die zum Hinweis passt.'}
              </p>
              <button className="secondary-button skip-button" type="button" onClick={skipTurn} disabled={!isMyTurn || busy || isFinished}>
                <ArrowRight size={17} /> Weiter
              </button>
              <p className="action-footnote">Weiter beendet euren Zug, ohne eine Karte aufzudecken.</p>
            </section>
          )}
        </aside>
      </section>
      <footer className="page-footer game-footer">
        <span>SPIEL #{view.game_id} <span className="footer-dot">•</span> {myTeam ? teamName(myTeam.color).toUpperCase() : 'ALLE TEAMS'} {isGameMaster ? '· SPIELLEITUNG' : '· SPIELER:IN'}</span>
        <button type="button" className="refresh-button" onClick={() => sendMessage({ type: 'GetGameViewRequest', payload: { game_id: session.gameId } })}>
          <RotateCw size={13} /> Aktualisieren
        </button>
      </footer>
      <VersionBadge />
    </main>
  )
}

function VersionBadge() {
  return (
    <span className="app-version" aria-label={`Version ${__APP_VERSION__}`}>
      v{__APP_VERSION__}
    </span>
  )
}

function Header({ connection }: { connection: 'connecting' | 'connected' | 'disconnected' }) {
  return (
    <header className="site-header">
      <a className="brand" href="/" aria-label="WordSpies Startseite">
        <span className="brand-icon"><span /><span /><span /></span>
        <span className="brand-word">Word<span>Spies</span><small>WORD PARTY</small></span>
      </a>
      <div className="header-right">
        <span className={`connection-status connection-status--${connection}`}>
          {connection === 'connected' ? <Wifi size={15} /> : <WifiOff size={15} />}
          {connection === 'connected' ? 'VERBUNDEN' : connection === 'connecting' ? 'VERBINDET' : 'OFFLINE'}
        </span>
      </div>
    </header>
  )
}

export default App
