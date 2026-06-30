//! fizz.rs

use std::{
    io::Error,
    thread::sleep,
    time::{Duration, Instant},
};

use anstyle_parse::{DefaultCharAccumulator, Parser, Perform};
use crossterm::{
    cursor::MoveTo,
    execute, queue,
    style::{Print, ResetColor, SetBackgroundColor},
};
use rand::seq::SliceRandom;

use crate::utils::{get_frame_delays_us, pad_pane};

/// Main fizz animation function
pub fn fizz(
    _from_pane: String,
    to_pane: String,
    stdout: &mut impl std::io::Write,
    window_width: usize,
    window_height: usize,
    animation_length_us: f32,
) -> Result<(), Error> {
    let to_pane = pad_pane(&to_pane, window_width, window_height);

    let (to_pane_chars, to_pane_escapes) = parse_pane(&to_pane);
    let num_frames = window_width * window_height * 2;
    let out_indices = get_random_indices(window_width, window_height);
    let in_indices = get_random_indices(window_width, window_height);
    let delays = get_frame_delays_us(num_frames, animation_length_us);
    let mut delay_idx = 0;
    execute!(stdout, ResetColor)?;
    for (x, y) in out_indices {
        let t = Instant::now();
        queue!(
            stdout,
            MoveTo(x, y),
            SetBackgroundColor(crossterm::style::Color::DarkGrey),
            Print(" ")
        )?;
        stdout.flush()?;

        let delay = (delays[delay_idx] as u128).saturating_sub(t.elapsed().as_micros());
        delay_idx += 1;
        sleep(Duration::from_micros(delay as u64));
    }
    for (x, y) in in_indices {
        let t = Instant::now();
        queue!(
            stdout,
            MoveTo(x, y),
            Print(&to_pane_escapes[y as usize][x as usize]),
            Print(to_pane_chars[y as usize][x as usize]),
            Print("\r"),
        )?;
        stdout.flush()?;

        let delay = (delays[delay_idx] as u128).saturating_sub(t.elapsed().as_micros());
        delay_idx += 1;
        sleep(Duration::from_micros(delay as u64));
    }
    Ok(())
}

fn parse_pane(pane: &str) -> (Vec<Vec<char>>, Vec<Vec<String>>) {
    let mut performer = Performer::default();
    let mut parser = Parser::<DefaultCharAccumulator>::new();
    for c in pane.bytes() {
        parser.advance(&mut performer, c);
    }
    (performer.chars, performer.escapes)
}

/// Returns random combinations of (x, y)
fn get_random_indices(window_width: usize, window_height: usize) -> Vec<(u16, u16)> {
    let mut rng = rand::rng();
    let mut indices: Vec<(u16, u16)> = (0..window_width as u16)
        .flat_map(|x| (0..window_height as u16).map(move |y| (x, y)))
        .collect();
    indices.shuffle(&mut rng);
    indices
}

struct Performer {
    chars: Vec<Vec<char>>,
    escapes: Vec<Vec<String>>,
    active_escapes: String,
}

impl Default for Performer {
    fn default() -> Self {
        Self {
            chars: vec![vec![]],
            escapes: vec![vec![]],
            active_escapes: Default::default(),
        }
    }
}

impl Perform for Performer {
    fn execute(&mut self, byte: u8) {
        match byte as char {
            '\n' => {
                self.chars.push(Vec::new());
                self.escapes.push(Vec::new());
            }
            _ => {
                print!("Unexpected character: {byte}")
            }
        }
    }

    fn hook(
        &mut self,
        _params: &anstyle_parse::Params,
        _intermediates: &[u8],
        _ignore: bool,
        _action: u8,
    ) {
    }

    fn put(&mut self, _byte: u8) {}

    fn unhook(&mut self) {}

    fn osc_dispatch(&mut self, _params: &[&[u8]], _bell_terminated: bool) {}

    fn csi_dispatch(
        &mut self,
        params: &anstyle_parse::Params,
        intermediates: &[u8],
        ignore: bool,
        action: u8,
    ) {
        if ignore {
            return;
        }
        let mut seq = String::from("\x1b[");
        let mut first_param = true;
        for subparams in params.iter() {
            if !first_param {
                seq.push(';');
            }
            first_param = false;

            let mut first_sub = true;
            for &value in subparams {
                if !first_sub {
                    seq.push(':');
                }
                first_sub = false;
                seq.push_str(&value.to_string());
            }
        }

        for &b in intermediates {
            seq.push(b as char)
        }

        seq.push(action as char);

        self.active_escapes.push_str(&seq);
    }

    fn esc_dispatch(&mut self, _intermediates: &[u8], _ignore: bool, _byte: u8) {}

    fn print(&mut self, c: char) {
        self.chars.last_mut().unwrap().push(c);
        self.escapes
            .last_mut()
            .unwrap()
            .push(self.active_escapes.clone());
    }
}

#[cfg(test)]
mod fizz_tests {
    use super::*;

    #[test]
    fn test_parse_pane_1() {
        let (chars, escapes) = parse_pane("\x1b[2ma\n\x1b[1mb");
        assert_eq!(chars[0][0], 'a');
        assert_eq!(chars[1][0], 'b');
        assert_eq!(escapes[0][0], "\x1b[2m");
        assert_eq!(escapes[1][0], "\x1b[2m\x1b[1m");
    }

    #[test]
    fn test_get_random_indices_1() {
        let indices = get_random_indices(10, 10);
        let max_x = indices.iter().map(|(x, y)| x).max().unwrap();
        let max_y = indices.iter().map(|(x, y)| y).max().unwrap();
        assert!(*max_x == 9);
        assert!(*max_y == 9);
    }
}
