//! 2493 CaseFile: generated from compose; renders and answers its checks.

use ely_nsh_gov::{case_file};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_file().case("C-2026-1187 Burglary").counts(vec![1]).fields(vec!["Officer".into()]).values(vec!["Sgt Wu".into()]).files(vec!["statement.pdf".into()]).sizes(vec![240000.0]))))
}

#[test]
fn case_file_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^C-2026-1187 Burglary$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^C-2026-1187 Burglary$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^statement.pdf$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^statement.pdf$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("KF_DETAILS".into(), "QV0S0".into()), ("KF_EMPTY".into(), "QV1S0".into()), ("KF_FILES".into(), "QV2S0".into()), ("KF_FILE_WORDS".into(), "QV3S0 {name} | QV3S1 {name} | QV3S2 | QV3S3 | QV3S4 {n} | QV3S5 | QV3S6 | QV3S7 | QV3S8".into()), ("KF_SECTIONS".into(), "QV4S0 | QV4S1 | QV4S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_file().case("C-2026-1187 Burglary").counts(vec![1]).fields(vec!["Officer".into()]).values(vec!["Sgt Wu".into()]).files(vec!["statement.pdf".into()]).sizes(vec![240000.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(case_file().case("C-2026-1187 Burglary").counts(vec![1]).fields(vec!["Officer".into()]).values(vec!["Sgt Wu".into()]).files(vec!["statement.pdf".into()]).sizes(vec![240000.0]))))
}

#[test]
fn case_file_overrides_copy() {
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
