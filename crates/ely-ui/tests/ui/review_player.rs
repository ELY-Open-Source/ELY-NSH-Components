//! 1463 ReviewPlayer: generated from compose; renders and answers its checks.

use ely_video::{review_player};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(review_player().title("Harbour v3").speed(1.0))))
}

#[test]
fn review_player_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/harbour v3/i").unwrap(), "missing {}; on screen: {:?}", "text:/harbour v3/i", app.screen().texts());
}
