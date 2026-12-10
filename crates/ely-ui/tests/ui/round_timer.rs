//! 2087 RoundTimer: generated from compose; renders and answers its checks.

use ely_game::{round_timer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(round_timer().seconds(8).round(2).rounds(5))))
}

#[test]
fn round_timer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/0:08/").unwrap(), "missing {}; on screen: {:?}", "label:/0:08/", app.screen().texts());
    assert!(app.screen().matches("text:Final seconds!").unwrap(), "missing {}; on screen: {:?}", "text:Final seconds!", app.screen().texts());
}
