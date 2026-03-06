use crate::{direction::Direction, game::Game};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use std::{io, time::Duration};

pub fn handle_input(game: &mut Game, width: u16, height: u16) -> io::Result<bool> {
    if !event::poll(Duration::from_millis(1))? { return Ok(false); }
    if let Event::Key(k) = event::read()? {
        if k.kind != KeyEventKind::Press { return Ok(false); }
        match k.code {
            KeyCode::Char('q') | KeyCode::Esc => return Ok(true),
            KeyCode::Up    | KeyCode::Char('w') => game.set_direction(Direction::Up),
            KeyCode::Down  | KeyCode::Char('s') => game.set_direction(Direction::Down),
            KeyCode::Left  | KeyCode::Char('a') => game.set_direction(Direction::Left),
            KeyCode::Right | KeyCode::Char('d') => game.set_direction(Direction::Right),
            KeyCode::Char('r') if game.game_over => *game = Game::new(width, height),
            _ => {}
        }
    }
    Ok(false)
}
