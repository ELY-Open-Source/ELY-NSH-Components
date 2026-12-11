//! 2501 ShiftRoster: generated from compose; renders and answers its checks.

use ely_gov::{shift_roster};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shift_roster().start("2026-12-07").shifts(vec![vec!["1".into(), "08:00".into(), "16:00".into(), "Sgt Wu".into(), "Beat 4".into()]]).on_duty(vec!["Sgt Wu".into()]).on_select(move |i: &u32| said.set(format!("shift {i}").into())))))
}

#[test]
fn shift_roster_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Sgt Wu$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shift 0").unwrap(), "missing {}; on screen: {:?}", "text:said:shift 0", app.screen().texts());
}
