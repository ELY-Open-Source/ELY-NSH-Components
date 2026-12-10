//! 1192 SecretsManager: generated from compose; renders and answers its checks.

use ely_devtools::{secrets_manager};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(secrets_manager().names(vec!["API_TOKEN".into(), "DB_URL".into()]).updated(vec!["1d".into(), "3d".into()]).on_delete(move |i: &u32| said.set(format!("del {i}").into())))))
}

#[test]
fn secrets_manager_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DB_URL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:/^DELETE/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DELETE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:del 1").unwrap(), "missing {}; on screen: {:?}", "text:said:del 1", app.screen().texts());
}
