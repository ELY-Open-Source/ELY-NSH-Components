//! 2390 CommunitySolar: generated from compose; renders and answers its checks.

use ely_nsh_energy::{community_solar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_solar().project("Mill Creek Solar").share(2.5).on_manage(move || said.set("manage".into())))))
}

#[test]
fn community_solar_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:MANAGE SHARE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:manage").unwrap(), "missing {}; on screen: {:?}", "text:said:manage", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CS_FORMAT".into(), "QV0S0 {value}".into()), ("CS_MANAGE".into(), "QV1S0".into()), ("CS_META".into(), "QV2S0".into()), ("CS_SHARE".into(), "QV3S0".into()), ("CS_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_solar().project("Mill Creek Solar").share(2.5).on_manage(move || said.set("manage".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(community_solar().project("Mill Creek Solar").share(2.5).on_manage(move || said.set("manage".into())))))
}

#[test]
fn community_solar_overrides_copy() {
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
