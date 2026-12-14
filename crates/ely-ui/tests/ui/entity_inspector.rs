//! 2171 EntityInspector: generated from compose; renders and answers its checks.

use ely_nsh_game::{entity_inspector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(entity_inspector().entity("Crate").counts(vec![1]).fields(vec!["X".into()]).values(vec!["4".into()]))))
}

#[test]
fn entity_inspector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TRANSFORM").unwrap(), "missing {}; on screen: {:?}", "text:TRANSFORM", app.screen().texts());
    assert!(app.screen().matches("text:CRATE").unwrap(), "missing {}; on screen: {:?}", "text:CRATE", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EI_EMPTY".into(), "QV0S0".into()), ("EI_SECTIONS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("EI_SELECTED".into(), "QV2S0".into()), ("EI_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_game::copy::register();
    ely_nsh_base::copy::set("game", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(entity_inspector().entity("Crate").counts(vec![1]).fields(vec!["X".into()]).values(vec!["4".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_game::copy::register(); ely_nsh_base::copy::set("game", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(entity_inspector().entity("Crate").counts(vec![1]).fields(vec!["X".into()]).values(vec!["4".into()]))))
}

#[test]
fn entity_inspector_overrides_copy() {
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
