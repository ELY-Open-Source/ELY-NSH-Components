//! 2086 Scoreboard: generated from compose; renders and answers its checks.

use ely_game::{scoreboard};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scoreboard().teams(vec!["Red".into(), "Blue".into()]).scores(vec![12, 9]))))
}

#[test]
fn scoreboard_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:12").unwrap(), "missing {}; on screen: {:?}", "text:12", app.screen().texts());
    assert!(app.screen().matches("text:KILLS").unwrap(), "missing {}; on screen: {:?}", "text:KILLS", app.screen().texts());
}
