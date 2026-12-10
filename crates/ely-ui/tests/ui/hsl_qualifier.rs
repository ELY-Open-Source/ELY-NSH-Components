//! 1408 HslQualifier: generated from compose; renders and answers its checks.

use ely_video::{hsl_qualifier};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hsl_qualifier().ranges(vec![10.0, 40.0, 20.0, 90.0, 15.0, 85.0]).on_matte(move |v: &bool| said.set(format!("matte {v}").into())))))
}

#[test]
fn hsl_qualifier_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:HIGHLIGHT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:matte true").unwrap(), "missing {}; on screen: {:?}", "text:said:matte true", app.screen().texts());
}
