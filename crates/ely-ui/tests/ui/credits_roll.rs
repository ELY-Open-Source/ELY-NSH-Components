//! 2104 CreditsRoll: generated from compose; renders and answers its checks.

use ely_game::{credits_roll};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(credits_roll().studio("ELY").roles(vec!["Art".into()]).people(vec!["Mara".into()]).on_skip(move || said.set("skip".into())))))
}

#[test]
fn credits_roll_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SKIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:skip").unwrap(), "missing {}; on screen: {:?}", "text:said:skip", app.screen().texts());
}
