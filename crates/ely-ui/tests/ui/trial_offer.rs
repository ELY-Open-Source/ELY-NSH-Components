//! 2048 TrialOffer: generated from compose; renders and answers its checks.

use ely_media::{trial_offer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trial_offer().days(14).price("$5").on_start(move || said.set("start".into())))))
}

#[test]
fn trial_offer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START TRIAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:start").unwrap(), "missing {}; on screen: {:?}", "text:said:start", app.screen().texts());
}
