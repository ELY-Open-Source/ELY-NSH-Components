//! 2295 ParameterDrift: generated from compose; renders and answers its checks.

use ely_industry::{parameter_drift};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parameter_drift().params(vec!["Feed temp".into()]).trends(vec![vec![1.0, 1.2]]).drift(vec!["+6.2%".into()]).worst(0).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn parameter_drift_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\\+6\\.2%/").unwrap(), "missing {}; on screen: {:?}", "text:/\\+6\\.2%/", app.screen().texts());
    app.press("text:INSPECT LOOP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
