//! 2131 MatchmakingStatus: generated from compose; renders and answers its checks.

use ely_game::{matchmaking_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(matchmaking_status().searched(75).mode("Duo").region("EU").on_cancel(move || said.set("cancel".into())))))
}

#[test]
fn matchmaking_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/1:15/").unwrap(), "missing {}; on screen: {:?}", "label:/1:15/", app.screen().texts());
    app.press("text:CANCEL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cancel").unwrap(), "missing {}; on screen: {:?}", "text:said:cancel", app.screen().texts());
}
