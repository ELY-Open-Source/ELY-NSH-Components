//! 2600 HallucinationFlag: generated from compose; renders and answers its checks.

use ely_ai::{hallucination_flag};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hallucination_flag().text("The bridge opened in 1820.").claim("1820").evidence("It opened in 1883."))))
}

#[test]
fn hallucination_flag_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:It opened in 1883.").unwrap(), "missing {}; on screen: {:?}", "text:It opened in 1883.", app.screen().texts());
}
