//! Tmux Sweep

use std::{fs::OpenOptions, time::Instant};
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
    terminal::{Clear, EnterAlternateScreen, LeaveAlternateScreen},
};

use clap::{Parser, ValueEnum};

use subprocess::Exec;

use crate::AnimationType::SweepHorizontal;

const PI: f32 = 3.1415;
const MIN_DELAY_US: u64 = 100; // us
const MAX_DELAY_US: u64 = 10000; // us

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

    if from_pane_idx <= to_pane_idx {
        sweep(pane_1, pane_2, &mut stdout, window_width, window_height)?;
    } else {
        sweep_right(pane_1, pane_2, &mut stdout, window_width, window_height)?;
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

#[allow(dead_code)]
fn sweep(
    from_pane: String,
    to_pane: String,
    stdout: &mut impl std::io::Write,
    window_width: usize,
    window_height: usize,
) -> Result<(), Error> {
    let to_pane = pad_pane(&to_pane, window_width, window_height);
    let from_pane = pad_pane(&from_pane, window_width, window_height);
    let to_pane = preprocess_pane(&to_pane);
    let from_pane = preprocess_pane(&from_pane);
    let (to_text, to_escapes) = parse_pane(&to_pane);
    let (from_text, from_escapes) = parse_pane(&from_pane);
    let (to_text, to_escapes) = split_vectors(&to_text, to_escapes);
    let (from_text, from_escapes) = split_vectors(&from_text, from_escapes);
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
    let mut frame: String = String::new();
    Ok(for i in 0..window_width {
        let t = Instant::now();
        frame.clear();
        fill_frame(window_width, &joined_text, &joined_escapes, &mut frame, i);

        execute!(stdout, MoveTo(0, 0),)?;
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
    stdout: &mut impl std::io::Write,
    window_width: usize,
    window_height: usize,
) -> Result<(), Error> {
    let to_pane = pad_pane(&to_pane, window_width, window_height);
    let from_pane = pad_pane(&from_pane, window_width, window_height);
    let to_pane = preprocess_pane(&to_pane);
    let from_pane = preprocess_pane(&from_pane);
    let (to_text, to_escapes) = parse_pane(&to_pane);
    let (from_text, from_escapes) = parse_pane(&from_pane);
    let (to_text, to_escapes) = split_vectors(&to_text, to_escapes);
    let (from_text, from_escapes) = split_vectors(&from_text, from_escapes);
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
    let mut frame: String = String::new();
    Ok(for i in (0..window_width).rev() {
        let t = Instant::now();
        fill_frame(window_width, &joined_text, &joined_escapes, &mut frame, i);

        execute!(stdout, MoveTo(0, 0),)?;
        stdout.write_all(frame.as_bytes())?;
        frame.clear();

        stdout.flush()?;
        let proportion = f32::sin((i as f32) / (window_width as f32) * PI);
        let delay = MAX_DELAY_US as f32 - (proportion * (MAX_DELAY_US - MIN_DELAY_US) as f32);
        let delay = (delay as u128).saturating_sub(t.elapsed().as_micros());
        sleep(Duration::from_micros(delay as u64));
    })
}

fn fill_frame(
    window_width: usize,
    lines: &Vec<String>,
    escapes: &Vec<Vec<String>>,
    frame: &mut String,
    i: usize,
) {
    let pane_height = lines.len();
    for j in 0..pane_height {
        let row = &lines[j];
        let escapes = &escapes[j];
        slice_ansi_line(frame, row, escapes, i, window_width);

        if j < pane_height - 1 {
            frame.push('\n');
        }
    }
}

fn split_vectors(text: &str, escapes: Vec<String>) -> (Vec<String>, Vec<Vec<String>>) {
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
    lines.push(current_line.clone());
    split_escapes.push(current_escapes.clone());
    (lines, split_escapes)
}

/// Update the pane to add active escapes to each new line.
fn parse_pane(pane: &str) -> (String, Vec<String>) {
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
fn pad_pane(pane: &str, width: usize, height: usize) -> String {
    let mut lines = pane
        .split("\n")
        .map(|x| pad_ansi_line(&x, width))
        .collect::<Vec<String>>();
    lines.resize(height, String::new());
    lines
        .iter()
        .map(|x| pad_ansi_line(x, width))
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
fn preprocess_pane(pane: &str) -> String {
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
                active_escapes.push_str(&seq);
            }
            result.push_str(&seq);
        } else {
            let ch = pane[pos..].chars().next().unwrap();
            result.push(ch);
            if ch == '\n' {
                result.push_str("\x1b[0m");
                result.push_str(&active_escapes);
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

#[cfg(test)]
mod sweep_tests {
    use super::*;
    /// It pads to the given width
    #[test]
    fn test_pad_pane_1() {
        let result = pad_pane("\n", 3, 2);
        assert_eq!("   \n   ", &result);
    }

    /// It does nothing if the width is less than the length
    #[test]
    fn test_pad_pane_2() {
        let result = pad_pane("   ", 0, 1);
        assert_eq!("   ", &result);
    }

    /// It adds \x1b[0m and all active escapes to the beginning of every line
    #[test]
    fn test_preprocess_pane_1() {
        let reset = "\x1b[0m";
        let bold = "\x1b[1m";
        let italics = "\x1b[2m";
        let result = preprocess_pane(&format!("{}{}\n", bold, italics));
        assert_eq!(
            format!("{}{}{}\n{}{}{}", reset, bold, italics, reset, bold, italics),
            result
        );
    }

    #[test]
    fn test_preprocess_pane_2() {
        let result = preprocess_pane("\x1b[2m\n\n");
        assert_eq!(result, "\x1b[0m\x1b[2m\n\x1b[0m\x1b[2m\n\x1b[0m\x1b[2m")
    }

    /// It stores the escapes at each character index
    #[test]
    fn test_parse_pane_1() {
        let esc = "\x1b[0m";
        let (text, escapes) = parse_pane(&format!("{}f{}o{}o\n", esc, esc, esc));
        assert_eq!("foo\n", text);
        assert_eq!(vec![esc, esc, esc, ""], escapes);
    }

    /// It discards escapes at the end
    #[test]
    fn test_parse_pane_2() {
        let esc = "\x1b[0m";
        let (text, escapes) = parse_pane(&format!("foo\n{}", esc));
        assert_eq!("foo\n", text);
        assert_eq!(vec!["", "", "", ""], escapes);
    }

    /// It splits on a newline, discarding the element at the newline index
    #[test]
    fn test_split_vectors_1() {
        let (text, escapes) = split_vectors("foo\nbar", vec![String::new(); 7]);
        assert_eq!(
            vec![vec![String::new(); 3], vec![String::new(); 3]],
            escapes
        );
        assert_eq!(vec!["foo", "bar"], text);
    }

    /// It picks up escapes before the window
    #[test]
    fn test_fill_frame_1() {
        let mut frame = String::with_capacity(9);
        fill_frame(
            3,
            &vec!["foobarbaz".to_string()],
            &vec![vec!["\x1b[0m".to_string(); 9]],
            &mut frame,
            3,
        );
        assert_eq!(frame, "\x1b[0m\x1b[0m\x1b[0m\x1b[0mb\x1b[0ma\x1b[0mr");
    }
    ///
    /// It picks up escapes before the window
    #[test]
    fn test_fill_frame_2() {
        let mut frame = String::with_capacity(9);
        fill_frame(
            2,
            &vec!["foo".to_string(), "bar".to_string(), "baz".to_string()],
            &vec![
                vec!["\x1b[0m".to_string(); 3],
                vec!["\x1b[1m".to_string(); 3],
                vec!["\x1b[2m".to_string(); 3],
            ],
            &mut frame,
            1,
        );
        let expected = vec![
            "\x1b[0m\x1b[0mo\x1b[0mo",
            "\x1b[1m\x1b[1ma\x1b[1mr",
            "\x1b[2m\x1b[2ma\x1b[2mz",
        ]
        .join("\n");
        assert_eq!(frame, expected);
    }
}
