//! A large `HH:MM` clock drawn with half-block characters.

use std::time::Duration;

use jiff::civil::{DateTime, Time};
use ratatui::Frame as Canvas;
use ratatui::layout::{Alignment, Constraint, Rect, Size};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

const DIGITS: [[&str; 5]; 10] = [
    ["###", "# #", "# #", "# #", "###"],
    ["  #", "  #", "  #", "  #", "  #"],
    ["###", "  #", "###", "#  ", "###"],
    ["###", "  #", "###", "  #", "###"],
    ["# #", "# #", "###", "  #", "  #"],
    ["###", "#  ", "###", "  #", "###"],
    ["###", "#  ", "###", "# #", "###"],
    ["###", "  #", "  #", "  #", "  #"],
    ["###", "# #", "###", "# #", "###"],
    ["###", "# #", "###", "  #", "###"],
];
const COLON: [&str; 5] = [" ", "#", " ", "#", " "];
const FACE_WIDTH: u16 = 17;
const FACE_HEIGHT: u16 = 5;
// A blank row, the date and a note sit under the digits.
const CAPTION_ROWS: u16 = 3;

/// The dots of `HH:MM`, one string per dot row, `#` where a dot is lit.
fn face(time: Time) -> [String; 5] {
    let text = format!("{:02}:{:02}", time.hour(), time.minute());
    std::array::from_fn(|row| {
        let glyphs = text.chars().map(|character| match character.to_digit(10) {
            Some(digit) => DIGITS[digit as usize][row],
            None => COLON[row],
        });
        glyphs.collect::<Vec<_>>().join(" ")
    })
}

/// The terminal rows of a clock face at `size`.
///
/// A dot spans `size` columns and `size` half rows, so each step of `size`
/// adds 17 columns and two and a half rows.
fn rows(time: Time, size: u16) -> Vec<String> {
    let dots = face(time);
    let lit = |half_row: u16, column: usize| {
        dots.get(usize::from(half_row / size))
            .is_some_and(|line| line.as_bytes()[column] == b'#')
    };
    (0..(FACE_HEIGHT * size).div_ceil(2))
        .map(|row| {
            (0..usize::from(FACE_WIDTH))
                .map(|column| {
                    let block = match (lit(2 * row, column), lit(2 * row + 1, column)) {
                        (true, true) => "█",
                        (true, false) => "▀",
                        (false, true) => "▄",
                        (false, false) => " ",
                    };
                    block.repeat(usize::from(size))
                })
                .collect()
        })
        .collect()
}

/// The largest clock size that fits `area` with the lines under the digits.
pub fn largest_size_in(area: Size) -> u16 {
    let by_width = area.width / FACE_WIDTH;
    let by_height = 2 * area.height.saturating_sub(CAPTION_ROWS) / FACE_HEIGHT;
    by_width.min(by_height).max(1)
}

/// How long the clock face for `now` stays correct.
pub fn until_next_minute(now: Time) -> Duration {
    let elapsed = Duration::new(
        now.second().unsigned_abs().into(),
        now.subsec_nanosecond().unsigned_abs(),
    );
    Duration::from_secs(60).saturating_sub(elapsed)
}

/// Paints `now` in the middle of `area`, at `size` or the largest size that fits.
///
/// The date goes under the digits, and `note` under the date.
pub fn draw(canvas: &mut Canvas, area: Rect, size: u16, now: DateTime, note: &str) {
    let size = size.clamp(1, largest_size_in(area.as_size()));
    let mut lines: Vec<Line> = rows(now.time(), size)
        .into_iter()
        .map(|row| Line::styled(row, Style::new().fg(Color::Green)))
        .collect();
    lines.push(Line::raw(""));
    lines.push(Line::raw(now.strftime("%A %Y-%m-%d").to_string()));
    lines.push(Line::styled(note, Style::new().add_modifier(Modifier::DIM)));
    let place = area.centered_vertically(Constraint::Length(lines.len() as u16));
    canvas.render_widget(Paragraph::new(lines).alignment(Alignment::Center), place);
}

#[cfg(test)]
mod tests {
    use jiff::civil::{date, time};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;

    #[test]
    fn size_one_packs_two_dot_rows_into_each_terminal_row() {
        assert_eq!(
            rows(time(12, 34, 0, 0), 1),
            [
                "  █ ▀▀█ ▄ ▀▀█ █ █",
                "  █ █▀▀ ▄ ▀▀█ ▀▀█",
                "  ▀ ▀▀▀   ▀▀▀   ▀"
            ]
        );
    }

    #[test]
    fn each_size_step_adds_17_columns_and_half_rows() {
        for (size, height) in [(1, 3), (2, 5), (3, 8), (4, 10)] {
            let rows = rows(time(8, 5, 0, 0), size);
            assert_eq!(rows.len(), height);
            for row in rows {
                assert_eq!(row.chars().count(), usize::from(17 * size));
            }
        }
    }

    #[test]
    fn size_two_draws_whole_blocks() {
        let rows = rows(time(0, 0, 0, 0), 2);
        assert_eq!(&rows[0][.."██████".len()], "██████");
        assert!(
            rows.concat()
                .chars()
                .all(|block| block == '█' || block == ' ')
        );
    }

    #[test]
    fn the_largest_size_leaves_room_for_the_date() {
        assert_eq!(largest_size_in(Size::new(78, 18)), 4);
        assert_eq!(largest_size_in(Size::new(80, 24)), 4);
        assert_eq!(largest_size_in(Size::new(200, 12)), 3);
        assert_eq!(largest_size_in(Size::new(200, 60)), 11);
        assert_eq!(largest_size_in(Size::new(10, 2)), 1);
    }

    #[test]
    fn the_face_is_redrawn_when_the_minute_turns() {
        assert_eq!(
            until_next_minute(time(7, 59, 0, 0)),
            Duration::from_secs(60)
        );
        assert_eq!(
            until_next_minute(time(7, 59, 59, 250_000_000)),
            Duration::from_millis(750)
        );
    }

    #[test]
    fn an_oversized_clock_shrinks_to_the_area_and_shows_the_date_and_note() {
        let mut terminal = Terminal::new(TestBackend::new(40, 9)).unwrap();
        let now = date(2026, 12, 2).at(23, 7, 0, 0);
        terminal
            .draw(|canvas| draw(canvas, canvas.area(), 9, now, "Alarm 06:45"))
            .unwrap();
        let screen = terminal.backend().to_string();
        let top = format!("   {}", rows(now.time(), 2)[0]);
        assert!(screen.contains(&top), "{screen}");
        assert!(screen.contains("Wednesday 2026-12-02"));
        assert!(screen.contains("Alarm 06:45"));
    }
}
