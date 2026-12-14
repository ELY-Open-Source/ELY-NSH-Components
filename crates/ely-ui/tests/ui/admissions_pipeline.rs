//! 1009 AdmissionsPipeline: generated from compose; renders and answers its checks.

use ely_nsh_education::{admissions_pipeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(admissions_pipeline().stages(vec!["Applied".into(), "Offered".into()]).names(vec!["Ana".into(), "Ben".into()]).details(vec!["Day · 2 Dec".into(), "Day · 3 Dec".into()]).at(vec![0, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn admissions_pipeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ANA").unwrap(), "missing {}; on screen: {:?}", "text:ANA", app.screen().texts());
    assert!(!app.screen().matches("text:BEN").unwrap(), "still shows {}; on screen: {:?}", "text:BEN", app.screen().texts());
    app.press("text:ANA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AP_EMPTY".into(), "QV0S0".into()), ("AP_FUNNEL".into(), "QV1S0".into()), ("AP_LABEL".into(), "QV2S0".into()), ("AP_STAGE".into(), "QV3S0".into()), ("AP_UNIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(admissions_pipeline().stages(vec!["Applied".into(), "Offered".into()]).names(vec!["Ana".into(), "Ben".into()]).details(vec!["Day · 2 Dec".into(), "Day · 3 Dec".into()]).at(vec![0, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(admissions_pipeline().stages(vec!["Applied".into(), "Offered".into()]).names(vec!["Ana".into(), "Ben".into()]).details(vec!["Day · 2 Dec".into(), "Day · 3 Dec".into()]).at(vec![0, 1]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn admissions_pipeline_overrides_copy() {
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
