//! 2489 PatrolMap: generated from compose; renders and answers its checks.

use ely_gov::{patrol_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(patrol_map().units(vec!["Car 12".into()]).beats(vec!["Beat 4".into()]).points(vec![vec![0.0, 1.0, 2.0]]).on_select(move |i: &u32| said.set(format!("unit {i}").into())))))
}

#[test]
fn patrol_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Beat 4$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Beat 4$/i", app.screen().texts());
    app.press("text:/^Car 12$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:unit 0").unwrap(), "missing {}; on screen: {:?}", "text:said:unit 0", app.screen().texts());
}
