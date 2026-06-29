//! Utility methods for tmux animations
const PI: f32 = 3.1415;

/// Pads the pane to the specified number of characters and lines.
pub fn pad_pane(pane: &str, width: usize, height: usize) -> String {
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

fn pad_ansi_line(s: &str, width: usize) -> String {
    let vlen = visible_len(s);
    if vlen < width {
        format!("{}{}", s, " ".repeat(width - vlen))
    } else {
        s.to_string()
    }
}

fn visible_len(s: &str) -> usize {
    let ansi_re = ansi_escape_sequences::ansi_regex(None);
    let stripped = ansi_re.replace_all(s, "");
    stripped.chars().count()
}

/// Get a sine wave of frame delays summing to the animation length
pub fn get_frame_delays_us(num_frames: usize, animation_length_us: f32) -> Vec<usize> {
    let mut weights = Vec::with_capacity(num_frames);
    for i in 0..num_frames {
        let sine = 1.0 - f32::sin((i as f32) / (num_frames as f32) * PI);
        weights.push(sine.powf(0.5));
    }
    let total_weight: f32 = weights.iter().sum();
    let delays: Vec<usize> = weights
        .iter()
        .map(|x| ((x / total_weight) * animation_length_us) as usize)
        .collect();
    delays
}
