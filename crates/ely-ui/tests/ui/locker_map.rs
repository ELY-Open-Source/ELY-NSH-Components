//! 0788 LockerMap: generated from compose; renders and answers its checks.

use ely_logistics::{locker_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(locker_map().lockers(vec!["STORGATA".into(), "GRØNLAND".into()]).places(vec![vec![0.2, 0.1], vec![1.0, -0.4]]).on_choose(move |i: &u32| said.set(format!("choose {i}").into()))))
}

#[test]
fn locker_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GRØNLAND").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SELECT LOCKER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose 1").unwrap(), "missing {}; on screen: {:?}", "text:said:choose 1", app.screen().texts());
}
