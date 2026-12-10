//! 1235 ResourceList: generated from compose; renders and answers its checks.

use ely_devtools::{resource_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(resource_list().names(vec!["web-1".into(), "db-1".into()]).kinds(vec!["VM".into(), "Database".into()]).regions(vec!["eu".into(), "us".into()]).states(vec![0, 1]).on_select(move |i: &u32| said.set(format!("res {i}").into())))))
}

#[test]
fn resource_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:web-1").unwrap(), "missing {}; on screen: {:?}", "text:web-1", app.screen().texts());
    app.press("text:/^database$/i >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:web-1").unwrap(), "still shows {}; on screen: {:?}", "text:web-1", app.screen().texts());
}
