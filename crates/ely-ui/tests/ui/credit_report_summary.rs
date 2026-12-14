//! 0556 CreditReportSummary: generated from compose; renders and answers its checks.

use ely_nsh_banking::{credit_report_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_report_summary().figures(vec!["7".into(), "18%".into()])))
}

#[test]
fn credit_report_summary_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:18%").unwrap(), "missing {}; on screen: {:?}", "text:18%", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_ACCOUNTS".into(), "QV0S0".into()), ("CR_AXES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("CR_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("CR_EMPTY".into(), "QV3S0".into()), ("CR_FACTORS".into(), "QV4S0".into()), ("CR_FIGURES".into(), "QV5S0".into()), ("CR_FIGURE_NAMES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into()), ("CR_SERIES".into(), "QV7S0".into()), ("CR_TITLE".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_report_summary().figures(vec!["7".into(), "18%".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(credit_report_summary().figures(vec!["7".into(), "18%".into()])))
}

#[test]
fn credit_report_summary_overrides_copy() {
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
