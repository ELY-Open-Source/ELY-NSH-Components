//! 1594 EnableToggleList: generated from compose; renders and answers its checks.

use ely_home::{enable_toggle_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(enable_toggle_list().names(vec!["Morning blinds".into()]).on_change(move |v: &Vec<String>| said.set(format!("on {}", v.len()).into())))))
}

#[test]
fn enable_toggle_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/morning blinds/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:on 1").unwrap(), "missing {}; on screen: {:?}", "text:said:on 1", app.screen().texts());
}
