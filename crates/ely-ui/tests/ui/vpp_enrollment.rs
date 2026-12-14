//! 2391 VppEnrollment: generated from compose; renders and answers its checks.

use ely_nsh_energy::{vpp_enrollment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vpp_enrollment().devices(vec!["Home battery".into()]).on_join(move |v: &Vec<String>| said.set(format!("join {}", v.len()).into())))))
}

#[test]
fn vpp_enrollment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/^Home battery$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:Allow grid dispatch").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ENROLL IN VPP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:join 1").unwrap(), "missing {}; on screen: {:?}", "text:said:join 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VE_COMPLETE".into(), "QV0S0".into()), ("VE_CONSENT".into(), "QV1S0".into()), ("VE_CONSENT_HINT".into(), "QV2S0".into()), ("VE_CURRENT".into(), "QV3S0".into()), ("VE_DEVICES".into(), "QV4S0".into()), ("VE_JOIN".into(), "QV5S0".into()), ("VE_STEP".into(), "QV6S0 {n} {total} {name} {state}".into()), ("VE_STEPS".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("VE_UPCOMING".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vpp_enrollment().devices(vec!["Home battery".into()]).on_join(move |v: &Vec<String>| said.set(format!("join {}", v.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vpp_enrollment().devices(vec!["Home battery".into()]).on_join(move |v: &Vec<String>| said.set(format!("join {}", v.len()).into())))))
}

#[test]
fn vpp_enrollment_overrides_copy() {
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
