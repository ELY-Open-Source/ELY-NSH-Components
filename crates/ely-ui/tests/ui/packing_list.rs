//! 1831 PackingList: generated from compose; renders and answers its checks.

use ely_travel::{packing_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(packing_list().items(vec!["Passport".into()]).on_packed(move |v: &Vec<String>| said.set(format!("packed {}", v.len()).into())))))
}

#[test]
fn packing_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/passport/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:packed 1").unwrap(), "missing {}; on screen: {:?}", "text:said:packed 1", app.screen().texts());
}
