//! 0540 PayoutSchedule: generated from compose; renders and answers its checks.

use ely_banking::{payout_schedule};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(payout_schedule().dates(vec!["APR 14".into()]).amounts(vec!["$1,204".into()]).on_cadence(move |i: &u32| said.set(format!("every {i}").into()))))
}

#[test]
fn payout_schedule_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$1,204").unwrap(), "missing {}; on screen: {:?}", "text:$1,204", app.screen().texts());
    app.press("text:MONTHLY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:every 2").unwrap(), "missing {}; on screen: {:?}", "text:said:every 2", app.screen().texts());
}
