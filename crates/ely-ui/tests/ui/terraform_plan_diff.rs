//! 1252 TerraformPlanDiff: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{terraform_plan_diff};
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

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TF_APPLY".into(), "QV0S0".into()), ("TF_COUNTS".into(), "QV1S0 {n} | QV1S1 {n}".into()), ("TF_DIFF".into(), "QV2S0".into()), ("TF_MODES".into(), "QV3S0 | QV3S1".into()), ("TF_NONE".into(), "QV4S0".into()), ("TF_RESOURCES".into(), "QV5S0".into()), ("TF_SIDES".into(), "QV6S0 | QV6S1".into()), ("TF_STATS".into(), "QV7S0".into()), ("TF_STAT_NAMES".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("TF_VERDICTS".into(), "QV9S0 | QV9S1".into()), ("TF_VERDICT_BODIES".into(), "QV10S0 | QV10S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(terraform_plan_diff().resources(vec!["+ aws_s3_bucket.logs".into(), "- aws_instance.old".into()]).before(vec![vec![], vec!["ami = a".into()]]).after(vec![vec!["acl = private".into()], vec![]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(terraform_plan_diff().resources(vec!["+ aws_s3_bucket.logs".into(), "- aws_instance.old".into()]).before(vec![vec![], vec!["ami = a".into()]]).after(vec![vec!["acl = private".into()], vec![]]))))
}

#[test]
fn terraform_plan_diff_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
