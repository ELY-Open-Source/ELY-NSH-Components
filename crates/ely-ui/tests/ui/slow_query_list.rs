//! 1230 SlowQueryList: generated from compose; renders and answers its checks.

use ely_devtools::{slow_query_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(slow_query_list().queries(vec!["select a".into(), "select b".into()]).means(vec![900.0, 30.0]).calls(vec![2, 5000]).on_select(move |i: &u32| said.set(format!("q {i}").into())))))
}

#[test]
fn slow_query_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CALL COUNT").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SELECT B").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:q 1").unwrap(), "missing {}; on screen: {:?}", "text:said:q 1", app.screen().texts());
}
