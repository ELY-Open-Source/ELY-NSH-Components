//! 1498 ProducerNotes: generated from compose; renders and answers its checks.

use ely_video::{producer_notes};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(producer_notes().notes("Cue guest at 12:30.").live(true))))
}

#[test]
fn producer_notes_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/cue guest/i").unwrap(), "missing {}; on screen: {:?}", "text:/cue guest/i", app.screen().texts());
}
