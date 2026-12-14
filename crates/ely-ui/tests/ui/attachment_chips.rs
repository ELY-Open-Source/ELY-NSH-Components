//! 2534 AttachmentChips: generated from compose; renders and answers its checks.

use ely_nsh_ai::{attachment_chips};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(attachment_chips().files(vec!["brief.pdf".into()]).sizes(vec![2048.0]).limit(10240.0))))
}

#[test]
fn attachment_chips_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/brief\\.pdf/i").unwrap(), "missing {}; on screen: {:?}", "text:/brief\\.pdf/i", app.screen().texts());
    assert!(app.screen().matches("label:/Attachment budget/i").unwrap(), "missing {}; on screen: {:?}", "label:/Attachment budget/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AT_LABEL".into(), "QV0S0".into()), ("AT_LIMIT".into(), "QV1S0".into()), ("AT_PERCENT".into(), "QV2S0 {value}".into()), ("AT_WORDS".into(), "QV3S0 | QV3S1 {name} | QV3S2 {n} | QV3S3 {n} | QV3S4 | QV3S5 | QV3S6 | QV3S7".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(attachment_chips().files(vec!["brief.pdf".into()]).sizes(vec![2048.0]).limit(10240.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(attachment_chips().files(vec!["brief.pdf".into()]).sizes(vec![2048.0]).limit(10240.0))))
}

#[test]
fn attachment_chips_overrides_copy() {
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
