use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent},
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use std::io::Result;
use rand::Rng;
use std::io::{stdout, Write};
use std::time::{Duration, Instant};

const BOARD_W: usize = 10;
const BOARD_H: usize = 20;

// [piece][rotation][block] -> (row, col)
const PIECES: &[&[&[(i32, i32)]]] = &[
    // I
    &[
        &[(0,0),(0,1),(0,2),(0,3)],
        &[(0,2),(1,2),(2,2),(3,2)],
        &[(2,0),(2,1),(2,2),(2,3)],
        &[(0,1),(1,1),(2,1),(3,1)],
    ],
    // O
    &[
        &[(0,0),(0,1),(1,0),(1,1)],
        &[(0,0),(0,1),(1,0),(1,1)],
        &[(0,0),(0,1),(1,0),(1,1)],
        &[(0,0),(0,1),(1,0),(1,1)],
    ],
    // T
    &[
        &[(0,1),(1,0),(1,1),(1,2)],
        &[(0,1),(1,1),(1,2),(2,1)],
        &[(1,0),(1,1),(1,2),(2,1)],
        &[(0,1),(1,0),(1,1),(2,1)],
    ],
    // S
    &[
        &[(0,1),(0,2),(1,0),(1,1)],
        &[(0,1),(1,1),(1,2),(2,2)],
        &[(1,1),(1,2),(2,0),(2,1)],
        &[(0,0),(1,0),(1,1),(2,1)],
    ],
    // Z
    &[
        &[(0,0),(0,1),(1,1),(1,2)],
        &[(0,2),(1,1),(1,2),(2,1)],
        &[(1,0),(1,1),(2,1),(2,2)],
        &[(0,1),(1,0),(1,1),(2,0)],
    ],
    // J
    &[
        &[(0,0),(1,0),(1,1),(1,2)],
        &[(0,1),(0,2),(1,1),(2,1)],
        &[(1,0),(1,1),(1,2),(2,2)],
        &[(0,1),(1,1),(2,0),(2,1)],
    ],
    // L
    &[
        &[(0,2),(1,0),(1,1),(1,2)],
        &[(0,1),(1,1),(2,1),(2,2)],
        &[(1,0),(1,1),(1,2),(2,0)],
        &[(0,0),(0,1),(1,1),(2,1)],
    ],
];

const COLORS: &[Color] = &[
    Color::Cyan,
    Color::Yellow,
    Color::Magenta,
    Color::Green,
    Color::Red,
    Color::Blue,
    Color::DarkYellow,
];

type Board = [[Option<Color>; BOARD_W]; BOARD_H];

struct Piece {
    kind: usize,
    rotation: usize,
    row: i32,
    col: i32,
}

impl Piece {
    fn blocks(&self) -> &[(i32, i32)] {
        PIECES[self.kind][self.rotation]
    }

    fn absolute_blocks(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.blocks().iter().map(|(dr, dc)| (self.row + dr, self.col + dc))
    }
}

struct Game {
    board: Board,
    current: Piece,
    next_kind: usize,
    score: u32,
    level: u32,
    lines: u32,
    game_over: bool,
}

impl Game {
    fn new() -> Self {
        let mut rng = rand::rng();
        let kind = rng.random_range(0..PIECES.len());
        let next = rng.random_range(0..PIECES.len());
        Game {
            board: [[None; BOARD_W]; BOARD_H],
            current: Piece { kind, rotation: 0, row: 0, col: 3 },
            next_kind: next,
            score: 0,
            level: 1,
            lines: 0,
            game_over: false,
        }
    }

    fn fits(&self, piece: &Piece) -> bool {
        for (r, c) in piece.absolute_blocks() {
            if r < 0 || r >= BOARD_H as i32 || c < 0 || c >= BOARD_W as i32 {
                return false;
            }
            if self.board[r as usize][c as usize].is_some() {
                return false;
            }
        }
        true
    }

    fn lock(&mut self) {
        let color = COLORS[self.current.kind];
        let blocks: Vec<(i32, i32)> = self.current.absolute_blocks().collect();
        for (r, c) in blocks {
            if r >= 0 {
                self.board[r as usize][c as usize] = Some(color);
            }
        }
        self.clear_lines();
        self.spawn_next();
    }

    fn clear_lines(&mut self) {
        let mut cleared = 0u32;
        let mut new_board: Board = [[None; BOARD_W]; BOARD_H];
        let mut new_row = BOARD_H - 1;
        for r in (0..BOARD_H).rev() {
            if self.board[r].iter().any(|c| c.is_none()) {
                new_board[new_row] = self.board[r];
                if new_row > 0 { new_row -= 1; }
            } else {
                cleared += 1;
            }
        }
        self.board = new_board;
        self.lines += cleared;
        self.score += match cleared {
            1 => 100 * self.level,
            2 => 300 * self.level,
            3 => 500 * self.level,
            4 => 800 * self.level,
            _ => 0,
        };
        self.level = self.lines / 10 + 1;
    }

