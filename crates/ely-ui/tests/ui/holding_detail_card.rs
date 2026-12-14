//! 0404 HoldingDetailCard: generated from compose; renders and answers its checks.

use ely_nsh_finance::{holding_detail_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(holding_detail_card().symbol("AAPL").value("18,930").change("+26%").on_close(move || said.set("close".into()))))
}

#[test]
fn holding_detail_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:18,930").unwrap(), "missing {}; on screen: {:?}", "text:18,930", app.screen().texts());
    app.press("text:CLOSE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:close").unwrap(), "missing {}; on screen: {:?}", "text:said:close", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HD_ADD".into(), "QV0S0".into()), ("HD_CLOSE".into(), "QV1S0".into()), ("HD_DOWN".into(), "QV2S0 {delta}".into()), ("HD_PERIOD".into(), "QV3S0".into()), ("HD_TERMS".into(), "QV4S0".into()), ("HD_TERM_NAMES".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4".into()), ("HD_TITLE".into(), "QV6S0".into()), ("HD_UP".into(), "QV7S0 {delta}".into()), ("HD_VALUE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(holding_detail_card().symbol("AAPL").value("18,930").change("+26%").on_close(move || said.set("close".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(holding_detail_card().symbol("AAPL").value("18,930").change("+26%").on_close(move || said.set("close".into()))))
}

#[test]
fn holding_detail_card_overrides_copy() {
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
