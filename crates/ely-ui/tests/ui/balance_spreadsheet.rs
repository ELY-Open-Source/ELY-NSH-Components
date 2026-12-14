//! 2176 BalanceSpreadsheet: generated from compose; renders and answers its checks.

use ely_nsh_game::{balance_spreadsheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(balance_spreadsheet().columns(vec!["XP".into()]).rows(vec![vec!["100".into()], vec!["=A1*2".into()]]).curve(vec![100.0, 200.0]))))
}

#[test]
fn balance_spreadsheet_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:200").unwrap(), "missing {}; on screen: {:?}", "text:200", app.screen().texts());
    assert!(app.screen().matches("label:Progression curve").unwrap(), "missing {}; on screen: {:?}", "label:Progression curve", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BS_CURVE".into(), "QV0S0".into()), ("BS_TITLE".into(), "QV1S0".into()), ("BS_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 {name} | QV2S3 | QV2S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(balance_spreadsheet().columns(vec!["XP".into()]).rows(vec![vec!["100".into()], vec!["=A1*2".into()]]).curve(vec![100.0, 200.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(balance_spreadsheet().columns(vec!["XP".into()]).rows(vec![vec!["100".into()], vec!["=A1*2".into()]]).curve(vec![100.0, 200.0]))))
}

#[test]
fn balance_spreadsheet_overrides_copy() {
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
