//! 1477 RenderProgress: generated from compose; renders and answers its checks.

use ely_video::{render_progress};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(render_progress().progress(42.0).figures(vec!["1820".into(), "48 fps".into(), "0:38".into(), "0:52".into()]).on_cancel(move || said.set("cancel".into())))))
}

#[test]
fn render_progress_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/48 fps/i").unwrap(), "missing {}; on screen: {:?}", "text:/48 fps/i", app.screen().texts());
    app.press("text:CANCEL RENDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:cancel").unwrap(), "missing {}; on screen: {:?}", "text:said:cancel", app.screen().texts());
}
