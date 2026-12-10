//! 1080 FunnelPanel: generated from compose; renders and answers its checks.

use ely_saas::{funnel_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(funnel_panel().stages(vec!["Visit".into(), "Sign up".into()]).values(vec![200.0, 50.0]).unit("people").on_segment(move |i: &u32| said.set(format!("segment {i}").into()))))
}

#[test]
fn funnel_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:25.0%").unwrap(), "missing {}; on screen: {:?}", "text:25.0%", app.screen().texts());
    app.press("text:SELF-SERVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:segment 1").unwrap(), "missing {}; on screen: {:?}", "text:said:segment 1", app.screen().texts());
}
