//! 2361 SettlementStatement: generated from compose; renders and answers its checks.

use ely_nsh_energy::{settlement_statement};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(settlement_statement().header(vec!["Nov 2026".into()]).on_download(move || said.set("download".into())))))
}

#[test]
fn settlement_statement_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Nov 2026").unwrap(), "missing {}; on screen: {:?}", "text:Nov 2026", app.screen().texts());
    app.press("text:DOWNLOAD PDF").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:download").unwrap(), "missing {}; on screen: {:?}", "text:said:download", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SS_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("SS_CURRENCY".into(), "QV1S0".into()), ("SS_DOWNLOAD".into(), "QV2S0".into()), ("SS_DUE".into(), "QV3S0".into()), ("SS_EMPTY".into(), "QV4S0".into()), ("SS_LINES".into(), "QV5S0".into()), ("SS_META".into(), "QV6S0".into()), ("SS_SORT".into(), "QV7S0 {column}".into()), ("SS_TERMS".into(), "QV8S0 | QV8S1 | QV8S2".into()), ("SS_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(settlement_statement().header(vec!["Nov 2026".into()]).on_download(move || said.set("download".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(settlement_statement().header(vec!["Nov 2026".into()]).on_download(move || said.set("download".into())))))
}

#[test]
fn settlement_statement_overrides_copy() {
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
