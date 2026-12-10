//! 0875 SpecimenLabel: generated from compose; renders and answers its checks.

use ely_medical::{specimen_label};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(specimen_label().accession("ACC-7731042").details(vec!["Lie, I.".into()]).on_print(move || said.set("print".into()))))
}

#[test]
fn specimen_label_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LIE, I.").unwrap(), "missing {}; on screen: {:?}", "text:LIE, I.", app.screen().texts());
    app.press("label:Print specimen label").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:print").unwrap(), "missing {}; on screen: {:?}", "text:said:print", app.screen().texts());
}
