//! 1288 SessionGrid: generated from compose; renders and answers its checks.

use ely_audio::{session_grid};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(session_grid().tracks(vec!["Drums".into(), "Bass".into()]).clips(vec!["Beat".into(), "".into(), "Sub".into(), "Walk".into()]).tempo(120.0))))
}

#[test]
fn session_grid_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:120").unwrap(), "missing {}; on screen: {:?}", "text:120", app.screen().texts());
}
