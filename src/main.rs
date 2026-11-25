//! Langton's Ant, rendered with ratatui's Canvas widget.
//!
//! Usage: langtons-ant [--speed <steps-per-second>]
//!
//! Controls while running:
//! - `+` / `=` / Up: double the speed
//! - `-` / `_` / Down: halve the speed
//! - space: pause / resume
//! - `r`: reset the simulation
//! - `q` / Esc: quit

use std::collections::HashSet;
use std::time::{Duration, Instant};

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    symbols::Marker,
    text::{Line, Span},
    widgets::{
        Block, Paragraph,
        canvas::{Canvas, Points},
    },
};

const FRAME_TIME: Duration = Duration::from_millis(16);
const MIN_SPEED: f64 = 1.0;
const MAX_SPEED: f64 = 1_048_576.0;
const DEFAULT_SPEED: f64 = 32.0;

#[derive(Clone, Copy)]
enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    fn turn_right(self) -> Self {
        match self {
            Dir::Up => Dir::Right,
            Dir::Right => Dir::Down,
            Dir::Down => Dir::Left,
            Dir::Left => Dir::Up,
        }
    }

    fn turn_left(self) -> Self {
        match self {
            Dir::Up => Dir::Left,
            Dir::Left => Dir::Down,
            Dir::Down => Dir::Right,
            Dir::Right => Dir::Up,
        }
    }

    fn delta(self) -> (i64, i64) {
        // Canvas y grows upward.
        match self {
            Dir::Up => (0, 1),
            Dir::Right => (1, 0),
            Dir::Down => (0, -1),
            Dir::Left => (-1, 0),
        }
    }
}

struct App {
    /// Coordinates of black cells; everything else is white.
    black: HashSet<(i64, i64)>,
    ant: (i64, i64),
    dir: Dir,
    steps: u64,
    /// Steps per second.
    speed: f64,
    /// Fractional steps carried between frames.
    pending: f64,
    paused: bool,
    quit: bool,
}

impl App {
    fn new(speed: f64) -> Self {
        Self {
            black: HashSet::new(),
            ant: (0, 0),
            dir: Dir::Up,
            steps: 0,
            speed: speed.clamp(MIN_SPEED, MAX_SPEED),
            pending: 0.0,
            paused: false,
            quit: false,
        }
    }

    /// Advance the ant by one step.
    fn step(&mut self) {
        // White square: turn right, flip to black. Black: turn left, flip to white.
        if self.black.remove(&self.ant) {
            self.dir = self.dir.turn_left();
        } else {
            self.black.insert(self.ant);
            self.dir = self.dir.turn_right();
        }
        let (dx, dy) = self.dir.delta();
        self.ant = (self.ant.0 + dx, self.ant.1 + dy);
        self.steps += 1;
    }

    fn update(&mut self, elapsed: Duration) {
        if self.paused {
            return;
        }
        self.pending += self.speed * elapsed.as_secs_f64();
        let n = self.pending.floor();
        self.pending -= n;
        for _ in 0..n as u64 {
            self.step();
        }
    }

