//! 0681 DailyCheckIn: generated from compose; renders and answers its checks.

use ely_commerce::{daily_check_in};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(daily_check_in().streak(2).points(vec![5, 5, 10, 10, 15, 15, 50]).on_check_in(move || said.set("in".into()))))
}

#[test]
fn daily_check_in_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHECK IN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:in").unwrap(), "missing {}; on screen: {:?}", "text:said:in", app.screen().texts());
    assert!(app.screen().matches("text:CHECKED IN").unwrap(), "missing {}; on screen: {:?}", "text:CHECKED IN", app.screen().texts());
}
