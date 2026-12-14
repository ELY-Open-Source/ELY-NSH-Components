//! 0868 PainScaleInput: generated from compose; renders and answers its checks.

use ely_nsh_medical::{PainScaleInputEvent, pain_scale_input};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pain_scale_input().places(vec!["Head".into()]).on_record(move |e: &PainScaleInputEvent| { let PainScaleInputEvent::Record(s, _) = e; said.set(format!("record {s}").into()) })))
}

#[test]
fn pain_scale_input_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:No pain").unwrap(), "missing {}; on screen: {:?}", "text:No pain", app.screen().texts());
    app.press("text:RECORD PAIN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:record 0").unwrap(), "missing {}; on screen: {:?}", "text:said:record 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PS_BANDS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("PS_FORMAT".into(), "QV1S0 {value}".into()), ("PS_RECORD".into(), "QV2S0".into()), ("PS_SCORE".into(), "QV3S0".into()), ("PS_TITLE".into(), "QV4S0".into()), ("PS_WHERE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pain_scale_input().places(vec!["Head".into()]).on_record(move |e: &PainScaleInputEvent| { let PainScaleInputEvent::Record(s, _) = e; said.set(format!("record {s}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pain_scale_input().places(vec!["Head".into()]).on_record(move |e: &PainScaleInputEvent| { let PainScaleInputEvent::Record(s, _) = e; said.set(format!("record {s}").into()) })))
}

#[test]
fn pain_scale_input_overrides_copy() {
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
