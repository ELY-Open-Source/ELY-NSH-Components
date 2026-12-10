//! 1476 RenderQueue: generated from compose; renders and answers its checks.

use ely_video::{render_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(render_queue().jobs(vec![vec!["Harbour v3".into(), "ProRes HQ".into(), "Waiting".into(), "—".into()]]).on_act(move |k: &u32| said.set(format!("act {k}").into())))))
}

#[test]
fn render_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 0").unwrap(), "missing {}; on screen: {:?}", "text:said:act 0", app.screen().texts());
}
