//! 2083 BuffIcons: generated from compose; renders and answers its checks.

use ely_nsh_game::{buff_icons};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(buff_icons().names(vec!["Haste".into()]).seconds(vec![12.0]))))
}

#[test]
fn buff_icons_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HASTE").unwrap(), "missing {}; on screen: {:?}", "text:HASTE", app.screen().texts());
    assert!(app.screen().matches("text:ACTIVE EFFECTS").unwrap(), "missing {}; on screen: {:?}", "text:ACTIVE EFFECTS", app.screen().texts());
    assert!(app.screen().matches("text:/^12/").unwrap(), "missing {}; on screen: {:?}", "text:/^12/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BI_COUNT".into(), "QV0S0 {n}".into()), ("BI_HARMFUL".into(), "QV1S0 {s}".into()), ("BI_SECONDS".into(), "QV2S0 {s}".into()), ("BI_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(buff_icons().names(vec!["Haste".into()]).seconds(vec![12.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(buff_icons().names(vec!["Haste".into()]).seconds(vec![12.0]))))
}

#[test]
fn buff_icons_overrides_copy() {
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
