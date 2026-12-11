//! 2306 OutageMap: generated from compose; renders and answers its checks.

use ely_energy::{outage_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(outage_map().totals(vec!["12,480".into()]).areas(vec!["Northside".into()]).hours(vec!["14".into()]).out(vec![vec![320.0]]))))
}

#[test]
fn outage_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:12,480").unwrap(), "missing {}; on screen: {:?}", "text:12,480", app.screen().texts());
}
