//! 0686 ProductListAdmin: generated from compose; renders and answers its checks.

use ely_commerce::{product_list_admin};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_list_admin().rows(vec![vec!["LAMP".into(), "LP-1".into(), "49".into(), "12".into(), "LIVE".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn product_list_admin_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LP-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
