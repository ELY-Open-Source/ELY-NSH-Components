//! 0675 BundleBuilder: generated from compose; renders and answers its checks.

use ely_commerce::{bundle_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bundle_builder().items(vec!["MUG".into(), "BOWL".into()]).count(2).price(30.0).currency("USD").on_add(move |v: &Vec<String>| said.set(format!("set {}", v.len()).into()))))
}

#[test]
fn bundle_builder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MUG").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:BOWL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ADD BUNDLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:set 2").unwrap(), "missing {}; on screen: {:?}", "text:said:set 2", app.screen().texts());
}
