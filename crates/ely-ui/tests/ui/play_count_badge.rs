//! 2013 PlayCountBadge: generated from compose; renders and answers its checks.

use ely_media::{play_count_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(play_count_badge().plays(12500))))
}

#[test]
fn play_count_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:12.5K").unwrap(), "missing {}; on screen: {:?}", "text:12.5K", app.screen().texts());
}
