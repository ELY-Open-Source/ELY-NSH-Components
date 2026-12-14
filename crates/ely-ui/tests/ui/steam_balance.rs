//! 2280 SteamBalance: generated from compose; renders and answers its checks.

use ely_nsh_industry::{steam_balance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(steam_balance().nodes(vec!["B-1".into(), "HP header".into()]).links(vec![vec![0.0, 1.0, 42.0]]).pressure("41.8").figures(vec!["42 t/h".into(), "39 t/h".into(), "3 t/h".into()]))))
}

#[test]
fn steam_balance_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^3 t/h$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^3 t/h$/i", app.screen().texts());
    assert!(app.screen().matches("text:VENTED").unwrap(), "missing {}; on screen: {:?}", "text:VENTED", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SB_BAR".into(), "QV0S0".into()), ("SB_HEADER".into(), "QV1S0".into()), ("SB_TERMS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("SB_TITLE".into(), "QV3S0".into()), ("SB_TOTALS".into(), "QV4S0".into()), ("SB_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(steam_balance().nodes(vec!["B-1".into(), "HP header".into()]).links(vec![vec![0.0, 1.0, 42.0]]).pressure("41.8").figures(vec!["42 t/h".into(), "39 t/h".into(), "3 t/h".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(steam_balance().nodes(vec!["B-1".into(), "HP header".into()]).links(vec![vec![0.0, 1.0, 42.0]]).pressure("41.8").figures(vec!["42 t/h".into(), "39 t/h".into(), "3 t/h".into()]))))
}

#[test]
fn steam_balance_overrides_copy() {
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
