//! 2193 PidFaceplate: generated from compose; renders and answers its checks.

use ely_industry::{pid_faceplate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pid_faceplate().tag("FIC-12").pv(48.0).sp(50.0).out(62.0).gains(vec![1.2, 0.4, 0.0]).mode(1).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn pid_faceplate_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FIC-12").unwrap(), "missing {}; on screen: {:?}", "text:FIC-12", app.screen().texts());
    app.press("text:MANUAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 0").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 0", app.screen().texts());
}
