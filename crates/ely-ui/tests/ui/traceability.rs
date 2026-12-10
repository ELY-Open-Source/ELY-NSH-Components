//! 2234 Traceability: generated from compose; renders and answers its checks.

use ely_industry::{traceability};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traceability().serial("SN-0042").steps(vec!["Cut".into()]).times(vec!["08:02".into()]).materials(vec!["Steel coil".into()]).lots(vec!["L-7781".into()]).on_search(move |v: &String| said.set(format!("find {v}").into())))))
}

#[test]
fn traceability_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^L\\-7781$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^L\\-7781$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Steel coil$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Steel coil$/i", app.screen().texts());
}
