//! Tmux Sweep

use std::fs::OpenOptions;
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

use crate::AnimationType::SweepHorizontal;

const ANIMATION_LENGTH_US: f32 = 200_000.0;

#[derive(Parser)]
struct Args {
    #[arg(long, default_value_t=AnimationType::SweepHorizontal)]
    animation: AnimationType,

    #[arg(short, long)]
    target: String,
}

#[derive(ValueEnum, Clone)]
enum AnimationType {
    SweepHorizontal,
}

impl ToString for AnimationType {
    fn to_string(&self) -> String {
        match self {
            SweepHorizontal => "sweep-horizontal".to_string(),
        }
    }
}

fn main() -> Result<(), Error> {
    let args = Args::parse();

    let pane_1 = run_shell("tmux capture-pane -peN")?;
    let pane_2 = run_shell(&format!("tmux capture-pane -peN -t:{}", args.target))?;
    let window_width = run_shell("tmux display-message -p '#{window_width}'")?
        .parse()
        .unwrap();
    let window_height = run_shell("tmux display-message -p '#{window_height}'")?
        .parse()
        .unwrap();
    let from_pane_idx: usize = run_shell("tmux display-message -p '#{window_index}'")?
        .parse()
        .unwrap();
    let to_pane_idx: usize = args.target.parse().unwrap();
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

    //fizz(
    //    pane_1,
    //    pane_2,
    //    &mut stdout,
    //    window_width,
    //    window_height,
    //    ANIMATION_LENGTH_US,
    //)?;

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

fn run_shell(cmd: &str) -> Result<String, Error> {
    let stdout = Exec::shell(cmd)
        .capture()?
        .stdout_str()
        .trim_end()
        .to_string();
    Ok(stdout)
}
