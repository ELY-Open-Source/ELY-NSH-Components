//! 1185 FlakyTestList: generated from compose; renders and answers its checks.

use ely_devtools::{flaky_test_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(flaky_test_list().tests(vec!["login".into(), "upload".into()]).rates(vec![12.0, 4.0]).lasts(vec!["1h".into(), "2d".into()]).on_quarantine(move |i: &u32| said.set(format!("q {i}").into())))))
}

#[test]
fn flaky_test_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:UPLOAD").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^QUARANTINE/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:QUARANTINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:q 1").unwrap(), "missing {}; on screen: {:?}", "text:said:q 1", app.screen().texts());
}
