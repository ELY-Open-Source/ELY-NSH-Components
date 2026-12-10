//! 2171 EntityInspector: generated from compose; renders and answers its checks.

use ely_game::{entity_inspector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(entity_inspector().entity("Crate").counts(vec![1]).fields(vec!["X".into()]).values(vec!["4".into()]))))
}

#[test]
fn entity_inspector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TRANSFORM").unwrap(), "missing {}; on screen: {:?}", "text:TRANSFORM", app.screen().texts());
    assert!(app.screen().matches("text:CRATE").unwrap(), "missing {}; on screen: {:?}", "text:CRATE", app.screen().texts());
}
