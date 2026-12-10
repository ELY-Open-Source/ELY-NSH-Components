//! 1891 VerifiedBadge: generated from compose; renders and answers its checks.

use ely_social::{verified_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(verified_badge().kind(1).since("March 2025"))))
}

#[test]
fn verified_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BUSINESS").unwrap(), "missing {}; on screen: {:?}", "text:BUSINESS", app.screen().texts());
}
