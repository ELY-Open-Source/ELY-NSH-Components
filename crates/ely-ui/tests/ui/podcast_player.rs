//! 1657 PodcastPlayer: generated from compose; renders and answers its checks.

use ely_car::{podcast_player};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(podcast_player().title("Episode 12").show("Road Notes").speed(1.0))))
}

#[test]
fn podcast_player_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/episode 12/i").unwrap(), "missing {}; on screen: {:?}", "text:/episode 12/i", app.screen().texts());
}
