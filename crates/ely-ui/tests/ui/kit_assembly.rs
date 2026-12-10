//! 0756 KitAssembly: generated from compose; renders and answers its checks.

use ely_logistics::{kit_assembly};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(kit_assembly().kit("DESK SET").parts(vec!["LAMP".into(), "MAT".into()]).need(vec![1.0, 2.0]).have(vec![9.0, 10.0]).on_build(move |n: &f64| said.set(format!("build {n}").into()))))
}

#[test]
fn kit_assembly_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Max buildable 5 kits").unwrap(), "missing {}; on screen: {:?}", "label:Max buildable 5 kits", app.screen().texts());
    app.press("text:ASSEMBLE KITS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:build 1").unwrap(), "missing {}; on screen: {:?}", "text:said:build 1", app.screen().texts());
}
