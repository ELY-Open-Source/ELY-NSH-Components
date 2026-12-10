//! 2194 TrendRecorder: generated from compose; renders and answers its checks.

use ely_industry::{trend_recorder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trend_recorder().tags(vec!["TI-1".into()]).values(vec![vec![60.0, 62.0, 61.0]]).ticks(vec!["10:00".into(), "10:05".into(), "10:10".into()]).unit("°C").on_hold(move |v: &bool| said.set(format!("hold {v}").into())))))
}

#[test]
fn trend_recorder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HOLD TRACE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:hold true").unwrap(), "missing {}; on screen: {:?}", "text:said:hold true", app.screen().texts());
}
