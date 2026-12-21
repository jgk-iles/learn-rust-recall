//! Drawing the study screen. A pure function of the [`App`].

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout};
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph, Wrap};

use super::app::App;

pub fn draw(frame: &mut Frame, app: &App) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let (pos, total) = app.progress();
    let title = match app.current() {
        Some(c) => format!(" Recall · {} · {pos}/{total}", c.deck),
        None => " Recall · done".to_string(),
    };
    frame.render_widget(Line::from(title).bold(), header);

    let (text, keys) = match app.current() {
        Some(c) if app.is_revealed() => (
            vec![
                Line::from(c.card.front.clone()).bold(),
                Line::from(""),
                Line::from(c.card.back.clone()),
            ],
            " 1 Again  2 Hard  3 Good  4 Easy   u undo  q quit",
        ),
        Some(c) => (
            vec![Line::from(c.card.front.clone()).bold()],
            " Space reveal   u undo  q quit",
        ),
        None => {
            let s = app.stats();
            (
                vec![
                    Line::from("Session complete").bold(),
                    Line::from(""),
                    Line::from(format!(
                        "Reviewed {}, passed {} ({:.0}%)",
                        s.reviewed,
                        s.passed(),
                        s.percent_passed()
                    )),
                ],
                " u undo  q quit",
            )
        }
    };
    let card = Paragraph::new(text)
        .block(Block::bordered())
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    frame.render_widget(card, body);
    frame.render_widget(Line::from(keys).dim(), footer);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::KeyCode;
    use recall_core::{Card, StoredCard};

    fn screen(app: &App) -> String {
        let mut terminal = Terminal::new(TestBackend::new(50, 8)).unwrap();
        terminal.draw(|f| draw(f, app)).unwrap();
        let buffer = terminal.backend().buffer();
        buffer
            .content()
            .chunks(buffer.area.width as usize)
            .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn shows_the_back_only_when_revealed() {
        let mut app = App::new(vec![StoredCard {
            id: 1,
            deck: "spanish".into(),
            card: Card::new("hola", "hello"),
            state: None,
        }]);
        let before = screen(&app);
        assert!(before.contains("spanish · 1/1"));
        assert!(before.contains("hola"));
        assert!(!before.contains("hello"));

        app.handle(KeyCode::Char(' '));
        assert!(screen(&app).contains("hello"));

        app.handle(KeyCode::Char('3'));
        assert!(screen(&app).contains("passed 1 (100%)"));
    }
}
