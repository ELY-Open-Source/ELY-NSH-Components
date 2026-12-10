//! 1941 EncryptionBadge: generated from compose; renders and answers its checks.

use ely_social::{encryption_badge};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(encryption_badge().on_learn(move || said.set("learn".into())))))
}

#[test]
fn encryption_badge_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Learn how encryption works").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:learn").unwrap(), "missing {}; on screen: {:?}", "text:said:learn", app.screen().texts());
}
