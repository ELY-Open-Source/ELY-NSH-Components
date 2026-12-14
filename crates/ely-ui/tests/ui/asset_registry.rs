//! 2204 AssetRegistry: generated from compose; renders and answers its checks.

use ely_nsh_industry::{asset_registry};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(asset_registry().rows(vec![vec!["P-101A".into(), "Feed pump".into(), "Area 2".into(), "Running".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn asset_registry_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:P-101A").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AR_CLEAR".into(), "QV0S0".into()), ("AR_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("AR_COUNT".into(), "QV2S0 {n}".into()), ("AR_EMPTY".into(), "QV3S0".into()), ("AR_HINT".into(), "QV4S0".into()), ("AR_SEARCH".into(), "QV5S0".into()), ("AR_SORT".into(), "QV6S0 {column}".into()), ("AR_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(asset_registry().rows(vec![vec!["P-101A".into(), "Feed pump".into(), "Area 2".into(), "Running".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(asset_registry().rows(vec![vec!["P-101A".into(), "Feed pump".into(), "Area 2".into(), "Running".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn asset_registry_overrides_copy() {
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
