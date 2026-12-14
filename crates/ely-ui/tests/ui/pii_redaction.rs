//! 2627 PiiRedaction: generated from compose; renders and answers its checks.

use ely_nsh_ai::{pii_redaction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pii_redaction().text("Mail ada@example.com").found(vec!["ada@example.com".into()]).kinds(vec!["Email".into()]))))
}

#[test]
fn pii_redaction_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Mail ada@example.com").unwrap(), "missing {}; on screen: {:?}", "text:Mail ada@example.com", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PI_FOUND".into(), "QV0S0".into()), ("PI_HANDLE".into(), "QV1S0".into()), ("PI_KINDS".into(), "QV2S0".into()), ("PI_MASK".into(), "QV3S0".into()), ("PI_SIDES".into(), "QV4S0 | QV4S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pii_redaction().text("Mail ada@example.com").found(vec!["ada@example.com".into()]).kinds(vec!["Email".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pii_redaction().text("Mail ada@example.com").found(vec!["ada@example.com".into()]).kinds(vec!["Email".into()]))))
}

#[test]
fn pii_redaction_overrides_copy() {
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
