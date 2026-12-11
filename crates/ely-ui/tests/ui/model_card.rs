//! 2585 ModelCard: generated from compose; renders and answers its checks.

use ely_ai::{model_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_card().name("Atlas").version("2.1").about("Long documents").scores(vec![9.0, 8.0, 6.0, 5.0, 4.0]).facts(vec!["200K".into(), "8K".into(), "$3".into(), "$15".into(), "2026-03".into()]).on_try(move || said.set("try".into())))))
}

#[test]
fn model_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2026-03").unwrap(), "missing {}; on screen: {:?}", "text:2026-03", app.screen().texts());
    app.press("text:OPEN IN PLAYGROUND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:try").unwrap(), "missing {}; on screen: {:?}", "text:said:try", app.screen().texts());
}
