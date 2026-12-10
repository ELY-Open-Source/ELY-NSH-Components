//! 0517 VirtualCardGenerator: generated from compose; renders and answers its checks.

use ely_banking::{virtual_card_generator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(virtual_card_generator().variant(ely_banking::VirtualCardGeneratorVariant::List).on_generate(move |e: &ely_banking::VirtualCardGeneratorEvent| { let ely_banking::VirtualCardGeneratorEvent::Generate(k, c, _) = e; said.set(format!("make {k} {c:.0}").into()) }))))
}

#[test]
fn virtual_card_generator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ISSUE VIRTUAL CARD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:make 0 100").unwrap(), "missing {}; on screen: {:?}", "text:said:make 0 100", app.screen().texts());
}
