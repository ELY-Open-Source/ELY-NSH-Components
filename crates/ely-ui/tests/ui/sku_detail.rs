//! 0742 SkuDetail: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{sku_detail};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sku_detail().name("OAK LAMP").sku("LP-1").details(vec!["4006381".into(), "M".into(), "2.1 KG".into(), "NORDHUS".into()]).values(vec!["40".into(), "12".into(), "28".into()])))
}

#[test]
fn sku_detail_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NORDHUS").unwrap(), "missing {}; on screen: {:?}", "text:NORDHUS", app.screen().texts());
    assert!(app.screen().matches("text:28").unwrap(), "missing {}; on screen: {:?}", "text:28", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SK_ATTRIBUTES".into(), "QV0S0".into()), ("SK_NAMES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("SK_NO_PHOTO".into(), "QV2S0".into()), ("SK_STOCK".into(), "QV3S0".into()), ("SK_TERMS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("SK_TREND".into(), "QV5S0".into()), ("SK_UNIT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sku_detail().name("OAK LAMP").sku("LP-1").details(vec!["4006381".into(), "M".into(), "2.1 KG".into(), "NORDHUS".into()]).values(vec!["40".into(), "12".into(), "28".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(sku_detail().name("OAK LAMP").sku("LP-1").details(vec!["4006381".into(), "M".into(), "2.1 KG".into(), "NORDHUS".into()]).values(vec!["40".into(), "12".into(), "28".into()])))
}

#[test]
fn sku_detail_overrides_copy() {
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
