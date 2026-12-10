//! 1362 GraphicEq: generated from compose; renders and answers its checks.

use ely_audio::{graphic_eq};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(graphic_eq().bands(vec!["63".into(), "1K".into()]).gains(vec![0.7, 0.4]).presets(vec!["Rock".into()]).on_flat(move || said.set("flat".into())))))
}

#[test]
fn graphic_eq_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FLATTEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:flat").unwrap(), "missing {}; on screen: {:?}", "text:said:flat", app.screen().texts());
}
