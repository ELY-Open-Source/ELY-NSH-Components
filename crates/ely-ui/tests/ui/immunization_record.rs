//! 0823 ImmunizationRecord: generated from compose; renders and answers its checks.

use ely_nsh_medical::{immunization_record};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(immunization_record().vaccines(vec!["MMR".into()]).dates(vec!["2019-05-02".into()]).code("IMM-1").on_share(move || said.set("share".into()))))
}

#[test]
fn immunization_record_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:MMR").unwrap(), "missing {}; on screen: {:?}", "text:MMR", app.screen().texts());
    app.press("text:SHARE RECORD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share").unwrap(), "missing {}; on screen: {:?}", "text:said:share", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IM_CODE".into(), "QV0S0".into()), ("IM_CODE_HINT".into(), "QV1S0".into()), ("IM_LABEL".into(), "QV2S0".into()), ("IM_LATEST".into(), "QV3S0".into()), ("IM_SHARE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(immunization_record().vaccines(vec!["MMR".into()]).dates(vec!["2019-05-02".into()]).code("IMM-1").on_share(move || said.set("share".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(immunization_record().vaccines(vec!["MMR".into()]).dates(vec!["2019-05-02".into()]).code("IMM-1").on_share(move || said.set("share".into()))))
}

#[test]
fn immunization_record_overrides_copy() {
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
