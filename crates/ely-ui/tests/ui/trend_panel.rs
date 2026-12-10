//! 1068 TrendPanel: generated from compose; renders and answers its checks.

use ely_saas::{trend_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trend_panel().series(vec!["Signups".into()]).values(vec![vec![1.0, 2.0]]).ticks(vec!["Mon".into(), "Tue".into()]).on_grain(move |i: &u32| said.set(format!("grain {i}").into()))))
}

#[test]
fn trend_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WEEK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:grain 1").unwrap(), "missing {}; on screen: {:?}", "text:said:grain 1", app.screen().texts());
}
