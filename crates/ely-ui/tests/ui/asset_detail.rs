//! 2205 AssetDetail: generated from compose; renders and answers its checks.

use ely_nsh_industry::{asset_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(asset_detail().name("Feed pump").tag("P-101A").terms(vec!["Make".into()]).details(vec!["Grundfos".into()]).on_action(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn asset_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Grundfos").unwrap(), "missing {}; on screen: {:?}", "text:Grundfos", app.screen().texts());
    app.press("text:SCHEDULE PM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 1").unwrap(), "missing {}; on screen: {:?}", "text:said:act 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AD_ACTIONS".into(), "QV0S0".into()), ("AD_ACTION_NAMES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("AD_NO_PHOTO".into(), "QV2S0".into()), ("AD_SPECS".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(asset_detail().name("Feed pump").tag("P-101A").terms(vec!["Make".into()]).details(vec!["Grundfos".into()]).on_action(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(asset_detail().name("Feed pump").tag("P-101A").terms(vec!["Make".into()]).details(vec!["Grundfos".into()]).on_action(move |i: &u32| said.set(format!("act {i}").into())))))
}

#[test]
fn asset_detail_overrides_copy() {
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
