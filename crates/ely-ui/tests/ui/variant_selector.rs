//! 0593 VariantSelector: generated from compose; renders and answers its checks.

use ely_commerce::{VariantSelectorEvent, variant_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(variant_selector().colors(vec!["SAND".into(), "INK".into()]).sizes(vec!["S".into(), "M".into(), "L".into()]).soldout(vec!["S".into()]).on_change(move |e: &VariantSelectorEvent| { let VariantSelectorEvent::Change(c, s) = e; said.set(format!("pick {c} {s}").into()) })))
}

#[test]
fn variant_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:L").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 0 2").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 0 2", app.screen().texts());
}
