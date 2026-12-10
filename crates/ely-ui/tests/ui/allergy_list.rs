//! 0824 AllergyList: generated from compose; renders and answers its checks.

use ely_medical::{allergy_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(allergy_list().allergens(vec!["Penicillin".into()]).reactions(vec!["Hives".into()]).severities(vec![2])))
}

#[test]
fn allergy_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PENICILLIN").unwrap(), "missing {}; on screen: {:?}", "text:PENICILLIN", app.screen().texts());
    assert!(app.screen().matches("text:Confirm all medications and contrast agents before administration.").unwrap(), "missing {}; on screen: {:?}", "text:Confirm all medications and contrast agents before administration.", app.screen().texts());
}
