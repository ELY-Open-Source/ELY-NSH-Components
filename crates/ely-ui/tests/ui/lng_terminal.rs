//! 2411 LngTerminal: generated from compose; renders and answers its checks.

use ely_energy::{lng_terminal};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(lng_terminal().tanks(vec!["T-1".into()]).levels(vec![64.0]).ship("Arctic Dawn").unloaded(40.0))))
}

#[test]
fn lng_terminal_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Arctic Dawn/i").unwrap(), "missing {}; on screen: {:?}", "label:/Arctic Dawn/i", app.screen().texts());
}
