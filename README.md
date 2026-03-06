# Snake

A terminal-based Snake game written in Rust. The project demonstrates core game development concepts including game loops, state management, input handling, collision detection, and terminal rendering using the crossterm library.


## Prerequisites

- Rust toolchain (1.56+ for edition 2021)
- A terminal emulator with Unicode support


## Building and Running

Clone the repository and run:

```bash
cargo run --release
```

The game launches in an alternate terminal screen. The terminal is restored to its original state on exit.


## How to Play

The player controls a snake that moves continuously in one direction. The objective is to eat food items that appear randomly on the field. Each food item consumed increases the score by 10 and grows the snake by one segment. The game ends when the snake collides with a wall or its own body.

### Controls

| Key | Action |
|---|---|
| Arrow keys | Change direction |
| W / A / S / D | Change direction (alternative) |
| R | Restart the game (available after game over) |
| Q / Escape | Quit the game |

The snake cannot reverse direction. Pressing the opposite direction of current travel is ignored to prevent immediate self-collision.


## Project Structure

```
src/
  main.rs
  direction.rs
  game.rs
  input.rs
  renderer.rs
```

### main.rs

Entry point. Handles terminal setup (raw mode, alternate screen, cursor hiding), runs the game loop at a fixed 100ms tick rate, and ensures terminal cleanup on exit. The game loop is extracted into a standalone function so that terminal teardown executes regardless of whether the loop exits normally or with an error.

### direction.rs

Defines the `Direction` enum with four variants: Up, Down, Left, Right. Provides two methods:

- `opposite()` returns the reverse direction, used to prevent 180-degree turns.
- `delta()` returns the (dx, dy) movement vector as signed integers, centralizing movement logic in one place rather than scattering match arms across the codebase.

### game.rs

Contains the `Game` struct, which owns all game state:

- `snake` is a `VecDeque<(u16, u16)>` chosen for O(1) push/pop at both ends. New head positions are pushed to the front; the tail is popped from the back on each tick unless food was consumed.
- `direction` and `next_direction` implement input buffering. Player input sets `next_direction`, which is committed to `direction` at the start of each tick. This prevents the snake from reversing into itself between ticks.
- `food` is a coordinate tuple. On consumption, a new position is generated using rejection sampling over the play area, excluding cells occupied by the snake body.
- Collision detection checks wall boundaries and self-intersection on each tick.

### input.rs

Polls for keyboard events using crossterm's non-blocking `event::poll` with a 1ms timeout. Maps key presses to game actions: direction changes, restart, and quit. Returns a boolean indicating whether the game loop should exit.

### renderer.rs

Draws the game state to the terminal each frame using crossterm's queued output for efficiency. The rendering pipeline:

1. Positions the cursor at the origin.
2. Iterates over every cell in the play area, classifying each as wall, snake head, snake body, food, or empty space, and applying the corresponding styled character.
3. Renders the score below the play field.
4. On game over, overlays a centered message with restart instructions.
5. Flushes the output buffer once at the end.


## Technical Details

### Game Loop

The loop runs at a fixed tick rate of 100ms. Each iteration:

1. Records the start time.
2. Polls for and processes input.
3. Advances the game state by one tick.
4. Clears the screen and renders the new frame.
5. Sleeps for the remaining time in the tick window using `saturating_sub` to avoid underflow.

### Rendering Characters

| Character | Meaning |
|---|---|
| Block (solid) | Wall border |
| Filled square | Snake head |
| Filled circle | Snake body segment |
| Diamond | Food |

### Terminal Management

The game uses crossterm's alternate screen to preserve the user's terminal content. Raw mode is enabled for unbuffered, immediate key input. Both are properly restored on exit through the structure of `main()`, which separates the game loop from setup/teardown.


## Dependencies

| Crate | Version | Purpose |
|---|---|---|
| crossterm | 0.28 | Terminal manipulation, keyboard events, styled output |
| rand | 0.8 | Random number generation for food placement |


## License

MIT
