//! 2047 ExclusiveContentBadge: generated from compose; renders and answers its checks.

use ely_media::{exclusive_content_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(exclusive_content_badge().tier("Gold"))))
}

#[test]
fn exclusive_content_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/gold/i").unwrap(), "missing {}; on screen: {:?}", "text:/gold/i", app.screen().texts());
}
