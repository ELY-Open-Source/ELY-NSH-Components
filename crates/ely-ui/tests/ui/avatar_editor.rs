//! 1890 AvatarEditor: generated from compose; renders and answers its checks.

use ely_nsh_social::{avatar_editor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(avatar_editor().name("Mara").on_choose(move || said.set("choose".into())))))
}

#[test]
fn avatar_editor_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHOOSE PHOTO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose").unwrap(), "missing {}; on screen: {:?}", "text:said:choose", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AE_ASPECT".into(), "QV0S0".into()), ("AE_ASPECTS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("AE_CHOOSE".into(), "QV2S0".into()), ("AE_REMOVE".into(), "QV3S0".into()), ("AE_SAVE".into(), "QV4S0".into()), ("AE_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4 | QV5S5 | QV5S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_social::copy::register();
    ely_nsh_base::copy::set("social", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(avatar_editor().name("Mara").on_choose(move || said.set("choose".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_social::copy::register(); ely_nsh_base::copy::set("social", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(avatar_editor().name("Mara").on_choose(move || said.set("choose".into())))))
}

#[test]
fn avatar_editor_overrides_copy() {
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
