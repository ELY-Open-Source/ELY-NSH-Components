//! 0687 ProductEditor: generated from compose; renders and answers its checks.

use ely_commerce::{product_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_editor().title("LAMP").price(49.0).currency("USD").tags(vec!["OAK".into()]).on_save(move |v: &Vec<String>| said.set(format!("save {} {}", v[0], v.len()).into()))))
}

#[test]
fn product_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SAVE PRODUCT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save LAMP 4").unwrap(), "missing {}; on screen: {:?}", "text:said:save LAMP 4", app.screen().texts());
}
