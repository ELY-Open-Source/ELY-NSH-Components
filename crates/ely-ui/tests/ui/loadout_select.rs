//! 2135 LoadoutSelect: generated from compose; renders and answers its checks.

use ely_nsh_game::{LoadoutSelectEvent, loadout_select};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loadout_select().choices(vec![vec!["Bow".into(), "Spear".into()]]).on_equip(move |e: &LoadoutSelectEvent| { let LoadoutSelectEvent::Equip(s, c) = e; said.set(format!("equip {s} {c}").into()) }))))
}

#[test]
fn loadout_select_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EQUIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:equip 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:equip 0 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LO_CHOICE".into(), "QV0S0".into()), ("LO_EQUIP".into(), "QV1S0".into()), ("LO_SLOTS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("LO_SLOT_HINTS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("LO_STATS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("LO_TITLE".into(), "QV5S0".into()), ("LO_VALUE".into(), "QV6S0 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loadout_select().choices(vec![vec!["Bow".into(), "Spear".into()]]).on_equip(move |e: &LoadoutSelectEvent| { let LoadoutSelectEvent::Equip(s, c) = e; said.set(format!("equip {s} {c}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(loadout_select().choices(vec![vec!["Bow".into(), "Spear".into()]]).on_equip(move |e: &LoadoutSelectEvent| { let LoadoutSelectEvent::Equip(s, c) = e; said.set(format!("equip {s} {c}").into()) }))))
}

#[test]
fn loadout_select_overrides_copy() {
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
