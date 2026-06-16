//! Tmux Sweep

use std::time::Instant;
#[allow(dead_code)]
#[allow(unused_imports)]
use std::{
    io::{Error, Write, stdout},
    thread::sleep,
    time::Duration,
};

use ansi_escape_sequences::ansi_regex;
use crossterm::{
    cursor::{self, MoveTo},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen},
};

use subprocess::Exec;

const PI: f32 = 3.1415;
const MIN_DELAY_US: u64 = 100; // us
const MAX_DELAY_US: u64 = 7000; // us

fn main() -> Result<(), Error> {
    let pane_1 = Exec::cmd("tmux")
        .args(&["capture-pane", "-peN"])
        .capture()?
        .stdout_str();
    let pane_2 = Exec::cmd("tmux")
        .args(&["capture-pane", "-peN", "-t:-1"])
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
    let _ = sweep(pane_1, pane_2, &mut stdout, window_width);
    Exec::cmd("tmux")
        .args(&["select-window", "-t", "1"])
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
    let to_pane = preprocess_pane(&to_pane);
    let from_pane = preprocess_pane(&from_pane);
    let pane_1: Vec<String> = from_pane
        .split("\n")
        .map(|x| pad_ansi_line(x, window_width) + "\x1b[0m")
        .collect();
    let pane_2: Vec<String> = to_pane
        .split("\n")
        .map(|x| pad_ansi_line(x, window_width) + "\x1b[0m")
        .collect();
    let mut concatenated_pane: Vec<String> = pane_1
        .iter()
        .zip(pane_2)
        .map(|(x, y)| x.to_owned() + &y)
        .collect();
    // Not sure why there's a newline at the end, but we're getting rid of it
    concatenated_pane.pop();
    let pane_height = concatenated_pane.len();
    Ok(for i in 0..window_width {
        let mut frame: Vec<String> = Vec::new();
        for j in 0..pane_height {
            let row = &concatenated_pane[j];
            frame.push(slice_ansi_line(row, i, window_width));
        }
        let frame = frame.join("\n");

        execute!(stdout, MoveTo(0, 0))?;
        stdout.write_all(frame.as_bytes())?;

        stdout.flush()?;
        let proportion = f32::sin((i as f32) / (window_width as f32) * PI);
        let delay = MAX_DELAY_US as f32 - (proportion * (MAX_DELAY_US - MIN_DELAY_US) as f32);
        sleep(Duration::from_micros(1000000));
    })
}

#[allow(dead_code)]
fn sweep_right(
    from_pane: String,
    to_pane: String,
    stdout: &mut std::io::Stdout,
    window_width: usize,
) -> Result<(), Error> {
    let to_pane = preprocess_pane(&to_pane);
    let from_pane = preprocess_pane(&from_pane);
    let pane_1: Vec<String> = from_pane
        .split("\n")
        .map(|x| pad_ansi_line(x, window_width) + "\x1b[0m")
        .collect();
    let pane_2: Vec<String> = to_pane
        .split("\n")
        .map(|x| pad_ansi_line(x, window_width) + "\x1b[0m")
        .collect();
    let mut concatenated_pane: Vec<String> = pane_2
        .iter()
        .zip(pane_1)
        .map(|(x, y)| x.to_owned() + &y)
        .collect();
    // Not sure why there's a newline at the end, but we're getting rid of it
    concatenated_pane.pop();
    let pane_height = concatenated_pane.len();
    Ok(for i in 0..window_width {
        let mut frame: Vec<String> = Vec::new();
        for j in 0..pane_height {
            let row = &concatenated_pane[j];
            frame.push(slice_ansi_line(row, window_width - i, window_width));
        }
        execute!(stdout, MoveTo(0, 0))?;
        stdout.write_all(frame.join("\n").as_bytes())?;
        stdout.flush()?;
        let proportion = f32::sin((i as f32) / (window_width as f32) * PI);
        let delay = MAX_DELAY_US as f32 - (proportion * (MAX_DELAY_US - MIN_DELAY_US) as f32);
        sleep(Duration::from_micros(delay as u64));
    })
}

fn preprocess_pane(pane: &str) -> String {
    let mut pos = 0;
    let mut result = String::new();
    let ansi_re = ansi_regex(None);
    let mut active_escapes = String::new();
    while pos < pane.len() {
        if let Some(m) = ansi_re.find_at(pane, pos) {
            if m.start() == pos {
                let seq = &pane[m.start()..m.end()];
                match seq {
                    "\u{1b}[0m" => active_escapes.clear(),
                    _ => active_escapes.push_str(m.as_str()),
                }
                result.push_str(seq);
                pos = m.end();
                continue;
            }
        }
        let ch = pane[pos..].chars().next().unwrap();
        result.push(ch);
        pos += ch.len_utf8();
        if ch == '\n' {
            result.push_str(&active_escapes);
        }
    }
    result
}

fn slice_ansi_line(line: &str, start: usize, len: usize) -> String {
    //let ansi_re = ansi_escape_sequences::ansi_regex(None);
    // Regex matches ANSI escape sequences

    let mut result = String::new();
    let mut visible_idx = 0;
    let mut pending_escapes = String::new(); // escapes not yet emitted

    // We'll work on the raw string, finding escape seqs and chars
    //let mut match_iter = ansi_re.find_iter(line);
    //let mut next_match = match_iter.next();
    let mut pos = 0;
    while pos < line.len() {
        if line[pos..].starts_with("\u{1b}") {
            let mut seq = String::new();
            let mut ch = line[pos..].chars().next().unwrap();
            while ch != 'm' {
                seq.push(ch);
                pos += 1;
                ch = line[pos..].chars().next().unwrap();
            }
            seq.push(ch);
            pos += 1;
            if seq == "\u{1b}[0m" {
                pending_escapes.clear();
            }
            if visible_idx >= start && visible_idx < start + len {
                result.push_str(&seq);
            } else {
                // Accumulate so we can emit when we enter the window
                pending_escapes.push_str(&seq);
            }
            continue;
        }
        // It's a visible character
        let ch = line[pos..].chars().next().unwrap();
        if visible_idx >= start && visible_idx < start + len {
            if !pending_escapes.is_empty() {
                result.push_str(&pending_escapes);
                pending_escapes.clear();
            }
            result.push(ch);
        }
        visible_idx += 1;
        pos += ch.len_utf8();
    }

    // Always reset at end so colors don't bleed into next line
    if !result.is_empty() {
        result.push_str("\u{1b}[0m");
    }
    result
}

fn visible_len(s: &str) -> usize {
    let ansi_re = ansi_escape_sequences::ansi_regex(None);
    let stripped = ansi_re.replace_all(s, "");
    stripped.chars().count()
}

fn pad_ansi_line(s: &str, width: usize) -> String {
    let vlen = visible_len(s);
    if vlen < width {
        format!("{}{}", s, " ".repeat(width - vlen))
    } else {
        s.to_string()
    }
}
