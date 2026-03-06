mod direction;
mod game;
mod input;
mod renderer;

use crossterm::{cursor, execute, terminal};
use std::{io, time::{Duration, Instant}};

const TICK: Duration = Duration::from_millis(100);

fn main() -> io::Result<()> {
    let mut out = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(out, terminal::EnterAlternateScreen, cursor::Hide)?;

    let result = run_game_loop(&mut out);

    execute!(out, terminal::LeaveAlternateScreen, cursor::Show)?;
    terminal::disable_raw_mode()?;
    result
}

fn run_game_loop(out: &mut io::Stdout) -> io::Result<()> {
    let (cols, rows) = terminal::size()?;
    let (w, h) = (cols.min(60), rows.min(30));
    let mut game = game::Game::new(w, h);

    loop {
        let t0 = Instant::now();
        if input::handle_input(&mut game, w, h)? { return Ok(()); }
        game.tick();
        execute!(out, terminal::Clear(terminal::ClearType::All))?;
        renderer::render(&game, out)?;
        let remaining = TICK.saturating_sub(t0.elapsed());
        if !remaining.is_zero() { std::thread::sleep(remaining); }
    }
}
