//! 2201 InterlockStatus: generated from compose; renders and answers its checks.

use ely_industry::{interlock_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(interlock_status().name("Start permit").conditions(vec!["Guard closed".into(), "Oil pressure".into()]).met(vec![0]))))
}

#[test]
fn interlock_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Guard closed Met/").unwrap(), "missing {}; on screen: {:?}", "label:/Guard closed Met/", app.screen().texts());
    assert!(app.screen().matches("text:Start blocked until all interlock conditions are met.").unwrap(), "missing {}; on screen: {:?}", "text:Start blocked until all interlock conditions are met.", app.screen().texts());
}
