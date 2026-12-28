import { cleanup, fireEvent, render, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import App from './App'

class FakeWebSocket {
  static OPEN = 1
  readyState = 1
  private listeners: Record<string, ((event: { data: string }) => void)[]> = {}

  constructor() {
    sockets.push(this)
  }

  addEventListener(type: string, listener: (event: { data: string }) => void) {
    ;(this.listeners[type] ??= []).push(listener)
  }

  emit(type: string) {
    for (const listener of this.listeners[type] ?? []) listener({ data: '' })
  }

  emitMessage(message: object) {
    for (const listener of this.listeners['message'] ?? []) {
      listener({ data: JSON.stringify(message) })
    }
  }

  send() {}
  close() {
    this.readyState = 3
  }
}

let sockets: FakeWebSocket[] = []

beforeEach(() => {
  sockets = []
  vi.stubGlobal('WebSocket', FakeWebSocket)
})

afterEach(() => {
  cleanup()
  vi.unstubAllGlobals()
  Object.defineProperty(navigator, 'clipboard', { value: undefined, configurable: true })
  document.execCommand = undefined as unknown as typeof document.execCommand
})

it('shoots confetti in the winner color from the winning cards when the game finishes', async () => {
  const { container } = render(<App />)
  await waitFor(() => expect(sockets).toHaveLength(1))
  sockets[0].emit('open')

  sockets[0].emitMessage({
    type: 'InitParticipantResponse',
    payload: {
      game_id: 123456789,
      part: 'Player',
      team_id: null,
      view: {
        game_id: 123456789,
        board: { width: 2, height: 3, cards_per_team: 2, hardcore: false },
        teams: [
          { id: 0, color: 'Blue', score: 2 },
          { id: 1, color: 'Red', score: 0 },
        ],
        online_counts: [],
        shared_online_counts: { players: 1, game_masters: 1 },
        turn_order: [0, 1],
        next_team: null,
        current_turn: null,
        fields: [
          { index: 0, word: 'Stern', assignment: { Team: 0 }, revealed: true, guessed: true },
          { index: 1, word: 'Mond', assignment: { Team: 1 }, revealed: true, guessed: true },
          { index: 2, word: 'Nacht', assignment: 'Neutral', revealed: true, guessed: false },
          { index: 3, word: 'Dolch', assignment: 'Assassin', revealed: true, guessed: false },
          { index: 4, word: 'Sonne', assignment: { Team: 0 }, revealed: true, guessed: true },
          { index: 5, word: 'Licht', assignment: { Team: 1 }, revealed: true, guessed: false },
        ],
        phase: { Finished: { winners: [0], losing_team: 1 } },
      },
    },
  })

  await waitFor(() => expect(container.querySelectorAll('.confetti-piece')).toHaveLength(14))
  const pieces = Array.from(container.querySelectorAll<HTMLElement>('.confetti-piece'))
  for (const piece of pieces) {
    expect(piece.classList.contains('confetti-piece--diamond')).toBe(true)
    expect(piece.style.backgroundColor).toBe('rgb(36, 74, 143)')
    const startY = Number.parseFloat(piece.style.top)
    const fallDistance = Number.parseFloat(piece.style.getPropertyValue('--dy-end'))
    expect(startY + fallDistance).toBeGreaterThan(window.innerHeight)
  }
})

it('does not render banners above the game pane on backend errors or guess outcomes', async () => {
  const { container } = render(<App />)
  await waitFor(() => expect(sockets).toHaveLength(1))
  sockets[0].emit('open')

  const view = {
    game_id: 123456789,
    board: { width: 2, height: 2, cards_per_team: 1, hardcore: false },
    teams: [
      { id: 0, color: 'Blue', score: 0 },
      { id: 1, color: 'Red', score: 0 },
    ],
    online_counts: [],
    shared_online_counts: { players: 1, game_masters: 1 },
    turn_order: [0, 1],
    next_team: 0,
    current_turn: null,
    fields: [
      { index: 0, word: 'Stern', revealed: false, guessed: false },
      { index: 1, word: 'Mond', revealed: false, guessed: false },
      { index: 2, word: 'Nacht', revealed: false, guessed: false },
      { index: 3, word: 'Dolch', revealed: false, guessed: false },
    ],
    phase: { InProgress: { active_team: 0 } },
  }

  sockets[0].emitMessage({
    type: 'InitParticipantResponse',
    payload: { game_id: 123456789, part: 'Player', team_id: null, view },
  })
  await waitFor(() => expect(container.querySelector('.board-grid')).not.toBeNull())

  sockets[0].emitMessage({
    type: 'ErrorResponse',
    payload: { text: 'join a game before requesting its view' },
  })
  sockets[0].emitMessage({
    type: 'SubmitGuessResponse',
    payload: { outcome: 'Incorrect', view },
  })

  expect(container.querySelector('.error-banner')).toBeNull()
  expect(container.querySelector('.outcome-banner')).toBeNull()
  expect(container.querySelector('.game-layout')?.firstElementChild?.className).toContain('board-panel')
})

it('names the winning team when an opponent finishes its cards', async () => {
  const { container } = render(<App />)
  await waitFor(() => expect(sockets).toHaveLength(1))
  sockets[0].emit('open')

  sockets[0].emitMessage({
    type: 'InitParticipantResponse',
    payload: {
      game_id: 123456789,
      part: 'Player',
      team_id: 0,
      view: {
        game_id: 123456789,
        board: { width: 2, height: 2, cards_per_team: 1, hardcore: false },
        teams: [
          { id: 0, color: 'Blue', score: 0 },
          { id: 1, color: 'Red', score: 1 },
        ],
        online_counts: [],
        shared_online_counts: { players: 1, game_masters: 1 },
        turn_order: [0, 1],
        next_team: null,
        current_turn: null,
        fields: [
          { index: 0, word: 'Stern', assignment: { Team: 0 }, revealed: true, guessed: false },
          { index: 1, word: 'Mond', assignment: { Team: 1 }, revealed: true, guessed: true },
          { index: 2, word: 'Nacht', assignment: 'Neutral', revealed: true, guessed: false },
          { index: 3, word: 'Dolch', assignment: 'Assassin', revealed: true, guessed: false },
        ],
        phase: { Finished: { winners: [1], losing_team: null } },
      },
    },
  })

  await waitFor(() => expect(container.textContent).toContain('Team Rot gewinnt!'))
  expect(container.textContent).toContain('Alle Karten von Team Rot wurden aufgedeckt.')

  const cards = Array.from(container.querySelectorAll<HTMLElement>('.board-card'))
  expect(cards.filter((card) => card.classList.contains('board-card--end-revealed'))).toHaveLength(3)
  expect(cards[1].querySelector('.card-symbol')).not.toBeNull()
  for (const index of [0, 2, 3]) {
    expect(cards[index].querySelector('.card-symbol')).toBeNull()
  }
})

it('updates the board immediately on a GameViewPush', async () => {
  const { container } = render(<App />)
  await waitFor(() => expect(sockets).toHaveLength(1))
  sockets[0].emit('open')

  const baseView = {
    game_id: 123456789,
    board: { width: 2, height: 2, cards_per_team: 1, hardcore: false },
    teams: [
      { id: 0, color: 'Blue', score: 0 },
      { id: 1, color: 'Red', score: 0 },
    ],
    online_counts: [],
    shared_online_counts: { players: 1, game_masters: 1 },
    turn_order: [0, 1],
    next_team: 0,
    current_turn: null,
    fields: [
      { index: 0, word: 'Stern', revealed: false, guessed: false },
      { index: 1, word: 'Mond', revealed: false, guessed: false },
      { index: 2, word: 'Nacht', revealed: false, guessed: false },
      { index: 3, word: 'Dolch', revealed: false, guessed: false },
    ],
    phase: { InProgress: { active_team: 0 } },
  }

  sockets[0].emitMessage({
    type: 'InitParticipantResponse',
    payload: { game_id: 123456789, part: 'Player', team_id: null, view: baseView },
  })
  await waitFor(() => expect(container.querySelector('.board-grid')).not.toBeNull())

  sockets[0].emitMessage({
    type: 'GameViewPush',
    payload: {
      view: {
        ...baseView,
        teams: [
          { id: 0, color: 'Blue', score: 0 },
          { id: 1, color: 'Red', score: 1 },
        ],
        fields: baseView.fields.map((field) =>
          field.index === 1
            ? { ...field, assignment: { Team: 1 }, revealed: true, guessed: true }
            : field,
        ),
      },
    },
  })

  await waitFor(() => expect(container.querySelector('.board-card--red')).not.toBeNull())
  expect(container.querySelector('.team-score')?.textContent).toBe('0')
  expect(container.querySelectorAll('.team-score')[1].textContent).toBe('1')
})

it('uses a distinct shape for each team so roles are recognizable without color', async () => {
  const { container } = render(<App />)
  await waitFor(() => expect(sockets).toHaveLength(1))
  sockets[0].emit('open')

  sockets[0].emitMessage({
    type: 'InitParticipantResponse',
    payload: {
      game_id: 123456789,
      part: 'GameMaster',
      team_id: null,
      view: {
        game_id: 123456789,
        board: { width: 2, height: 3, cards_per_team: 1, hardcore: false },
        teams: [
          { id: 0, color: 'Blue', score: 0 },
          { id: 1, color: 'Red', score: 0 },
          { id: 2, color: 'Green', score: 0 },
          { id: 3, color: 'Yellow', score: 0 },
        ],
        online_counts: [],
        shared_online_counts: { players: 1, game_masters: 1 },
        turn_order: [0, 1, 2, 3],
        next_team: 0,
        current_turn: null,
        fields: [
          { index: 0, word: 'Stern', assignment: { Team: 0 }, revealed: false, guessed: false },
          { index: 1, word: 'Mond', assignment: { Team: 1 }, revealed: false, guessed: false },
          { index: 2, word: 'Nacht', assignment: { Team: 2 }, revealed: false, guessed: false },
          { index: 3, word: 'Sonne', assignment: { Team: 3 }, revealed: false, guessed: false },
          { index: 4, word: 'Wald', assignment: 'Neutral', revealed: false, guessed: false },
          { index: 5, word: 'Dolch', assignment: 'Assassin', revealed: false, guessed: false },
        ],
        phase: { InProgress: { active_team: 0 } },
      },
    },
  })

  await waitFor(() => expect(container.querySelectorAll('.board-card')).toHaveLength(6))
  const symbols = Array.from(container.querySelectorAll<HTMLElement>('.board-card .card-symbol'))
  expect(symbols.map((symbol) => symbol.querySelector('svg')?.getAttribute('class'))).toEqual([
    'lucide lucide-diamond',
    'lucide lucide-triangle',
    'lucide lucide-circle',
    'lucide lucide-square',
    undefined,
    'lucide lucide-flag',
  ])
  expect(symbols[4].textContent).toBe('—')
  expect(symbols[0].style.color).toBe('rgb(36, 74, 143)')
  expect(container.querySelector('.card-symbol')?.textContent).not.toContain('✦')
})

it('copies the game number via the clipboard API and falls back when it is unavailable', async () => {
  const writeText = vi.fn().mockResolvedValue(undefined)
  Object.defineProperty(navigator, 'clipboard', { value: { writeText }, configurable: true })
  const execCommand = vi.fn().mockReturnValue(true)
  document.execCommand = execCommand

  const { container } = render(<App />)
  await waitFor(() => expect(sockets).toHaveLength(1))
  sockets[0].emit('open')

  sockets[0].emitMessage({
    type: 'InitParticipantResponse',
    payload: {
      game_id: 123456789,
      part: 'Player',
      team_id: null,
      view: {
        game_id: 123456789,
        board: { width: 2, height: 2, cards_per_team: 1, hardcore: false },
        teams: [
          { id: 0, color: 'Blue', score: 0 },
          { id: 1, color: 'Red', score: 0 },
        ],
        online_counts: [],
        shared_online_counts: { players: 1, game_masters: 1 },
        turn_order: [0, 1],
        next_team: 0,
        current_turn: null,
        fields: [
          { index: 0, word: 'Stern', revealed: false, guessed: false },
          { index: 1, word: 'Mond', revealed: false, guessed: false },
          { index: 2, word: 'Nacht', revealed: false, guessed: false },
          { index: 3, word: 'Dolch', revealed: false, guessed: false },
        ],
        phase: { InProgress: { active_team: 0 } },
      },
    },
  })
  await waitFor(() => expect(container.querySelector('.room-pill')).not.toBeNull())

  const copyButton = container.querySelector<HTMLButtonElement>('.room-pill button')!
  fireEvent.click(copyButton)
  await waitFor(() => expect(copyButton.querySelector('.lucide-check')).not.toBeNull())
  expect(writeText).toHaveBeenCalledWith('123456789')
  expect(execCommand).not.toHaveBeenCalled()

  writeText.mockRejectedValue(new Error('clipboard denied'))
  fireEvent.click(copyButton)
  await waitFor(() => expect(execCommand).toHaveBeenCalledWith('copy'))
  expect(container.querySelector('.room-copy-error')).toBeNull()

  execCommand.mockReturnValueOnce(false)
  fireEvent.click(copyButton)
  await waitFor(() =>
    expect(container.querySelector('.room-copy-error')?.textContent).toContain(
      'Spielnummer konnte nicht kopiert werden.',
    ),
  )
})
