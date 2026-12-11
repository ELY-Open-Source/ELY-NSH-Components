//! 2299 GridSingleLine: generated from compose; renders and answers its checks.

use ely_energy::{grid_single_line};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(grid_single_line().buses(vec!["North 220".into(), "South 110".into()]).voltages(vec!["221.4 kV".into(), "109.8 kV".into()]))))
}

#[test]
fn grid_single_line_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:221.4 kV").unwrap(), "missing {}; on screen: {:?}", "text:221.4 kV", app.screen().texts());
    assert!(app.screen().matches("text:109.8 kV").unwrap(), "missing {}; on screen: {:?}", "text:109.8 kV", app.screen().texts());
}
