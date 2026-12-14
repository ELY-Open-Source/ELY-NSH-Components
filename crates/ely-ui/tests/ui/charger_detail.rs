//! 1696 ChargerDetail: generated from compose; renders and answers its checks.

use ely_nsh_car::{charger_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charger_detail().name("Quay Car Park").address("1 Quay St").on_go(move || said.set("go".into())))))
}

#[test]
fn charger_detail_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NAVIGATE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:go").unwrap(), "missing {}; on screen: {:?}", "text:said:go", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CD_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CD_CONNECTORS".into(), "QV1S0".into()), ("CD_EMPTY".into(), "QV2S0".into()), ("CD_GO".into(), "QV3S0".into()), ("CD_OF".into(), "QV4S0 {n} {total}".into()), ("CD_RATING".into(), "QV5S0".into()), ("CD_SORT".into(), "QV6S0 {column}".into()), ("CD_STEP".into(), "QV7S0 {n} {total}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_car::copy::register();
    ely_nsh_base::copy::set("car", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charger_detail().name("Quay Car Park").address("1 Quay St").on_go(move || said.set("go".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_car::copy::register(); ely_nsh_base::copy::set("car", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(charger_detail().name("Quay Car Park").address("1 Quay St").on_go(move || said.set("go".into())))))
}

#[test]
fn charger_detail_overrides_copy() {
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
