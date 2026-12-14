//! 1210 PostmortemTemplate: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{postmortem_template};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(postmortem_template().value("# Summary").actions(vec!["Add alert".into()]).on_publish(move || said.set("publish".into())))))
}

#[test]
fn postmortem_template_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PUBLISH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:publish").unwrap(), "missing {}; on screen: {:?}", "text:said:publish", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PM_ACTION".into(), "QV0S0 {n}".into()), ("PM_ACTIONS".into(), "QV1S0".into()), ("PM_ACTION_KEYS".into(), "QV2S0 {name} | QV2S1 {name} | QV2S2 {name}".into()), ("PM_ADD".into(), "QV3S0".into()), ("PM_DONE".into(), "QV4S0 {step}".into()), ("PM_EDITOR_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 {n}".into()), ("PM_LABEL".into(), "QV6S0".into()), ("PM_LIMIT".into(), "QV7S0".into()), ("PM_PUBLISH".into(), "QV8S0".into()), ("PM_SECTIONS".into(), "QV9S0".into()), ("PM_STEP".into(), "QV10S0 {n} {total} {step}".into()), ("PM_STEPS".into(), "QV11S0 | QV11S1 | QV11S2 | QV11S3".into()), ("PM_STEP_HINTS".into(), "QV12S0 | QV12S1 | QV12S2 | QV12S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(postmortem_template().value("# Summary").actions(vec!["Add alert".into()]).on_publish(move || said.set("publish".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(postmortem_template().value("# Summary").actions(vec!["Add alert".into()]).on_publish(move || said.set("publish".into())))))
}

#[test]
fn postmortem_template_overrides_copy() {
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
