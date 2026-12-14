//! 0462 StatementDownloadList: generated from compose; renders and answers its checks.

use ely_nsh_finance::{statement_download_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(statement_download_list().month("2026-04").files(vec!["STATEMENT 2026-04".into()]).sizes(vec![240000.0]).dates(vec!["2026-05-02".into()])))
}

#[test]
fn statement_download_list_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STATEMENT 2026-04").unwrap(), "missing {}; on screen: {:?}", "text:STATEMENT 2026-04", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SD_CONTROLS".into(), "QV0S0 | QV0S1".into()), ("SD_LABELS".into(), "QV1S0 {name} | QV1S1 {name} | QV1S2 | QV1S3 | QV1S4 {n} | QV1S5 | QV1S6 | QV1S7 | QV1S8".into()), ("SD_MONTH".into(), "QV2S0".into()), ("SD_MONTHS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4 | QV3S5 | QV3S6 | QV3S7 | QV3S8 | QV3S9 | QV3S10 | QV3S11".into()), ("SD_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(statement_download_list().month("2026-04").files(vec!["STATEMENT 2026-04".into()]).sizes(vec![240000.0]).dates(vec!["2026-05-02".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(statement_download_list().month("2026-04").files(vec!["STATEMENT 2026-04".into()]).sizes(vec![240000.0]).dates(vec!["2026-05-02".into()])))
}

#[test]
fn statement_download_list_overrides_copy() {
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
