//! 1119 AddOnsList: generated from compose; renders and answers its checks.

use ely_saas::{add_ons_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(add_ons_list().names(vec!["Audit log".into(), "Extra storage".into()]).prices(vec![20.0, 15.0]).active(vec![0]).currency("USD").on_apply(move |v: &Vec<u32>| said.set(format!("on {v:?}").into())))))
}

#[test]
fn add_ons_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:20 USD").unwrap(), "missing {}; on screen: {:?}", "text:20 USD", app.screen().texts());
    app.press("label:Extra storage").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:35 USD").unwrap(), "missing {}; on screen: {:?}", "text:35 USD", app.screen().texts());
    app.press("text:UPDATE ADD-ONS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:on [0, 1]").unwrap(), "missing {}; on screen: {:?}", "text:said:on [0, 1]", app.screen().texts());
}
