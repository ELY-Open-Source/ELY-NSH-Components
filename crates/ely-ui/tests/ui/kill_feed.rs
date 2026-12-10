//! 2085 KillFeed: generated from compose; renders and answers its checks.

use ely_game::{kill_feed};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(kill_feed().lines(vec![vec!["Ana".into(), "Bo".into(), "Bow".into()]]))))
}

#[test]
fn kill_feed_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/ANA/").unwrap(), "missing {}; on screen: {:?}", "text:/ANA/", app.screen().texts());
    assert!(app.screen().matches("text:/BOW/").unwrap(), "missing {}; on screen: {:?}", "text:/BOW/", app.screen().texts());
}
