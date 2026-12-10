//! 1252 TerraformPlanDiff: generated from compose; renders and answers its checks.

use ely_devtools::{terraform_plan_diff};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(terraform_plan_diff().resources(vec!["+ aws_s3_bucket.logs".into(), "- aws_instance.old".into()]).before(vec![vec![], vec!["ami = a".into()]]).after(vec![vec!["acl = private".into()], vec![]]))))
}

#[test]
fn terraform_plan_diff_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DESTROYS RESOURCES").unwrap(), "missing {}; on screen: {:?}", "text:DESTROYS RESOURCES", app.screen().texts());
    assert!(app.screen().matches("text:/acl = private/").unwrap(), "missing {}; on screen: {:?}", "text:/acl = private/", app.screen().texts());
}
