//! 1319 MacroKnobs: generated from compose; renders and answers its checks.

use ely_audio::{macro_knobs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(macro_knobs().names(vec!["Air".into(), "Grit".into()]).values(vec![0.2, 0.7]).stored(vec![0.2, 0.5]).on_revert(move || said.set("revert".into())))))
}

#[test]
fn macro_knobs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REVERT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:revert").unwrap(), "missing {}; on screen: {:?}", "text:said:revert", app.screen().texts());
}
