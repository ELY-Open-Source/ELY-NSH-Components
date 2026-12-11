//! 2409 CathodicProtection: generated from compose; renders and answers its checks.

use ely_energy::{cathodic_protection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cathodic_protection().posts(vec!["TP-12".into(), "TP-13".into()]).energized(vec![-1120.0, -980.0]).instant(vec![-910.0, -812.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn cathodic_protection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:-812").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
