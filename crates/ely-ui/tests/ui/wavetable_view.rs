//! 1317 WavetableView: generated from compose; renders and answers its checks.

use ely_audio::{wavetable_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(wavetable_view().tables(vec!["Basic".into()]).frames(vec![vec![0.0, 1.0, 0.0, -1.0], vec![0.0, 0.5, -0.5, 0.0]]))))
}

#[test]
fn wavetable_view_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/2/").unwrap(), "missing {}; on screen: {:?}", "text:/2/", app.screen().texts());
}
