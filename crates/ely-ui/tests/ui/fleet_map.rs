//! 0764 FleetMap: generated from compose; renders and answers its checks.

use ely_logistics::{fleet_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fleet_map().vehicles(vec!["TRK 12".into(), "VAN 3".into()]).states(vec![0, 1]).places(vec![vec![1.0, 2.0], vec![3.0, 1.0]])))
}

#[test]
fn fleet_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TRK 12").unwrap(), "missing {}; on screen: {:?}", "text:TRK 12", app.screen().texts());
    assert!(!app.screen().matches("text:VAN 3").unwrap(), "still shows {}; on screen: {:?}", "text:VAN 3", app.screen().texts());
    app.press("text:IDLE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:VAN 3").unwrap(), "missing {}; on screen: {:?}", "text:VAN 3", app.screen().texts());
}
