//! 0604 SimilarProducts: generated from compose; renders and answers its checks.

use ely_commerce::{similar_products};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(similar_products().titles(vec!["LAMP".into(), "DESK".into()]).prices(vec!["$49".into(), "$320".into()]).on_select(move |i: &u32| said.set(format!("pick {i}").into()))))
}

#[test]
fn similar_products_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DESK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}
