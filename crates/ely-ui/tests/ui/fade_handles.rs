//! 1339 FadeHandles: generated from compose; renders and answers its checks.

use ely_audio::{fade_handles};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fade_handles().peaks(vec![0.4, 0.8]).duration(4.0).fades(vec![120.0, 600.0]).on_shape(move |i: &u32| said.set(format!("shape {i}").into())))))
}

#[test]
fn fade_handles_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:S-CURVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shape 2").unwrap(), "missing {}; on screen: {:?}", "text:said:shape 2", app.screen().texts());
}
