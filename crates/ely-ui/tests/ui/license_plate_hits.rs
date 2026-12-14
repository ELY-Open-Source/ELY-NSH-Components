//! 2495 LicensePlateHits: generated from compose; renders and answers its checks.

use ely_nsh_gov::{license_plate_hits};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(license_plate_hits().plates(vec!["B·82K19".into(), "A·11F02".into()]).lines(vec!["Cam 4 09:12 Stolen".into(), "Cam 9 09:20 Wanted".into()]).on_dispatch(move |i: &u32| said.set(format!("dispatch {i}").into())))))
}

#[test]
fn license_plate_hits_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^A·11F02$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:DISPATCH UNIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:dispatch 1").unwrap(), "missing {}; on screen: {:?}", "text:said:dispatch 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LP_HITS".into(), "QV0S0".into()), ("LP_HITS_SAY".into(), "QV1S0 {n}".into()), ("LP_LIST".into(), "QV2S0".into()), ("LP_NONE".into(), "QV3S0".into()), ("LP_PHOTO".into(), "QV4S0 {label}".into()), ("LP_SEND".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(license_plate_hits().plates(vec!["B·82K19".into(), "A·11F02".into()]).lines(vec!["Cam 4 09:12 Stolen".into(), "Cam 9 09:20 Wanted".into()]).on_dispatch(move |i: &u32| said.set(format!("dispatch {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(license_plate_hits().plates(vec!["B·82K19".into(), "A·11F02".into()]).lines(vec!["Cam 4 09:12 Stolen".into(), "Cam 9 09:20 Wanted".into()]).on_dispatch(move |i: &u32| said.set(format!("dispatch {i}").into())))))
}

#[test]
fn license_plate_hits_overrides_copy() {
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
