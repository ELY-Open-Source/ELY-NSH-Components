//! 1203 ServiceMap: generated from compose; renders and answers its checks.

use ely_devtools::{service_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(service_map().services(vec!["web".into(), "api".into()]).calls(vec![vec![0.0, 1.0, 120.0]]).errors(vec![0.1, 2.5]).on_select(move |i: &u32| said.set(format!("svc {i}").into())))))
}

#[test]
fn service_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:API >> nth=2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:svc 1").unwrap(), "missing {}; on screen: {:?}", "text:said:svc 1", app.screen().texts());
}
