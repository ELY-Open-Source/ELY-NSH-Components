//! 2250 FirstArticle: generated from compose; renders and answers its checks.

use ely_nsh_industry::{first_article};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(first_article().part("Bracket B-12").drawing("DWG-12 Rev C").rows(vec![vec!["1".into(), "120 ± 0.2".into(), "120.05".into(), "OK".into()]]).on_reject(move || said.set("reject".into())))))
}

#[test]
fn first_article_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:120.05").unwrap(), "missing {}; on screen: {:?}", "text:120.05", app.screen().texts());
    app.press("text:REJECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:reject").unwrap(), "missing {}; on screen: {:?}", "text:said:reject", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FA_APPROVE".into(), "QV0S0".into()), ("FA_BASELINE".into(), "QV1S0".into()), ("FA_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("FA_EMPTY".into(), "QV3S0".into()), ("FA_REJECT".into(), "QV4S0".into()), ("FA_SIGN".into(), "QV5S0".into()), ("FA_SIGNED".into(), "QV6S0".into()), ("FA_SIGN_CLEAR".into(), "QV7S0".into()), ("FA_SIGN_HINT".into(), "QV8S0".into()), ("FA_SIGN_UNDO".into(), "QV9S0".into()), ("FA_SORT".into(), "QV10S0 {column}".into()), ("FA_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(first_article().part("Bracket B-12").drawing("DWG-12 Rev C").rows(vec![vec!["1".into(), "120 ± 0.2".into(), "120.05".into(), "OK".into()]]).on_reject(move || said.set("reject".into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(first_article().part("Bracket B-12").drawing("DWG-12 Rev C").rows(vec![vec!["1".into(), "120 ± 0.2".into(), "120.05".into(), "OK".into()]]).on_reject(move || said.set("reject".into())))))
}

#[test]
fn first_article_overrides_copy() {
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
