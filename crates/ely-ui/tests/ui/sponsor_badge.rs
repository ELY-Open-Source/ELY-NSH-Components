//! 2040 SponsorBadge: generated from compose; renders and answers its checks.

use ely_media::{sponsor_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sponsor_badge().name("Ana").tier("Gold").months(14))))
}

#[test]
fn sponsor_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1 YR").unwrap(), "missing {}; on screen: {:?}", "text:1 YR", app.screen().texts());
}
