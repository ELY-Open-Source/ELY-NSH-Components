//! 2112 EquipmentPaperdoll: generated from compose; renders and answers its checks.

use ely_nsh_game::{equipment_paperdoll};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(equipment_paperdoll().score(412.0).on_slot(move |i: &u32| said.set(format!("slot {i}").into())))))
}

#[test]
fn equipment_paperdoll_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OFFHAND").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:slot 5").unwrap(), "missing {}; on screen: {:?}", "text:said:slot 5", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EP_ANNOUNCE".into(), "QV0S0 {label}".into()), ("EP_NO_PORTRAIT".into(), "QV1S0".into()), ("EP_PORTRAIT".into(), "QV2S0".into()), ("EP_SCORE".into(), "QV3S0".into()), ("EP_SLOTS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(equipment_paperdoll().score(412.0).on_slot(move |i: &u32| said.set(format!("slot {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(equipment_paperdoll().score(412.0).on_slot(move |i: &u32| said.set(format!("slot {i}").into())))))
}

#[test]
fn equipment_paperdoll_overrides_copy() {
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
