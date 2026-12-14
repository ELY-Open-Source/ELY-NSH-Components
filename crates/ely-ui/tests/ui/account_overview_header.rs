//! 0456 AccountOverviewHeader: generated from compose; renders and answers its checks.

use ely_nsh_finance::{account_overview_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_overview_header().holder("A. LEE").account("•••• 4821").tier("PRO").on_settings(move || said.set("settings".into()))))
}

#[test]
fn account_overview_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:A. LEE").unwrap(), "missing {}; on screen: {:?}", "text:A. LEE", app.screen().texts());
    app.press("label:Account settings").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:settings").unwrap(), "missing {}; on screen: {:?}", "text:said:settings", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AH_FIGURES".into(), "QV0S0".into()), ("AH_FIGURE_NAMES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("AH_SETTINGS".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_overview_header().holder("A. LEE").account("•••• 4821").tier("PRO").on_settings(move || said.set("settings".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(account_overview_header().holder("A. LEE").account("•••• 4821").tier("PRO").on_settings(move || said.set("settings".into()))))
}

#[test]
fn account_overview_header_overrides_copy() {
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
