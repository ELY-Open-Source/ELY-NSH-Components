//! 2285 EmissionsMonitor: generated from compose; renders and answers its checks.

use ely_industry::{emissions_monitor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(emissions_monitor().pollutant("NOx").ticks(vec!["06".into(), "07".into()]).values(vec![80.0, 130.0]).limit(100.0).used(46.0))))
}

#[test]
fn emissions_monitor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PERMIT LIMIT EXCEEDED").unwrap(), "missing {}; on screen: {:?}", "text:PERMIT LIMIT EXCEEDED", app.screen().texts());
    assert!(app.screen().matches("text:/^NOx$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^NOx$/i", app.screen().texts());
}
