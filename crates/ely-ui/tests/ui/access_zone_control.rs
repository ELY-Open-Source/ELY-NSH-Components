//! 2278 AccessZoneControl: generated from compose; renders and answers its checks.

use ely_industry::{AccessZoneControlEvent, access_zone_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(access_zone_control().zones(vec!["Server room".into(), "Lab".into()]).occupancy(vec!["2 inside".into(), "Empty".into()]).locked(vec![0]).on_lock(move |e: &AccessZoneControlEvent| { let AccessZoneControlEvent::Lock(z, v) = e; said.set(format!("lock {z} {v}").into()) }))))
}

#[test]
fn access_zone_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Lab$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:/Lab/i >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:lock 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:lock 1 true", app.screen().texts());
}
