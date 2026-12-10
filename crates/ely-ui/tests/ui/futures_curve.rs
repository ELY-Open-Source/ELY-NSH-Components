//! 0374 FuturesCurve: generated from compose; renders and answers its checks.

use ely_finance::{futures_curve};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(futures_curve().contract("CL").months(vec!["JAN".into(), "FEB".into()]).prices(vec![70.0, 72.0]).prior(vec![69.0, 71.0])))
}

#[test]
fn futures_curve_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CL").unwrap(), "missing {}; on screen: {:?}", "text:CL", app.screen().texts());
    assert!(app.screen().matches("text:CONTANGO").unwrap(), "missing {}; on screen: {:?}", "text:CONTANGO", app.screen().texts());
}
