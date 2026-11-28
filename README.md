# Langton's Ant

A terminal simulation of [Langton's ant](https://en.wikipedia.org/wiki/Langton%27s_ant), written in Rust with [ratatui](https://ratatui.rs).

On a white square the ant turns right; on a black square it turns left. Either way it flips the square's colour and moves forward one cell.

<img width="1915" height="1110" alt="image" src="https://github.com/user-attachments/assets/f44f01ff-cee8-4cea-a3f6-df88eb0d05a7" />


## Phases

Starting from an all-white grid, the ant goes through three phases:

1. **Simplicity** (first few hundred steps): it draws small, often symmetric patterns.
2. **Chaos** (until about step 10,000): it makes a large, irregular pattern with no clear order.
3. **Highway** (from about step 10,000): it repeats a 104-step cycle that builds a diagonal "highway" and heads off forever.

## Run

```sh
cargo run --release
```

| Key | Action |
| --- | --- |
| `Space` | Pause / resume |
| `+` / `↑` | Speed up |
| `-` / `↓` | Slow down |
| `r` | Reset |
| `q` / `Esc` | Quit |
