//! 2266 AlarmFloodView: generated from compose; renders and answers its checks.

use ely_industry::{alarm_flood_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(alarm_flood_view().ticks(vec!["10:00".into(), "10:10".into()]).rates(vec![4.0, 22.0]).threshold(10.0).sources(vec!["LS-12".into()]).counts(vec!["9".into()]))))
}

#[test]
fn alarm_flood_view_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Alarm flood Active/").unwrap(), "missing {}; on screen: {:?}", "label:/Alarm flood Active/", app.screen().texts());
    assert!(app.screen().matches("text:LS-12").unwrap(), "missing {}; on screen: {:?}", "text:LS-12", app.screen().texts());
}
