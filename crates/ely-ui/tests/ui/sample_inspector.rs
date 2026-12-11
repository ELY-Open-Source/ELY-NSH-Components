//! 2592 SampleInspector: generated from compose; renders and answers its checks.

use ely_ai::{sample_inspector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(sample_inspector().inputs(vec!["2+2".into()]).expected(vec!["4".into()]).outputs(vec!["5".into()]).on_flag(move |i: &u32| said.set(format!("flag {i}").into())))))
}

#[test]
fn sample_inspector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FAIL").unwrap(), "missing {}; on screen: {:?}", "text:FAIL", app.screen().texts());
    app.press("text:FLAG SAMPLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:flag 0").unwrap(), "missing {}; on screen: {:?}", "text:said:flag 0", app.screen().texts());
}
