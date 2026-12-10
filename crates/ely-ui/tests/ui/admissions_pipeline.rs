//! 1009 AdmissionsPipeline: generated from compose; renders and answers its checks.

use ely_education::{admissions_pipeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(admissions_pipeline().stages(vec!["Applied".into(), "Offered".into()]).names(vec!["Ana".into(), "Ben".into()]).details(vec!["Day · 2 Dec".into(), "Day · 3 Dec".into()]).at(vec![0, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn admissions_pipeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ANA").unwrap(), "missing {}; on screen: {:?}", "text:ANA", app.screen().texts());
    assert!(!app.screen().matches("text:BEN").unwrap(), "still shows {}; on screen: {:?}", "text:BEN", app.screen().texts());
    app.press("text:ANA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}
