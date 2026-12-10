//! 1356 SaturationPanel: generated from compose; renders and answers its checks.

use ely_audio::{saturation_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(saturation_panel().kinds(vec!["Tape".into(), "Tube".into()]).drive(6.0).samples(vec![0.0, 0.9, -0.9]).on_kind(move |i: &u32| said.set(format!("kind {i}").into())))))
}

#[test]
fn saturation_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:6.0").unwrap(), "missing {}; on screen: {:?}", "text:6.0", app.screen().texts());
    app.press("text:/tube/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:kind 1").unwrap(), "missing {}; on screen: {:?}", "text:said:kind 1", app.screen().texts());
}
