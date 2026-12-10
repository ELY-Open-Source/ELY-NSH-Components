//! 0617 HeroBanner: generated from compose; renders and answers its checks.

use ely_commerce::{hero_banner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hero_banner().titles(vec!["SPRING".into(), "AUTUMN".into()]).bodies(vec!["NEW".into(), "OLD".into()]).actions(vec!["SHOP SPRING".into(), "SHOP AUTUMN".into()]).on_action(move |i: &u32| said.set(format!("go {i}").into()))))
}

#[test]
fn hero_banner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHOP SPRING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go 0").unwrap(), "missing {}; on screen: {:?}", "text:said:go 0", app.screen().texts());
}