    fn handle_events(&mut self, timeout: Duration) -> std::io::Result<()> {
        if !event::poll(timeout)? {
            return Ok(());
        }
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                return Ok(());
            }
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.quit = true
                }
                KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Up => {
                    self.speed = (self.speed * 2.0).min(MAX_SPEED)
                }
                KeyCode::Char('-') | KeyCode::Char('_') | KeyCode::Down => {
                    self.speed = (self.speed / 2.0).max(MIN_SPEED)
                }
                KeyCode::Char(' ') => self.paused = !self.paused,
                KeyCode::Char('r') | KeyCode::Char('R') => {
                    // Start over, keeping the current speed and pause state.
                    *self = Self {
                        paused: self.paused,
                        ..Self::new(self.speed)
                    };
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let [canvas_area, status_area] =
            Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(frame.area());

        self.draw_canvas(frame, canvas_area);
        self.draw_status(frame, status_area);
    }

    fn draw_canvas(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(" Langton's Ant ".bold());
        let inner = block.inner(area);

        // With half-block markers each terminal cell holds 1x2 "pixels",
        // which makes each grid cell roughly square. Size the bounds so one
        // grid cell maps to exactly one pixel, centred on the origin.
        let w = inner.width.max(1) as f64;
        let h = (inner.height.max(1) as f64) * 2.0;
        let left = -(w / 2.0).floor();
        let bottom = -(h / 2.0).floor();
        let x_bounds = [left, left + w - 1.0];
        let y_bounds = [bottom, bottom + h - 1.0];

        let in_view = |&(x, y): &(i64, i64)| {
            let (x, y) = (x as f64, y as f64);
            x >= x_bounds[0] && x <= x_bounds[1] && y >= y_bounds[0] && y <= y_bounds[1]
        };

        let cells: Vec<(f64, f64)> = self
            .black
            .iter()
            .filter(|c| in_view(c))
            .map(|&(x, y)| (x as f64, y as f64))
            .collect();
        let ant = [(self.ant.0 as f64, self.ant.1 as f64)];

        let canvas = Canvas::default()
            .block(block)
            .marker(Marker::HalfBlock)
            .x_bounds(x_bounds)
            .y_bounds(y_bounds)
            .paint(move |ctx| {
                ctx.draw(&Points {
                    coords: &cells,
                    color: Color::White,
                });
                ctx.layer();
                ctx.draw(&Points {
                    coords: &ant,
                    color: Color::Red,
                });
            });
        frame.render_widget(canvas, area);
    }

    fn draw_status(&self, frame: &mut Frame, area: Rect) {
        let key = Style::new().fg(Color::Yellow).bold();
        let mut spans = vec![
            Span::raw(" Step: "),
            Span::styled(self.steps.to_string(), Style::new().fg(Color::Cyan).bold()),
            Span::raw("   Speed: "),
            Span::styled(
                format!("{} steps/s", self.speed as u64),
                Style::new().fg(Color::Green).bold(),
            ),
        ];
        if self.paused {
            spans.push(Span::styled("   [PAUSED]", Style::new().fg(Color::Red).bold()));
        }
        spans.extend([
            Span::raw("   "),
            Span::styled("+/-", key),
            Span::raw(" speed  "),
            Span::styled("space", key),
            Span::raw(" pause  "),
            Span::styled("r", key),
            Span::raw(" reset  "),
            Span::styled("q", key),
            Span::raw(" quit"),
        ]);
        frame.render_widget(Paragraph::new(Line::from(spans)), area);
    }
}

fn parse_args() -> Result<f64, String> {
    let mut speed = DEFAULT_SPEED;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-s" | "--speed" => {
                let value = args.next().ok_or("--speed requires a value")?;
                speed = value
                    .parse::<f64>()
                    .ok()
                    .filter(|s| s.is_finite() && *s > 0.0)
                    .ok_or_else(|| format!("invalid speed: {value}"))?;
            }
            "-h" | "--help" => {
                println!(
                    "Usage: langtons-ant [--speed <steps-per-second>]\n\n\
                     Options:\n  \
                     -s, --speed <N>  initial steps per second (default {DEFAULT_SPEED}, max {MAX_SPEED})\n  \
                     -h, --help       show this help\n\n\
                     Controls: +/- or Up/Down to change speed, space to pause, r to reset, q/Esc to quit"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(speed)
}

fn run(terminal: &mut DefaultTerminal, mut app: App) -> std::io::Result<()> {
    let mut last = Instant::now();
    while !app.quit {
        terminal.draw(|f| app.draw(f))?;

        let elapsed_since_tick = last.elapsed();
        let timeout = FRAME_TIME.saturating_sub(elapsed_since_tick);
        app.handle_events(timeout)?;

        let now = Instant::now();
        app.update(now - last);
        last = now;
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    let speed = match parse_args() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: {e}\nRun with --help for usage.");
            std::process::exit(2);
        }
    };

    let mut terminal = ratatui::init();
    let result = run(&mut terminal, App::new(speed));
    ratatui::restore();
    result
}
