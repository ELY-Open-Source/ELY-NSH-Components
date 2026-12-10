//! 1458 LensSelector: generated from compose; renders and answers its checks.

use ely_video::{lens_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lens_selector().lenses(vec!["0.5x".into(), "1x".into(), "3x".into()]).focal(26.0).on_lens(move |i: &u32| said.set(format!("lens {i}").into())))))
}

#[test]
fn lens_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:3X").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:lens 2").unwrap(), "missing {}; on screen: {:?}", "text:said:lens 2", app.screen().texts());
}
