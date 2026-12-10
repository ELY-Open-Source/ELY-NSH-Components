//! 0679 BadgeRibbon: generated from compose; renders and answers its checks.

use ely_commerce::{badge_ribbon};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(badge_ribbon().alt("LAMP").ribbon("BEST SELLER").badges(vec!["NEW".into(), "-20%".into()])))
}

#[test]
fn badge_ribbon_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-20%").unwrap(), "missing {}; on screen: {:?}", "text:-20%", app.screen().texts());
}
