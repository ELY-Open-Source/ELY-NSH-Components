//! 2243 CpkCard: generated from compose; renders and answers its checks.

use ely_industry::{cpk_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cpk_card().name("Bore Ø").cpk(1.12).ppk(1.04).figures(vec!["25.05".into(), "24.95".into(), "25.01".into(), "0.012".into()]))))
}

#[test]
fn cpk_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Cpk 1\\.12/").unwrap(), "missing {}; on screen: {:?}", "label:/Cpk 1\\.12/", app.screen().texts());
    assert!(app.screen().matches("text:NOT CAPABLE").unwrap(), "missing {}; on screen: {:?}", "text:NOT CAPABLE", app.screen().texts());
}
