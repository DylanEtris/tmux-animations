//! Tmux Sweep

use std::time::Instant;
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
    terminal::{EnterAlternateScreen, LeaveAlternateScreen},
};

use clap::{Parser, ValueEnum};

use subprocess::Exec;

use crate::AnimationType::SweepHorizontal;

const PI: f32 = 3.1415;
const MIN_DELAY_US: u64 = 1000; // us
const MAX_DELAY_US: u64 = 10_000; // us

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

    let pane_1 = Exec::cmd("tmux")
        .args(&["capture-pane", "-peN"])
        .capture()?
        .stdout_str();
    let pane_2 = Exec::cmd("tmux")
        .args(&["capture-pane", "-peN", &format!("-t:{}", &args.target)])
        .capture()?
        .stdout_str();
    let window_width = Exec::cmd("tmux")
        .args(&["display-message", "-p", "#{window_width}"])
        .capture()?
        .stdout_str()
        .trim_end()
        .to_string()
        .parse()
        .unwrap();

    let mut stdout = stdout();
    execute!(stdout, cursor::Hide, EnterAlternateScreen, MoveTo(0, 0))?;
    let from_pane_idx: usize = Exec::shell("tmux list-windows | grep '\\*' | cut -f1 -d:")
        .capture()?
        .stdout_str()
        .trim_end()
        .to_string()
        .parse()
        .unwrap();

    println!("{}", args.target);
    let to_pane_idx: usize = Exec::shell(format!(
        "tmux list-windows -f '#{{==:#{{window_index}},{}}}' | cut -f1 -d:",
        args.target
    ))
    .capture()?
    .stdout_str()
    .trim_end()
    .to_string()
    .parse()
    .unwrap();

    if from_pane_idx <= to_pane_idx {
        sweep(pane_1, pane_2, &mut stdout, window_width)?;
    } else {
        sweep_right(pane_1, pane_2, &mut stdout, window_width)?;
    }
    Exec::cmd("tmux")
        .args(&["select-window", "-t", &args.target])
        .capture()?
        .stdout_str()
        .trim_end()
        .to_string();

    execute!(stdout, LeaveAlternateScreen, cursor::Show)?;
    Ok(())
}

#[allow(dead_code)]
fn sweep(
    from_pane: String,
    to_pane: String,
    stdout: &mut std::io::Stdout,
    window_width: usize,
) -> Result<(), Error> {
    let to_pane = pad_pane(to_pane, window_width);
    let from_pane = pad_pane(from_pane, window_width);
    let to_pane = preprocess_pane(to_pane);
    let from_pane = preprocess_pane(from_pane);
    let (to_text, to_escapes) = parse_pane(to_pane);
    let (from_text, from_escapes) = parse_pane(from_pane);
    let (to_text, to_escapes) = split_vectors(to_text, to_escapes);
    let (from_text, from_escapes) = split_vectors(from_text, from_escapes);
    let joined_text = from_text
        .iter()
        .zip(to_text)
        .map(|(x, y)| x.to_owned() + &y)
        .collect::<Vec<String>>();
    let joined_escapes = from_escapes
        .iter()
        .zip(to_escapes)
        .map(|(x, y)| {
            let mut x = x.clone();
            x.extend_from_slice(&y);
            x
        })
        .collect::<Vec<Vec<String>>>();
    // Not sure why there's a newline at the end, but we're getting rid of it
    let pane_height = joined_text.len();
    let mut frame: String = String::new();
    Ok(for i in 0..window_width {
        let t = Instant::now();
        frame.clear();
        for j in 0..pane_height {
            let row = &joined_text[j];
            let escapes = &joined_escapes[j];
            slice_ansi_line(&mut frame, row, escapes, i, window_width);
        }

        execute!(stdout, MoveTo(0, 0))?;
        stdout.write_all(frame.as_bytes())?;

        stdout.flush()?;
        let proportion = f32::sin((i as f32) / (window_width as f32) * PI);
        let delay = MAX_DELAY_US as f32 - (proportion * (MAX_DELAY_US - MIN_DELAY_US) as f32);
        let delay = (delay as u128).saturating_sub(t.elapsed().as_micros());
        sleep(Duration::from_micros(delay as u64));
    })
}

