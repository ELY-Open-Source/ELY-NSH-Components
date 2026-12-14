//! 1138 DangerZone: generated from compose; renders and answers its checks.

use ely_nsh_saas::{danger_zone};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(danger_zone().workspace("acme").on_archive(move || said.set("archive".into())))))
}

#[test]
fn danger_zone_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ARCHIVE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ARCHIVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:archive").unwrap(), "missing {}; on screen: {:?}", "text:said:archive", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DZ_ARCHIVE".into(), "QV0S0".into()), ("DZ_ARCHIVED".into(), "QV1S0".into()), ("DZ_ARCHIVE_ASK".into(), "QV2S0".into()), ("DZ_ARCHIVE_BODY".into(), "QV3S0".into()), ("DZ_DELETE".into(), "QV4S0".into()), ("DZ_META".into(), "QV5S0".into()), ("DZ_NO".into(), "QV6S0".into()), ("DZ_TITLE".into(), "QV7S0".into()), ("DZ_TYPE".into(), "QV8S0 {name}".into()), ("DZ_WARN".into(), "QV9S0".into()), ("DZ_WARN_BODY".into(), "QV10S0".into()), ("DZ_YES".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(danger_zone().workspace("acme").on_archive(move || said.set("archive".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(danger_zone().workspace("acme").on_archive(move || said.set("archive".into())))))
}

#[test]
fn danger_zone_overrides_copy() {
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
