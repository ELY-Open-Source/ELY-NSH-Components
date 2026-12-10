//! 1982 QualitySelector: generated from compose; renders and answers its checks.

use ely_media::{quality_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(quality_selector().qualities(vec!["Auto".into(), "720p".into()]).on_change(move |i: &u32| said.set(format!("q {i}").into())))))
}

#[test]
fn quality_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:720P").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:q 1").unwrap(), "missing {}; on screen: {:?}", "text:said:q 1", app.screen().texts());
}
