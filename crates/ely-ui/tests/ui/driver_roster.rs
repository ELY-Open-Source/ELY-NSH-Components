//! 0766 DriverRoster: generated from compose; renders and answers its checks.

use ely_logistics::{driver_roster};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(driver_roster().names(vec!["ANA LUND".into()]).statuses(vec![0]).rows(vec![vec!["ANA LUND".into(), "06-14".into(), "TRK 12".into(), "5.5 H".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn driver_roster_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:5.5 H").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
