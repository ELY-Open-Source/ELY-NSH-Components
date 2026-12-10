//! 2297 ShiftLogbook: generated from compose; renders and answers its checks.

use ely_industry::{shift_logbook};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(shift_logbook().shift("Night shift").lead("A. Novak").entries(vec!["Pump P-3 swapped to B".into()]).times(vec!["23:40".into()]).authors(vec!["A. Novak".into()]))))
}

#[test]
fn shift_logbook_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Pump P\\-3 swapped to B$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Pump P\\-3 swapped to B$/i", app.screen().texts());
    assert!(app.screen().matches("text:/Night shift/i").unwrap(), "missing {}; on screen: {:?}", "text:/Night shift/i", app.screen().texts());
}
