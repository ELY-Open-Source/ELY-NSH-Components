//! 1207 AlertTimeline: generated from compose; renders and answers its checks.

use ely_devtools::{alert_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(alert_timeline().alerts(vec!["CPU high".into()]).hours(vec!["09".into(), "10".into()]).counts(vec![vec![1.0, 3.0]]).firings(vec!["CPU high on web-1".into()]).times(vec!["10:04".into()]).on_firing(move |i: &u32| said.set(format!("fire {i}").into())))))
}

#[test]
fn alert_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:10").unwrap(), "missing {}; on screen: {:?}", "text:10", app.screen().texts());
    app.press("text:/web-1/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fire 0").unwrap(), "missing {}; on screen: {:?}", "text:said:fire 0", app.screen().texts());
}
