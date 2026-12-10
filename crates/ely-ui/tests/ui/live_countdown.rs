//! 1497 LiveCountdown: generated from compose; renders and answers its checks.

use ely_video::{live_countdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(live_countdown().title("Harbour Talk").target(1.0).on_start(move || said.set("start".into())))))
}

#[test]
fn live_countdown_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ON AIR").unwrap(), "missing {}; on screen: {:?}", "text:ON AIR", app.screen().texts());
    app.press("text:START NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start").unwrap(), "missing {}; on screen: {:?}", "text:said:start", app.screen().texts());
}
