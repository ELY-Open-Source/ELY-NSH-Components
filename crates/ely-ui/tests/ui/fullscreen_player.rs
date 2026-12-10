//! 1369 FullscreenPlayer: generated from compose; renders and answers its checks.

use ely_audio::{fullscreen_player};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fullscreen_player().title("Night Drive").artist("Halden").peaks(vec![0.4, 0.9]))))
}

#[test]
fn fullscreen_player_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/NIGHT DRIVE/i").unwrap(), "missing {}; on screen: {:?}", "text:/NIGHT DRIVE/i", app.screen().texts());
}
