//! 1720 DriverProfiles: generated from compose; renders and answers its checks.

use ely_nsh_car::{driver_profiles};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(driver_profiles().names(vec!["Alex".into(), "Jo".into()]).values(vec!["1".into()]))))
}

#[test]
fn driver_profiles_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:ALEX").unwrap(), "missing {}; on screen: {:?}", "text:ALEX", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DP_BIO".into(), "QV0S0".into()), ("DP_CHECKED".into(), "QV1S0 {item}".into()), ("DP_STATS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("DP_SWITCH".into(), "QV3S0".into()), ("DP_WORDS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(driver_profiles().names(vec!["Alex".into(), "Jo".into()]).values(vec!["1".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(driver_profiles().names(vec!["Alex".into(), "Jo".into()]).values(vec!["1".into()]))))
}

#[test]
fn driver_profiles_overrides_copy() {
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
