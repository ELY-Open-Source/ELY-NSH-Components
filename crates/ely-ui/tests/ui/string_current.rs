//! 2320 StringCurrent: generated from compose; renders and answers its checks.

use ely_energy::{string_current};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(string_current().strings(vec!["S1".into(), "S2".into()]).current(vec![9.1, 4.2]).expected(vec![9.0, 9.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn string_current_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^S2$/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}
