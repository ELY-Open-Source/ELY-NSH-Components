//! 0448 RestrictedListBadge: generated from compose; renders and answers its checks.

use ely_finance::{restricted_list_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(restricted_list_badge().reason("Pending deal.")))
}

#[test]
fn restricted_list_badge_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:RESTRICTED").unwrap(), "missing {}; on screen: {:?}", "text:RESTRICTED", app.screen().texts());
}
