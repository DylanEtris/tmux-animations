# Tmux Pane Animations 🪟

![tmux animations](tmux_animate.gif)

Switch between windows... _with style_.

## Installation

Install `tmux_animate` with `cargo`:

```sh
cargo install tmux-pane-animations
```

## Usage

`tmux_animate` can be run directly in the terminal to switch windows, or
configured with tmux bind-keys:

```tmux
bind C-h run-shell "tmux_animate --t1 --animation fizz"
bind C-j run-shell "tmux_animate --t2 --animation fizz"
bind C-k run-shell "tmux_animate --t3"
bind C-l run-shell "tmux_animate --t4"
``````

## Requirements

- [tmux](https://github.com/tmux/tmux): >= 2.9

## Contributing

See the [CONTRIBUTING.md](CONTRIBUTING.md)