#[allow(dead_code)]
fn sweep_right(
    from_pane: String,
    to_pane: String,
    stdout: &mut std::io::Stdout,
    window_width: usize,
) -> Result<(), Error> {
    let to_pane = pad_pane(to_pane, window_width);
    let from_pane = pad_pane(from_pane, window_width);
    let to_pane = preprocess_pane(to_pane);
    let from_pane = preprocess_pane(from_pane);
    let (to_text, to_escapes) = parse_pane(to_pane);
    let (from_text, from_escapes) = parse_pane(from_pane);
    let (to_text, to_escapes) = split_vectors(to_text, to_escapes);
    let (from_text, from_escapes) = split_vectors(from_text, from_escapes);
    let joined_text = to_text
        .iter()
        .zip(from_text)
        .map(|(x, y)| x.to_owned() + &y)
        .collect::<Vec<String>>();
    let joined_escapes = to_escapes
        .iter()
        .zip(from_escapes)
        .map(|(x, y)| {
            let mut x = x.clone();
            x.extend_from_slice(&y);
            x
        })
        .collect::<Vec<Vec<String>>>();
    // Not sure why there's a newline at the end, but we're getting rid of it
    let pane_height = joined_text.len();
    let mut frame: String = String::new();
    Ok(for i in 0..window_width {
        let t = Instant::now();
        frame.clear();
        for j in 0..pane_height {
            let row = &joined_text[j];
            let escapes = &joined_escapes[j];
            slice_ansi_line(&mut frame, row, escapes, window_width - i, window_width);
        }

        execute!(stdout, MoveTo(0, 0))?;
        stdout.write_all(frame.as_bytes())?;

        stdout.flush()?;
        let proportion = f32::sin((i as f32) / (window_width as f32) * PI);
        let delay = MAX_DELAY_US as f32 - (proportion * (MAX_DELAY_US - MIN_DELAY_US) as f32);
        let delay = (delay as u128).saturating_sub(t.elapsed().as_micros());
        sleep(Duration::from_micros(delay as u64));
    })
}

fn split_vectors(text: String, escapes: Vec<String>) -> (Vec<String>, Vec<Vec<String>>) {
    let mut lines = Vec::new();
    let mut split_escapes = Vec::new();

    let mut current_line = String::new();
    let mut current_escapes = Vec::new();
    for (ch, escape) in text.chars().zip(escapes) {
        if ch == '\n' {
            lines.push(current_line.clone());
            split_escapes.push(current_escapes.clone());

            current_line.clear();
            current_escapes.clear();
        } else {
            current_line.push(ch);
            current_escapes.push(escape);
        }
    }
    (lines, split_escapes)
}

/// Update the pane to add active escapes to each new line.
fn parse_pane(pane: String) -> (String, Vec<String>) {
    let mut pos = 0;
    let mut message = String::with_capacity(pane.len());
    let mut escapes = Vec::with_capacity(pane.len());
    let mut active_escapes = String::new();
    while pos < pane.len() {
        if pane[pos..].starts_with("\x1b") {
            let mut seq = String::new();
            let mut ch = pane[pos..].chars().next().unwrap();
            while ch != 'm' {
                seq.push(ch);
                pos += 1;
                ch = pane[pos..].chars().next().unwrap();
            }
            seq.push(ch);
            pos += 1;
            active_escapes.push_str(&seq)
        } else {
            let ch = pane[pos..].chars().next().unwrap();
            message.push(ch);
            escapes.push(active_escapes.clone());
            active_escapes.clear();
            pos += ch.len_utf8();
        }
    }
    (message, escapes)
}

fn slice_ansi_line(
    buffer: &mut String,
    text: &str,
    escapes: &Vec<String>,
    start: usize,
    len: usize,
) {
    let mut text_pos = 0;
    for i in 0..start + len {
        buffer.push_str(&escapes[i]);
        let ch = text[text_pos..].chars().next().unwrap();
        text_pos += ch.len_utf8();
        if i >= start {
            buffer.push(ch);
        }
    }
}

fn visible_len(s: &str) -> usize {
    let ansi_re = ansi_escape_sequences::ansi_regex(None);
    let stripped = ansi_re.replace_all(s, "");
    stripped.chars().count()
}

// Pads the pane to the specified number of characters and lines.
fn pad_pane(pane: String, width: usize) -> String {
    pane.split("\n")
        .map(|x| pad_ansi_line(&x, width))
        .collect::<Vec<String>>()
        .join("\n")
}

/// Does the following to the pane:
/// 1. Adds a ANSI reset code to the beginning of each line
/// 2. Adds the active ANSI escape codes to the beginning of each line
///
/// We need to do this because we're zipping up two panes. Where originally
/// one single escape at the beginning to set the background might work,
/// we now need to set it after each line to reset it on future lines.
fn preprocess_pane(pane: String) -> String {
    let mut pos = 0;
    let mut active_escapes = String::new();
    let mut result = "\x1b[0m".to_string();
    while pos < pane.len() {
        if pane[pos..].starts_with("\x1b") {
            let mut seq = String::new();
            let mut ch = pane[pos..].chars().next().unwrap();
            while ch != 'm' {
                seq.push(ch);
                pos += 1;
                ch = pane[pos..].chars().next().unwrap();
            }
            seq.push(ch);
            pos += 1;
            if seq == "\x1b[0m" {
                active_escapes.clear();
            } else {
                active_escapes.push_str(&seq)
            }
            result.push_str(&seq);
        } else {
            let ch = pane[pos..].chars().next().unwrap();
            result.push(ch);
            if ch == '\n' {
                result.push_str("\x1b[0m");
                result.push_str(&active_escapes);
                active_escapes.clear();
            }
            pos += ch.len_utf8();
        }
    }
    result
}

fn pad_ansi_line(s: &str, width: usize) -> String {
    let vlen = visible_len(s);
    if vlen < width {
        format!("{}{}", s, " ".repeat(width - vlen))
    } else {
        s.to_string()
    }
}