    fn spawn_next(&mut self) {
        let mut rng = rand::rng();
        let kind = self.next_kind;
        self.next_kind = rng.random_range(0..PIECES.len());
        self.current = Piece { kind, rotation: 0, row: 0, col: 3 };
        if !self.fits(&self.current) {
            self.game_over = true;
        }
    }

    fn move_down(&mut self) -> bool {
        let next_row = self.current.row + 1;
        let p = Piece {
            kind: self.current.kind,
            rotation: self.current.rotation,
            row: next_row,
            col: self.current.col,
        };
        if self.fits(&p) {
            self.current.row += 1;
            true
        } else {
            self.lock();
            false
        }
    }

    fn move_left(&mut self) {
        let p = Piece {
            kind: self.current.kind,
            rotation: self.current.rotation,
            row: self.current.row,
            col: self.current.col - 1,
        };
        if self.fits(&p) { self.current.col -= 1; }
    }

    fn move_right(&mut self) {
        let p = Piece {
            kind: self.current.kind,
            rotation: self.current.rotation,
            row: self.current.row,
            col: self.current.col + 1,
        };
        if self.fits(&p) { self.current.col += 1; }
    }

    fn rotate(&mut self) {
        let rot = (self.current.rotation + 1) % 4;
        let p = Piece {
            kind: self.current.kind,
            rotation: rot,
            row: self.current.row,
            col: self.current.col,
        };
        if self.fits(&p) {
            self.current.rotation = rot;
            return;
        }
        for dc in [-1i32, 1, -2, 2] {
            let p2 = Piece {
                kind: self.current.kind,
                rotation: rot,
                row: self.current.row,
                col: self.current.col + dc,
            };
            if self.fits(&p2) {
                self.current.rotation = rot;
                self.current.col += dc;
                return;
            }
        }
    }

    fn hard_drop(&mut self) {
        while self.move_down() {}
    }

    fn ghost_row(&self) -> i32 {
        let mut ghost_row = self.current.row;
        loop {
            let p = Piece {
                kind: self.current.kind,
                rotation: self.current.rotation,
                row: ghost_row + 1,
                col: self.current.col,
            };
            if self.fits(&p) {
                ghost_row += 1;
            } else {
                break;
            }
        }
        ghost_row
    }
}

const BOARD_ORIGIN_COL: u16 = 2;
const BOARD_ORIGIN_ROW: u16 = 2;
const CELL: &str = "[]";

