//! 1204 ErrorGroupList: generated from compose; renders and answers its checks.

use ely_devtools::{error_group_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(error_group_list().titles(vec!["TypeError".into(), "Timeout".into()]).messages(vec!["x is undefined".into(), "db".into()]).counts(vec![40, 3]).users(vec![12, 1]).trends(vec![vec![1.0, 4.0], vec![0.0, 1.0]]).on_resolve(move |i: &u32| said.set(format!("fix {i}").into())))))
}

#[test]
fn error_group_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESOLVE >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fix 1").unwrap(), "missing {}; on screen: {:?}", "text:said:fix 1", app.screen().texts());
}
