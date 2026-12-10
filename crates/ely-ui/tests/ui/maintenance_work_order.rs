//! 2208 MaintenanceWorkOrder: generated from compose; renders and answers its checks.

use ely_industry::{MaintenanceWorkOrderEvent, maintenance_work_order};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(maintenance_work_order().asset("P-101A").number("WO-5521").on_submit(move |e: &MaintenanceWorkOrderEvent| { let MaintenanceWorkOrderEvent::Submit(t, p, _) = e; said.set(format!("raise {p}").into()) }))))
}

#[test]
fn maintenance_work_order_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/WO-5521/").unwrap(), "missing {}; on screen: {:?}", "text:/WO-5521/", app.screen().texts());
    app.press("text:NORMAL").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CREATE ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:raise 2").unwrap(), "missing {}; on screen: {:?}", "text:said:raise 2", app.screen().texts());
}
