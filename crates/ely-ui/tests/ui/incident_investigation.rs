//! 2271 IncidentInvestigation: generated from compose; renders and answers its checks.

use ely_industry::{incident_investigation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_investigation().title("Hand cut at press 4").facts(vec!["Apr 2, 09:14".into(), "Press 4".into(), "R. Ortiz".into()]).whys(vec!["Guard removed".into()]))))
}

#[test]
fn incident_investigation_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Press 4$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Press 4$/i", app.screen().texts());
    assert!(app.screen().matches("text:WHERE").unwrap(), "missing {}; on screen: {:?}", "text:WHERE", app.screen().texts());
}
