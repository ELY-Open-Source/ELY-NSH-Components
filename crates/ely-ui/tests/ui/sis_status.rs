//! 2276 SisStatus: generated from compose; renders and answers its checks.

use ely_industry::{sis_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sis_status().functions(vec!["SIF-01 High pressure trip".into()]).states(vec![1]).due(vec!["Jun 2".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn sis_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^SIF\\-01 High pressure trip$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^SIF\\-01 High pressure trip$/i", app.screen().texts());
    app.press("label:Inspect SIF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
