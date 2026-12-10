//! 2214 TechnicianDispatch: generated from compose; renders and answers its checks.

use ely_industry::{TechnicianDispatchEvent, technician_dispatch};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(technician_dispatch().technicians(vec!["Ana Ruiz".into(), "Ben Ito".into()]).statuses(vec![0, 2]).jobs(vec!["WO-5521".into()]).places(vec!["Area 2".into()]).on_assign(move |e: &TechnicianDispatchEvent| { let TechnicianDispatchEvent::Assign(t, j) = e; said.set(format!("assign {t} {j}").into()) }))))
}

#[test]
fn technician_dispatch_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Ana Ruiz/").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DISPATCH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:assign 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:assign 0 0", app.screen().texts());
}
