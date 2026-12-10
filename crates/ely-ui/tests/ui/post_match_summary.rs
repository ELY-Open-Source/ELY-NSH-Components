//! 2140 PostMatchSummary: generated from compose; renders and answers its checks.

use ely_game::{post_match_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(post_match_summary().won(true).score("13–9").on_again(move || said.set("again".into())))))
}

#[test]
fn post_match_summary_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/Victory/i").unwrap(), "missing {}; on screen: {:?}", "text:/Victory/i", app.screen().texts());
    app.press("text:PLAY AGAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:again").unwrap(), "missing {}; on screen: {:?}", "text:said:again", app.screen().texts());
}
