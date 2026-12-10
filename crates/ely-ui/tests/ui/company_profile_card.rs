//! 0418 CompanyProfileCard: generated from compose; renders and answers its checks.

use ely_finance::{company_profile_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    view().child(company_profile_card().name("Apple").symbol("AAPL").about("Makes phones.").facts(vec!["TECHNOLOGY".into()]).site("apple.com")).child(text(move || format!("said:{}", said.get())))
}

#[test]
fn company_profile_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TECHNOLOGY").unwrap(), "missing {}; on screen: {:?}", "text:TECHNOLOGY", app.screen().texts());
    assert!(app.screen().matches("text:APPLE.COM").unwrap(), "missing {}; on screen: {:?}", "text:APPLE.COM", app.screen().texts());
}
