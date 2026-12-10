//! 1358 PhaserPanel: generated from compose; renders and answers its checks.

use ely_audio::{phaser_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(phaser_panel().motion(vec![0.3, 0.6]).feedback(0.5).on_stages(move |i: &u32| said.set(format!("stages {i}").into())))))
}

#[test]
fn phaser_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:6").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stages 2").unwrap(), "missing {}; on screen: {:?}", "text:said:stages 2", app.screen().texts());
}
