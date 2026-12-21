//! Drawing the study screen with ratatui.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph, Wrap};

use crate::app::App;

/// Three rows: a one-line header, the card in a bordered box, and a
/// one-line footer of keys.
///
/// - Header: `Recall 1/2` while studying (position counts from 1), `Recall
///   done` at the end.
/// - Box: the front; once revealed, the front, a blank line and the back;
///   at the end, `Passed N of M`.
/// - Footer: `Space reveal  q quit` while hidden, `1 Again  2 Hard  3 Good
///   4 Easy  q quit` while revealed, `u undo  q quit` at the end.
pub fn draw(frame: &mut Frame, app: &App) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    // ✂ build the header text, the lines for the box and the footer text, then render all three
    let (title, lines, keys) = match app.current() {
        Some(card) if app.revealed => (
            format!("Recall {}/{}", app.pos + 1, app.cards.len()),
            vec![
                Line::from(card.front.clone()).bold(),
                Line::from(""),
                Line::from(card.back.clone()),
            ],
            "1 Again  2 Hard  3 Good  4 Easy  q quit",
        ),
        Some(card) => (
            format!("Recall {}/{}", app.pos + 1, app.cards.len()),
            vec![Line::from(card.front.clone()).bold()],
            "Space reveal  q quit",
        ),
        None => (
            "Recall done".to_string(),
            vec![Line::from(format!(
                "Passed {} of {}",
                app.passed(),
                app.ratings.len()
            ))],
            "u undo  q quit",
        ),
    };
    frame.render_widget(Line::from(title).bold(), header);
    frame.render_widget(
        Paragraph::new(lines)
            .block(Block::bordered())
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        body,
    );
    frame.render_widget(Line::from(keys).dim(), footer);
    // ✂ end
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Card;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::KeyCode;

    /// Draw into an in-memory terminal and return its rows as text.
    fn screen(app: &App) -> Vec<String> {
        let mut terminal = Terminal::new(TestBackend::new(44, 7)).unwrap();
        terminal.draw(|f| draw(f, app)).unwrap();
        let buffer = terminal.backend().buffer();
        buffer
            .content()
            .chunks(buffer.area.width as usize)
            .map(|row| {
                row.iter()
                    .map(|c| c.symbol())
                    .collect::<String>()
                    .trim_end()
                    .to_string()
            })
            .collect()
    }

    #[test]
    fn hidden_then_revealed() {
        let mut app = App::new(vec![Card::new(1, "hola", "hello")]);
        let rows = screen(&app);
        assert_eq!(rows[0], "Recall 1/1");
        assert!(rows[1].starts_with('┌'));
        assert!(rows.iter().any(|r| r.contains("hola")));
        assert!(!rows.iter().any(|r| r.contains("hello")));
        assert_eq!(rows[6], "Space reveal  q quit");

        app.handle(KeyCode::Char(' '));
        let rows = screen(&app);
        assert!(rows.iter().any(|r| r.contains("hello")));
        assert!(rows[6].starts_with("1 Again"));
    }

    #[test]
    fn done() {
        let mut app = App::new(vec![Card::new(1, "hola", "hello")]);
        app.handle(KeyCode::Char(' '));
        app.handle(KeyCode::Char('3'));
        let rows = screen(&app);
        assert_eq!(rows[0], "Recall done");
        assert!(rows.iter().any(|r| r.contains("Passed 1 of 1")));
    }
}
