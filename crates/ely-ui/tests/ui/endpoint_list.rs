//! 1218 EndpointList: generated from compose; renders and answers its checks.

use ely_devtools::{endpoint_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(endpoint_list().tags(vec!["Users".into(), "Orders".into()]).owners(vec![1, 0]).methods(vec![1, 0]).paths(vec!["/orders".into(), "/users".into()]).on_select(move |i: &u32| said.set(format!("ep {i}").into())))))
}

#[test]
fn endpoint_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/orders$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ep 0").unwrap(), "missing {}; on screen: {:?}", "text:said:ep 0", app.screen().texts());
}
