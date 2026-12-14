//! 2614 VersionDeploy: generated from compose; renders and answers its checks.

use ely_nsh_ai::{version_deploy};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(version_deploy().versions(vec!["v12".into(), "v11".into()]).notes(vec!["".into(), "".into()]).stage(1).on_rollback(move || said.set("rollback".into())))))
}

#[test]
fn version_deploy_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^v12$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^v12$/i", app.screen().texts());
    app.press("text:ROLLBACK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rollback").unwrap(), "missing {}; on screen: {:?}", "text:said:rollback", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VD_COMPLETE".into(), "QV0S0".into()), ("VD_CURRENT".into(), "QV1S0".into()), ("VD_DEPLOY".into(), "QV2S0".into()), ("VD_EMPTY".into(), "QV3S0".into()), ("VD_ROLLBACK".into(), "QV4S0".into()), ("VD_STAGES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("VD_STEP".into(), "QV6S0 {n} {total} {name} {state}".into()), ("VD_UPCOMING".into(), "QV7S0".into()), ("VD_VERSIONS".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(version_deploy().versions(vec!["v12".into(), "v11".into()]).notes(vec!["".into(), "".into()]).stage(1).on_rollback(move || said.set("rollback".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(version_deploy().versions(vec!["v12".into(), "v11".into()]).notes(vec!["".into(), "".into()]).stage(1).on_rollback(move || said.set("rollback".into())))))
}

#[test]
fn version_deploy_overrides_copy() {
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