fn draw(game: &Game) -> Result<()> {
    let mut out = stdout();

    // border top
    queue!(out, cursor::MoveTo(BOARD_ORIGIN_COL - 1, BOARD_ORIGIN_ROW - 1))?;
    queue!(out, SetForegroundColor(Color::White), Print("\u{2554}"))?;
    for _ in 0..BOARD_W { queue!(out, Print("\u{2550}\u{2550}"))?; }
    queue!(out, Print("\u{2557}"))?;

    for r in 0..BOARD_H {
        queue!(out, cursor::MoveTo(BOARD_ORIGIN_COL - 1, BOARD_ORIGIN_ROW + r as u16))?;
        queue!(out, SetForegroundColor(Color::White), Print("\u{2551}"))?;
        for c in 0..BOARD_W {
            match game.board[r][c] {
                Some(color) => {
                    queue!(out, SetForegroundColor(color), Print(CELL))?;
                }
                None => {
                    queue!(out, SetForegroundColor(Color::DarkGrey), Print("\u{00B7}\u{00B7}"))?;
                }
            }
        }
        queue!(out, SetForegroundColor(Color::White), Print("\u{2551}"))?;
    }

    // border bottom
    queue!(out, cursor::MoveTo(BOARD_ORIGIN_COL - 1, BOARD_ORIGIN_ROW + BOARD_H as u16))?;
    queue!(out, SetForegroundColor(Color::White), Print("\u{255A}"))?;
    for _ in 0..BOARD_W { queue!(out, Print("\u{2550}\u{2550}"))?; }
    queue!(out, Print("\u{255D}"))?;

    // ghost piece
    let ghost_row = game.ghost_row();
    for (dr, dc) in game.current.blocks() {
        let r = ghost_row + dr;
        let c = game.current.col + dc;
        if r >= 0 && r < BOARD_H as i32 && c >= 0 && c < BOARD_W as i32 {
            if game.board[r as usize][c as usize].is_none() {
                queue!(
                    out,
                    cursor::MoveTo(BOARD_ORIGIN_COL + c as u16 * 2, BOARD_ORIGIN_ROW + r as u16),
                    SetForegroundColor(Color::DarkGrey),
                    Print("\u{2591}\u{2591}")
                )?;
            }
        }
    }

    // current piece
    let color = COLORS[game.current.kind];
    for (dr, dc) in game.current.blocks() {
        let r = game.current.row + dr;
        let c = game.current.col + dc;
        if r >= 0 && r < BOARD_H as i32 && c >= 0 && c < BOARD_W as i32 {
            queue!(
                out,
                cursor::MoveTo(BOARD_ORIGIN_COL + c as u16 * 2, BOARD_ORIGIN_ROW + r as u16),
                SetForegroundColor(color),
                Print(CELL)
            )?;
        }
    }

    // sidebar
    let side_col = BOARD_ORIGIN_COL + BOARD_W as u16 * 2 + 3;
    queue!(out, cursor::MoveTo(side_col, BOARD_ORIGIN_ROW), SetForegroundColor(Color::White), Print("TETRIS"))?;
    queue!(out, cursor::MoveTo(side_col, BOARD_ORIGIN_ROW + 2), Print(format!("Score: {}", game.score)))?;
    queue!(out, cursor::MoveTo(side_col, BOARD_ORIGIN_ROW + 3), Print(format!("Level: {}", game.level)))?;
    queue!(out, cursor::MoveTo(side_col, BOARD_ORIGIN_ROW + 4), Print(format!("Lines: {}", game.lines)))?;

    queue!(out, cursor::MoveTo(side_col, BOARD_ORIGIN_ROW + 6), Print("Next:"))?;
    for dr in 0..4u16 {
        queue!(out, cursor::MoveTo(side_col, BOARD_ORIGIN_ROW + 7 + dr), Print("        "))?;
    }
    let next_color = COLORS[game.next_kind];
    for (dr, dc) in PIECES[game.next_kind][0] {
        queue!(
            out,
            cursor::MoveTo(side_col + *dc as u16 * 2, BOARD_ORIGIN_ROW + 7 + *dr as u16),
            SetForegroundColor(next_color),
            Print(CELL)
        )?;
    }

    queue!(out, cursor::MoveTo(side_col, BOARD_ORIGIN_ROW + 12), SetForegroundColor(Color::Grey), Print("<> : ruch"))?;
    queue!(out, cursor::MoveTo(side_col, BOARD_ORIGIN_ROW + 13), Print("^  : obrot"))?;
    queue!(out, cursor::MoveTo(side_col, BOARD_ORIGIN_ROW + 14), Print("v  : szybciej"))?;
    queue!(out, cursor::MoveTo(side_col, BOARD_ORIGIN_ROW + 15), Print("SP : drop"))?;
    queue!(out, cursor::MoveTo(side_col, BOARD_ORIGIN_ROW + 16), Print("Q  : wyjscie"))?;

    queue!(out, ResetColor)?;
    out.flush()?;
    Ok(())
}

fn draw_game_over(game: &Game) -> Result<()> {
    let mut out = stdout();
    let col = BOARD_ORIGIN_COL + 1;
    let row = BOARD_ORIGIN_ROW + BOARD_H as u16 / 2 - 1;
    queue!(out, cursor::MoveTo(col, row), SetForegroundColor(Color::Red), Print("  KONIEC GRY!   "))?;
    queue!(out, cursor::MoveTo(col, row + 1), SetForegroundColor(Color::White), Print(format!(" Wynik: {:>6}  ", game.score)))?;
    queue!(out, cursor::MoveTo(col, row + 2), SetForegroundColor(Color::Grey), Print(" Nacisnij Q     "))?;
    queue!(out, ResetColor)?;
    out.flush()?;
    Ok(())
}

fn main() -> Result<()> {
    let mut out = stdout();
    terminal::enable_raw_mode()?;
    execute!(out, terminal::EnterAlternateScreen, cursor::Hide)?;

    let mut game = Game::new();
    let mut last_drop = Instant::now();

    execute!(out, terminal::Clear(ClearType::All))?;

    loop {
        draw(&game)?;

        if game.game_over {
            draw_game_over(&game)?;
        }

        let drop_ms = if game.level >= 10 {
            50u64
        } else {
            500 - (game.level as u64 - 1) * 45
        };
        let drop_interval = Duration::from_millis(drop_ms);

        let timeout = drop_interval
            .checked_sub(last_drop.elapsed())
            .unwrap_or(Duration::ZERO);

        if event::poll(timeout)? {
            if let Event::Key(KeyEvent { code, .. }) = event::read()? {
                match code {
                    KeyCode::Char('q') | KeyCode::Char('Q') => break,
                    _ if game.game_over => {}
                    KeyCode::Left => game.move_left(),
                    KeyCode::Right => game.move_right(),
                    KeyCode::Up => game.rotate(),
                    KeyCode::Down => {
                        game.move_down();
                        last_drop = Instant::now();
                    }
                    KeyCode::Char(' ') => {
                        game.hard_drop();
                        last_drop = Instant::now();
                    }
                    _ => {}
                }
            }
        }

        if !game.game_over && last_drop.elapsed() >= drop_interval {
            game.move_down();
            last_drop = Instant::now();
        }
    }

    execute!(out, terminal::LeaveAlternateScreen, cursor::Show)?;
    terminal::disable_raw_mode()?;
    Ok(())
}
