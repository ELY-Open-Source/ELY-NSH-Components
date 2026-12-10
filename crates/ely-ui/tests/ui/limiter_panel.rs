//! 1353 LimiterPanel: generated from compose; renders and answers its checks.

use ely_audio::{limiter_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(limiter_panel().ceiling(-1.0).levels(vec![-3.0, -1.0]).on_true_peak(move |v: &bool| said.set(format!("tp {v}").into())))))
}

#[test]
fn limiter_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/-1.0/").unwrap(), "missing {}; on screen: {:?}", "label:/-1.0/", app.screen().texts());
    app.press("label:True peak limiting").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:tp true").unwrap(), "missing {}; on screen: {:?}", "text:said:tp true", app.screen().texts());
}
