//! 1595 BlueprintImport: generated from compose; renders and answers its checks.

use ely_home::{blueprint_import};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(blueprint_import())))
}

#[test]
fn blueprint_import_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Paste a link to a YAML or JSON blueprint.").unwrap(), "missing {}; on screen: {:?}", "text:Paste a link to a YAML or JSON blueprint.", app.screen().texts());
}
