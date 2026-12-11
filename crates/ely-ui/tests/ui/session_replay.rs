//! 2636 SessionReplay: generated from compose; renders and answers its checks.

use ely_ai::{session_replay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(session_replay().authors(vec!["User".into(), "Agent".into()]).messages(vec!["Book a seat".into(), "Booked 12A".into()]).stamps(vec![2.0, 9.0]).duration(12.0))))
}

#[test]
fn session_replay_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Booked 12A").unwrap(), "missing {}; on screen: {:?}", "text:Booked 12A", app.screen().texts());
}
