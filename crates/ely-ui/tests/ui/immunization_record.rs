//! 0823 ImmunizationRecord: generated from compose; renders and answers its checks.

use ely_medical::{immunization_record};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(immunization_record().vaccines(vec!["MMR".into()]).dates(vec!["2019-05-02".into()]).code("IMM-1").on_share(move || said.set("share".into()))))
}

#[test]
fn immunization_record_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MMR").unwrap(), "missing {}; on screen: {:?}", "text:MMR", app.screen().texts());
    app.press("text:SHARE RECORD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}
