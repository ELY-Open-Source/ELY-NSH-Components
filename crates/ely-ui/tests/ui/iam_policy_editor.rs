//! 1249 IamPolicyEditor: generated from compose; renders and answers its checks.

use ely_devtools::{iam_policy_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(iam_policy_editor().actions(vec!["s3:GetObject".into(), "s3:PutObject".into()]).granted(vec!["s3:GetObject".into()]).resource("arn:aws:s3:::assets/*"))))
}

#[test]
fn iam_policy_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/\"Effect\": \"Allow\"/").unwrap(), "missing {}; on screen: {:?}", "text:/\"Effect\": \"Allow\"/", app.screen().texts());
    app.press("text:DENY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/\"Effect\": \"Deny\"/").unwrap(), "missing {}; on screen: {:?}", "text:/\"Effect\": \"Deny\"/", app.screen().texts());
}
