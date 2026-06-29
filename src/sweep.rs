//! Sweep animation

use std::{
    io::Error,
    thread::sleep,
    time::{Duration, Instant},
};

use crate::utils::{get_frame_delays_us, pad_pane};

/// The direction of the sweep
pub enum SweepDirection {
    /// Left
    Left,

    /// Right
    Right,
}

/// The main sweep animation function
pub fn sweep(
    from_pane: String,
    to_pane: String,
    stdout: &mut impl std::io::Write,
    window_width: usize,
    window_height: usize,
    animation_length_us: f32,
    sweep_direction: SweepDirection,
) -> Result<(), Error> {
    let to_pane = pad_pane(&to_pane, window_width, window_height);
    let from_pane = pad_pane(&from_pane, window_width, window_height);
    let to_pane = preprocess_pane(&to_pane);
    let from_pane = preprocess_pane(&from_pane);
    let (to_text, to_escapes) = parse_pane(&to_pane);
    let (from_text, from_escapes) = parse_pane(&from_pane);
    let (to_text, to_escapes) = split_vectors(&to_text, to_escapes);
    let (from_text, from_escapes) = split_vectors(&from_text, from_escapes);
    let joined_text = match sweep_direction {
        SweepDirection::Left => from_text
            .iter()
            .zip(to_text)
            .map(|(x, y)| x.to_owned() + &y)
            .collect::<Vec<String>>(),
        SweepDirection::Right => to_text
            .iter()
            .zip(from_text)
            .map(|(x, y)| x.to_owned() + &y)
            .collect::<Vec<String>>(),
    };
    let joined_escapes: Vec<Vec<String>> = match sweep_direction {
        SweepDirection::Left => from_escapes
            .iter()
            .zip(to_escapes)
            .map(|(x, y)| {
                let mut x = x.clone();
                x.extend_from_slice(&y);
                x
            })
            .collect(),
        SweepDirection::Right => to_escapes
            .iter()
            .zip(from_escapes)
            .map(|(x, y)| {
                let mut x = x.clone();
                x.extend_from_slice(&y);
                x
            })
            .collect(),
    };
    let delays_us = get_frame_delays_us(window_width, animation_length_us);
    let steps: Vec<usize> = match sweep_direction {
        SweepDirection::Left => (0..window_width).collect(),
        SweepDirection::Right => (0..window_width).rev().collect(),
    };
    let joined_text = joined_text
        .iter()
        .map(|x| x.chars().collect())
        .collect::<Vec<Vec<char>>>();
    let mut frame: String = String::new();
    for i in steps {
        let t = Instant::now();
        frame.clear();
        frame.push_str("\x1b[H");
        fill_frame(window_width, &joined_text, &joined_escapes, &mut frame, i);

        stdout.write_all(frame.as_bytes())?;
        let delay = (delays_us[i] as u128).saturating_sub(t.elapsed().as_micros());
        sleep(Duration::from_micros(delay as u64));
    }
    Ok(())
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

fn fill_frame(
    window_width: usize,
    lines: &Vec<Vec<char>>,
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

fn slice_ansi_line(
    buffer: &mut String,
    text: &Vec<char>,
    escapes: &Vec<String>,
    start: usize,
    len: usize,
) {
    for i in 0..start + len {
        buffer.push_str(&escapes[i]);
        if i >= start {
            let ch = text[i];
            buffer.push(ch);
        }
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
            &vec!["foobarbaz".chars().collect()],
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
            &vec![
                "foo".chars().collect(),
                "bar".chars().collect(),
                "baz".chars().collect(),
            ],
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

    #[test]
    fn get_frame_delays_1() {
        let delays = get_frame_delays_us(20, 200.0);
        assert!(delays[10] < delays[0]);
        assert!(delays[10] < delays[19]);
    }
}
