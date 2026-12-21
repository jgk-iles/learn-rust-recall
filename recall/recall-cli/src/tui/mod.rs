//! The full-screen study interface: `recall study --tui`.

mod app;
mod ui;

use anyhow::Result;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use recall_core::{Author, Clock, Scheduler, SessionStats, Store, StoredCard, review};

use app::{Action, App};

/// Run a session until the user quits. Every rating is saved as soon as it
/// is made, so quitting early (or crashing) loses nothing.
pub fn run(
    store: &mut Store,
    scheduler: &dyn Scheduler,
    clock: &dyn Clock,
    cards: Vec<StoredCard>,
) -> Result<SessionStats> {
    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, store, scheduler, clock, App::new(cards));
    ratatui::restore();
    result
}

fn event_loop(
    terminal: &mut ratatui::DefaultTerminal,
    store: &mut Store,
    scheduler: &dyn Scheduler,
    clock: &dyn Clock,
    mut app: App,
) -> Result<SessionStats> {
    loop {
        terminal.draw(|frame| ui::draw(frame, &app))?;
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }
        match app.handle(key.code) {
            Action::None => {}
            Action::Rate(id, rating) => {
                // Read the card fresh: an undo may have changed its state.
                let card = store.card(id)?;
                let state = review(scheduler, card.state.as_ref(), rating, clock.now());
                store.record_review(id, rating, state, &Author::User)?;
            }
            Action::Undo => {
                store.undo()?;
            }
            Action::Quit => return Ok(app.stats()),
        }
    }
}
