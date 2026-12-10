//! 1114 TrialCountdown: generated from compose; renders and answers its checks.

use ely_saas::{trial_countdown};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trial_countdown().starts(0.0).ends(1.0).plan("Business").on_upgrade(move || said.set("upgrade".into()))))
}

#[test]
fn trial_countdown_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:EXPIRED").unwrap(), "missing {}; on screen: {:?}", "text:EXPIRED", app.screen().texts());
    app.press("text:UPGRADE NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:upgrade").unwrap(), "missing {}; on screen: {:?}", "text:said:upgrade", app.screen().texts());
}
