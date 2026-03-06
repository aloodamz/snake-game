use crate::game::Game;
use crossterm::{cursor, queue, style::{self, Stylize}};
use std::io::{self, Write};

fn cell_at(game: &Game, x: u16, y: u16) -> style::StyledContent<&'static str> {
    if game.is_wall(x, y) { return "█".dark_grey(); }
    if (x, y) == game.snake[0] { return "■".green(); }
    if game.snake.contains(&(x, y)) { return "●".dark_green(); }
    if (x, y) == game.food { return "◆".red(); }
    " ".stylize()
}

pub fn render(game: &Game, out: &mut io::Stdout) -> io::Result<()> {
    queue!(out, cursor::MoveTo(0, 0))?;

    for y in 0..game.height {
        for x in 0..game.width {
            queue!(out, style::PrintStyledContent(cell_at(game, x, y)))?;
        }
        queue!(out, cursor::MoveToNextLine(1))?;
    }

    queue!(out, style::PrintStyledContent(
        format!(" Score: {} ", game.score).yellow().bold()
    ))?;

    if game.game_over {
        let (cx, cy) = (game.width / 2, game.height / 2);
        queue!(
            out,
            cursor::MoveTo(cx - 6, cy),
            style::PrintStyledContent(" GAME OVER! ".red().bold().on_dark_grey()),
            cursor::MoveTo(cx - 9, cy + 1),
            style::PrintStyledContent(" Press R to restart, Q to quit ".dark_yellow().on_dark_grey()),
        )?;
    }

    out.flush()
}
