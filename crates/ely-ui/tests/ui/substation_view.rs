//! 2300 SubstationView: generated from compose; renders and answers its checks.

use ely_nsh_energy::{substation_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(substation_view().name("Harbor").readings(vec!["412 MW".into()]).rows(vec![vec!["Bay 1".into(), "Closed".into(), "64%".into()]]).depths(vec![0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn substation_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:412 MW").unwrap(), "missing {}; on screen: {:?}", "text:412 MW", app.screen().texts());
    app.press("text:/^Bay 1$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SV_BAYS".into(), "QV0S0".into()), ("SV_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("SV_ITEMS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("SV_META".into(), "QV3S0".into()), ("SV_READINGS".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(substation_view().name("Harbor").readings(vec!["412 MW".into()]).rows(vec![vec!["Bay 1".into(), "Closed".into(), "64%".into()]]).depths(vec![0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(substation_view().name("Harbor").readings(vec!["412 MW".into()]).rows(vec![vec!["Bay 1".into(), "Closed".into(), "64%".into()]]).depths(vec![0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn substation_view_overrides_copy() {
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
