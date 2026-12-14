//! 2127 CompanionPanel: generated from compose; renders and answers its checks.

use ely_nsh_game::{CompanionPanelEvent, companion_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(companion_panel().names(vec!["Oda".into()]).on_order(move |e: &CompanionPanelEvent| { let CompanionPanelEvent::Order(i, o) = e; said.set(format!("order {i} {o}").into()) }))))
}

#[test]
fn companion_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AGGRESSIVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:order 0 2").unwrap(), "missing {}; on screen: {:?}", "text:said:order 0 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CN_ORDER".into(), "QV0S0 {name}".into()), ("CN_ORDERS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("CN_TITLE".into(), "QV2S0".into()), ("CN_TRUST".into(), "QV3S0 {name}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(companion_panel().names(vec!["Oda".into()]).on_order(move |e: &CompanionPanelEvent| { let CompanionPanelEvent::Order(i, o) = e; said.set(format!("order {i} {o}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(companion_panel().names(vec!["Oda".into()]).on_order(move |e: &CompanionPanelEvent| { let CompanionPanelEvent::Order(i, o) = e; said.set(format!("order {i} {o}").into()) }))))
}

#[test]
fn companion_panel_overrides_copy() {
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
