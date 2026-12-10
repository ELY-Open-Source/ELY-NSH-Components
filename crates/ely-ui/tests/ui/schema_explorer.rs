//! 1219 SchemaExplorer: generated from compose; renders and answers its checks.

use ely_devtools::{schema_explorer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(schema_explorer().types(vec!["User".into(), "Order".into()]).owners(vec![0, 1]).fields(vec!["email".into(), "total".into()]).kinds(vec!["String".into(), "Float".into()]).notes(vec!["".into(), "".into()]))))
}

#[test]
fn schema_explorer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(!app.screen().matches("text:total").unwrap(), "still shows {}; on screen: {:?}", "text:total", app.screen().texts());
    app.press("text:ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:total").unwrap(), "missing {}; on screen: {:?}", "text:total", app.screen().texts());
}
