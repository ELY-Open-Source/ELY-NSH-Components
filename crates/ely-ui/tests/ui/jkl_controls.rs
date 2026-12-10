//! 1403 JklControls: generated from compose; renders and answers its checks.

use ely_video::{jkl_controls};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(jkl_controls().on_shuttle(move |s: &f64| said.set(format!("shuttle {s}").into())))))
}

#[test]
fn jkl_controls_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:L").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shuttle 1").unwrap(), "missing {}; on screen: {:?}", "text:said:shuttle 1", app.screen().texts());
    app.press("text:L").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shuttle 2").unwrap(), "missing {}; on screen: {:?}", "text:said:shuttle 2", app.screen().texts());
}
