//! 0554 IncomeVerificationUpload: generated from compose; renders and answers its checks.

use ely_banking::{income_verification_upload};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(income_verification_upload().files(vec!["paystub.pdf".into()]).progress(vec![1.0]).states(vec![2]))))
}

#[test]
fn income_verification_upload_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PAYSTUB.PDF").unwrap(), "missing {}; on screen: {:?}", "text:PAYSTUB.PDF", app.screen().texts());
}
