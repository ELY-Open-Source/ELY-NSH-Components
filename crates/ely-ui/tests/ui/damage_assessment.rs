//! 2469 DamageAssessment: generated from compose; renders and answers its checks.

use ely_nsh_gov::{DamageAssessmentEvent, damage_assessment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(damage_assessment().address("12 Mill Lane").on_record(move |e: &DamageAssessmentEvent| { let DamageAssessmentEvent::Record(g, _) = e; said.set(format!("grade {g}").into()) }))))
}

#[test]
fn damage_assessment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^12 Mill Lane$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^12 Mill Lane$/i", app.screen().texts());
    app.press("text:MAJOR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE ASSESSMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:grade 2").unwrap(), "missing {}; on screen: {:?}", "text:said:grade 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DA_GRADE".into(), "QV0S0".into()), ("DA_GRADES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("DA_LABELS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("DA_META".into(), "QV3S0".into()), ("DA_NOTES".into(), "QV4S0".into()), ("DA_NOTES_HINT".into(), "QV5S0".into()), ("DA_RECORD".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(damage_assessment().address("12 Mill Lane").on_record(move |e: &DamageAssessmentEvent| { let DamageAssessmentEvent::Record(g, _) = e; said.set(format!("grade {g}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(damage_assessment().address("12 Mill Lane").on_record(move |e: &DamageAssessmentEvent| { let DamageAssessmentEvent::Record(g, _) = e; said.set(format!("grade {g}").into()) }))))
}

#[test]
fn damage_assessment_overrides_copy() {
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
