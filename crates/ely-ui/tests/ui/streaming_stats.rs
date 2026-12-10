//! 1386 StreamingStats: generated from compose; renders and answers its checks.

use ely_audio::{streaming_stats};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(streaming_stats().total("184K").delta("+12%").days(vec!["Mon".into(), "Tue".into()]).daily(vec![4100.0, 5200.0]).countries(vec![vec!["Norway".into(), "41K".into(), "22%".into()]]).on_select(move |i: &u32| said.set(format!("row {i}").into())))))
}

#[test]
fn streaming_stats_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:184K").unwrap(), "missing {}; on screen: {:?}", "text:184K", app.screen().texts());
    app.press("text:Norway").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:row 0").unwrap(), "missing {}; on screen: {:?}", "text:said:row 0", app.screen().texts());
}
