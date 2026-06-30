//! Tmux Sweep

use std::{env, fs::OpenOptions, io::stderr, process::exit};
#[allow(dead_code)]
#[allow(unused_imports)]
use std::{
    io::{Error, Write, stdout},
    thread::sleep,
    time::Duration,
};

use crossterm::{
    cursor::{self, MoveTo},
    execute,
};

use clap::{Parser, ValueEnum};

use subprocess::Exec;
use tmux_sweep::{
    fizz::fizz,
    sweep::{SweepDirection, sweep},
};

const ANIMATION_LENGTH_US: f32 = 200_000.0;

#[derive(Parser)]
struct Args {
    #[arg(long, default_value_t=AnimationType::Sweep)]
    animation: AnimationType,

    #[arg(short, long)]
    target: String,

    #[arg(long, default_value_t = false)]
    tmux_ui: bool,
}

#[derive(ValueEnum, Clone)]
enum AnimationType {
    Sweep,
    Fizz,
}

impl ToString for AnimationType {
    fn to_string(&self) -> String {
        match self {
            AnimationType::Sweep => "sweep".to_string(),
            AnimationType::Fizz => "fizz".to_string(),
        }
    }
}

fn main() -> Result<(), Error> {
    if !env::var("TMUX").is_ok() {
        writeln!(stderr(), "Not in a tmux session.")?;
        exit(1);
    }

    let args = Args::parse();
    let to_pane_idx: usize = args.target.parse().unwrap();
    if !window_exists(to_pane_idx) {
        if args.tmux_ui {
            run_shell(&format!(
                "tmux display-message \"can't find window: {to_pane_idx}\""
            ))?;
        } else {
            writeln!(stderr(), "can't find window: {to_pane_idx}")?;
        }
        exit(0);
    }

    let from_pane_idx: usize = run_shell("tmux display-message -p '#{window_index}'")?
        .parse()
        .unwrap();
    if to_pane_idx == from_pane_idx {
        exit(0)
    }

    let pane_1 = run_shell("tmux capture-pane -peN")?;
    let pane_2 = run_shell(&format!("tmux capture-pane -peN -t:{}", args.target))?;
    let window_width = run_shell("tmux display-message -p '#{window_width}'")?
        .parse()
        .unwrap();
    let window_height = run_shell("tmux display-message -p '#{window_height}'")?
        .parse()
        .unwrap();

    let status_format = run_shell("tmux display-message -p '#{status-format[0]}'")?;
    let expanded_status_format = run_shell("tmux display-message -p '#{E:status-format[0]}'")?;
    run_shell(&format!(
        "tmux set-option -g 'status-format[0]' \"{}\"",
        expanded_status_format
    ))?;
    let tmp_window = run_shell("tmux new-window -F '#{window_index}' -P")?;
    let tty = run_shell(&format!(
        "tmux display-message -p -t{} '#{{pane_tty}}'",
        tmp_window
    ))?;
    let mut stdout = OpenOptions::new().write(true).open(tty).unwrap();

    execute!(stdout, cursor::Hide, MoveTo(0, 0))?;
    stdout.write_all(pane_1.as_bytes())?;
    stdout.flush()?;
    run_shell(&format!("tmux select-window -t:{}", tmp_window))?;

    match args.animation {
        AnimationType::Sweep => {
            if from_pane_idx <= to_pane_idx {
                sweep(
                    pane_1,
                    pane_2,
                    &mut stdout,
                    window_width,
                    window_height,
                    ANIMATION_LENGTH_US,
                    SweepDirection::Left,
                )?;
            } else {
                sweep(
                    pane_1,
                    pane_2,
                    &mut stdout,
                    window_width,
                    window_height,
                    ANIMATION_LENGTH_US,
                    SweepDirection::Right,
                )?;
            }
        }
        AnimationType::Fizz => {
            fizz(
                pane_1,
                pane_2,
                &mut stdout,
                window_width,
                window_height,
                ANIMATION_LENGTH_US,
            )?;
        }
    }

    Exec::cmd("tmux")
        .args(&["select-window", "-t", &args.target])
        .capture()?
        .stdout_str()
        .trim_end()
        .to_string();
    run_shell(&format!("tmux kill-window -t{}", tmp_window))?;
    run_shell(&format!(
        "tmux set-option -g 'status-format[0]' \"{}\"",
        status_format
    ))?;
    Ok(())
}

fn window_exists(to_pane_idx: usize) -> bool {
    let result = Exec::shell(format!(
        "tmux list-windows -F '#{{window_index}}' | grep -qw '{to_pane_idx}'"
    ))
    .capture()
    .unwrap();
    let window_exists = result.success();
    window_exists
}

fn run_shell(cmd: &str) -> Result<String, Error> {
    let stdout = Exec::shell(cmd)
        .capture()?
        .stdout_str()
        .trim_end()
        .to_string();
    Ok(stdout)
}
