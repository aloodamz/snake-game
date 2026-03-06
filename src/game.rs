use crate::direction::Direction;
use rand::Rng;
use std::collections::VecDeque;

pub struct Game {
    pub snake: VecDeque<(u16, u16)>,
    pub direction: Direction,
    pub next_direction: Direction,
    pub food: (u16, u16),
    pub width: u16,
    pub height: u16,
    pub score: u32,
    pub game_over: bool,
}

impl Game {
    pub fn new(width: u16, height: u16) -> Self {
        let center = (width / 2, height / 2);
        let mut game = Self {
            snake: (0..3).map(|i| (center.0 - i, center.1)).collect(),
            direction: Direction::Right,
            next_direction: Direction::Right,
            food: (0, 0),
            width,
            height,
            score: 0,
            game_over: false,
        };
        game.spawn_food();
        game
    }

    pub fn is_wall(&self, x: u16, y: u16) -> bool {
        x == 0 || x >= self.width - 1 || y == 0 || y >= self.height - 1
    }

    pub fn set_direction(&mut self, dir: Direction) {
        if dir != self.direction.opposite() {
            self.next_direction = dir;
        }
    }

    pub fn tick(&mut self) {
        if self.game_over { return; }

        self.direction = self.next_direction;
        let (hx, hy) = self.snake[0];
        let (dx, dy) = self.direction.delta();
        let next = ((hx as i16 + dx) as u16, (hy as i16 + dy) as u16);

        if self.is_wall(next.0, next.1) || self.snake.contains(&next) {
            self.game_over = true;
            return;
        }

        self.snake.push_front(next);
        if next == self.food {
            self.score += 10;
            self.spawn_food();
        } else {
            self.snake.pop_back();
        }
    }

    fn spawn_food(&mut self) {
        let mut rng = rand::thread_rng();
        self.food = std::iter::repeat_with(|| {
            (rng.gen_range(1..self.width - 1), rng.gen_range(1..self.height - 1))
        })
        .find(|pos| !self.snake.contains(pos))
        .unwrap();
    }
}
