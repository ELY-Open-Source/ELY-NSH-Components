//! 0770 YardMap: generated from compose; renders and answers its checks.

use ely_logistics::{yard_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(yard_map().slots(vec!["Y-01".into(), "Y-02".into()]).trailers(vec!["TRL 448".into(), "".into()]).on_select(move |i: &u32| said.set(format!("slot {i}").into()))))
}

#[test]
fn yard_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TRL 448").unwrap(), "missing {}; on screen: {:?}", "text:TRL 448", app.screen().texts());
    app.press("text:Y-02").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:slot 1").unwrap(), "missing {}; on screen: {:?}", "text:said:slot 1", app.screen().texts());
}
