//! 1315 ModMatrix: generated from compose; renders and answers its checks.

use ely_audio::{mod_matrix};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(mod_matrix().sources(vec!["LFO 1".into()]).targets(vec!["Cutoff".into()]).routes(vec![]).on_add(move |e: &ely_audio::ModMatrixEvent| { if let ely_audio::ModMatrixEvent::Add(s, t, a) = e { said.set(format!("add {s} {t} {a}").into()) } }))))
}

#[test]
fn mod_matrix_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD ROUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add 0 0 0.5").unwrap(), "missing {}; on screen: {:?}", "text:said:add 0 0 0.5", app.screen().texts());
}
