//! 2504 HotspotMap: generated from compose; renders and answers its checks.

use ely_nsh_gov::{hotspot_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hotspot_map().offences(vec!["Theft".into(), "Burglary".into()]).areas(vec!["Old Town".into()]).counts(vec![vec![4.0, 2.0, 3.0, 5.0, 8.0, 12.0, 9.0]]).on_offence(move |i: &u32| said.set(format!("offence {i}").into())))))
}

#[test]
fn hotspot_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Old Town$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Old Town$/i", app.screen().texts());
    app.press("text:/^Burglary$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:offence 1").unwrap(), "missing {}; on screen: {:?}", "text:said:offence 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HS_COUNT".into(), "QV0S0 {n}".into()), ("HS_DAYS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4 | QV1S5 | QV1S6".into()), ("HS_GRID".into(), "QV2S0".into()), ("HS_LEGEND".into(), "QV3S0 | QV3S1".into()), ("HS_NONE".into(), "QV4S0".into()), ("HS_OFFENCES".into(), "QV5S0".into()), ("HS_TOP".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hotspot_map().offences(vec!["Theft".into(), "Burglary".into()]).areas(vec!["Old Town".into()]).counts(vec![vec![4.0, 2.0, 3.0, 5.0, 8.0, 12.0, 9.0]]).on_offence(move |i: &u32| said.set(format!("offence {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hotspot_map().offences(vec!["Theft".into(), "Burglary".into()]).areas(vec!["Old Town".into()]).counts(vec![vec![4.0, 2.0, 3.0, 5.0, 8.0, 12.0, 9.0]]).on_offence(move |i: &u32| said.set(format!("offence {i}").into())))))
}

#[test]
fn hotspot_map_overrides_copy() {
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
