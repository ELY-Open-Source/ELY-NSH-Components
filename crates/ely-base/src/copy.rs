//! Runtime per-domain copy override store and the TSX `DomainCopy` module for composite domains 0361-2640.

use std::{
    cell::RefCell,
    collections::BTreeMap,
    sync::{OnceLock, RwLock},
};

#[doc(hidden)]
pub use nsh_core::prelude::SharedString;
use nsh_core::{element::ModuleCx, prelude::*};

type Defaults = &'static [(&'static str, &'static str)];

/// Registered domain copy default tables, populated when each domain crate loads or renders.
static REGISTRY: OnceLock<RwLock<BTreeMap<&'static str, Defaults>>> = OnceLock::new();

fn registry() -> &'static RwLock<BTreeMap<&'static str, Defaults>> {
    REGISTRY.get_or_init(|| RwLock::new(BTreeMap::new()))
}

/// Registers `domain`'s sorted default copy table so [`set`] can validate keys and pipe-separated list lengths.
pub fn register(domain: &'static str, defaults: Defaults) {
    let mut map = registry().write().unwrap_or_else(|e| e.into_inner());
    map.insert(domain, defaults);
}

/// Returns the registered default copy table for `domain`, if that domain crate has been loaded.
pub fn defaults(domain: &str) -> Option<Defaults> {
    let map = registry().read().unwrap_or_else(|e| e.into_inner());
    map.get(domain).copied()
}

/// Returns the sorted names of all loaded domains that registered copy tables.
pub fn domains() -> Vec<String> {
    let map = registry().read().unwrap_or_else(|e| e.into_inner());
    map.keys().map(|k| (*k).to_owned()).collect()
}

/// Per-surface reactive copy override signals, one per domain so updating one domain notifies only its components.
#[derive(Default)]
struct CopyStore {
    domains: RefCell<BTreeMap<String, Signal<BTreeMap<String, SharedString>>>>,
}

impl CopyStore {
    fn signal_for(&self, domain: &str) -> Signal<BTreeMap<String, SharedString>> {
        if let Some(sig) = self.domains.borrow().get(domain).copied() {
            return sig;
        }
        let sig = Owner::detached().run(|| signal(BTreeMap::new()));
        self.domains.borrow_mut().insert(domain.to_owned(), sig);
        sig
    }
}

/// Subscribes the current reactive scope to `domain`'s runtime copy override table.
pub fn track(domain: &'static str) {
    if let Some(store) = try_global::<CopyStore>() {
        let sig = store.with_untracked(|s| s.signal_for(domain));
        sig.with(|_| ());
    }
}

/// Reads `key` from `domain`'s active runtime overrides on the current surface, falling back to `default`.
pub fn get(domain: &'static str, key: &'static str, default: &'static str) -> SharedString {
    if let Some(store) = try_global::<CopyStore>() {
        let sig = store.with_untracked(|s| s.signal_for(domain));
        if let Some(found) = sig.with(|m| m.get(key).cloned()) {
            return found;
        }
    }
    SharedString::new_static(default)
}

/// Extracts `{name}` placeholder tokens (`[A-Za-z0-9_]+`) in order from `text`.
fn placeholders(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                end += 1;
            }
            if end > start && end < bytes.len() && bytes[end] == b'}' {
                out.push(&text[i..=end]);
                i = end + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Replaces `domain`'s runtime copy override table on the current surface; missing keys fall back to default English.
pub fn set(domain: &str, overrides: BTreeMap<String, String>) -> Result<(), String> {
    let Some(table) = defaults(domain) else {
        return Err(format!("unknown or unloaded copy domain `{domain}`"));
    };
    for (key, value) in &overrides {
        let Some((_, default)) = table.iter().find(|(k, _)| *k == key.as_str()) else {
            return Err(format!("unknown copy key `{key}` in domain `{domain}`"));
        };
        let expected = default.split(" | ").count();
        if expected > 1 {
            let actual = value.split(" | ").count();
            if actual != expected {
                return Err(format!(
                    "copy key `{key}` in domain `{domain}` expects {expected} ` | `-separated segments, got {actual}"
                ));
            }
            for (idx, (def_seg, val_seg)) in default.split(" | ").zip(value.split(" | ")).enumerate() {
                for token in placeholders(def_seg) {
                    if !val_seg.contains(token) {
                        return Err(format!(
                            "copy key `{key}` segment {idx} in domain `{domain}` must preserve placeholder `{token}`"
                        ));
                    }
                }
            }
        } else {
            for token in placeholders(default) {
                if !value.contains(token) {
                    return Err(format!(
                        "copy key `{key}` in domain `{domain}` must preserve placeholder `{token}`"
                    ));
                }
            }
        }
    }
    let Some(store) = try_global::<CopyStore>() else {
        return Err("DomainCopy.set requires an active NSH surface".into());
    };
    let next: BTreeMap<String, SharedString> = overrides
        .into_iter()
        .map(|(k, v)| (k, SharedString::from(v)))
        .collect();
    let sig = store.with_untracked(|s| s.signal_for(domain));
    sig.set(next);
    Ok(())
}

/// Clears all runtime copy overrides for `domain`, restoring default English.
pub fn reset(domain: &str) -> Result<(), String> {
    set(domain, BTreeMap::new())
}

/// Clears runtime copy overrides for every domain on the current surface.
pub fn reset_all() -> Result<(), String> {
    let Some(store) = try_global::<CopyStore>() else {
        return Err("DomainCopy.reset requires an active NSH surface".into());
    };
    let signals: Vec<Signal<BTreeMap<String, SharedString>>> = store.with_untracked(|s| s.domains.borrow().values().copied().collect());
    for sig in signals {
        sig.set(BTreeMap::new());
    }
    Ok(())
}

/// Returns `domain`'s effective copy map (defaults overlaid with active overrides) on the current surface.
pub fn current(domain: &str) -> Result<BTreeMap<String, String>, String> {
    let Some(table) = defaults(domain) else {
        return Err(format!("unknown or unloaded copy domain `{domain}`"));
    };
    let Some(store) = try_global::<CopyStore>() else {
        return Err("DomainCopy.get requires an active NSH surface".into());
    };
    let sig = store.with_untracked(|s| s.signal_for(domain));
    let mut out: BTreeMap<String, String> = table
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    sig.with_untracked(|overrides| {
        for (k, v) in overrides {
            out.insert(k.clone(), v.as_str().to_owned());
        }
    });
    Ok(out)
}

/// Splits a `" | "`-delimited runtime copy string into owned `SharedString` segments.
pub fn parts(value: SharedString) -> Vec<SharedString> {
    value.split(" | ").map(|s| SharedString::from(s.to_owned())).collect()
}

/// Splits a `" | "`-delimited runtime copy string into at most `limit` owned `SharedString` segments.
pub fn parts_n(value: SharedString, limit: usize) -> Vec<SharedString> {
    value.splitn(limit, " | ").map(|s| SharedString::from(s.to_owned())).collect()
}

/// Returns the `index`-th `" | "`-delimited segment of a runtime copy string, or empty when out of range.
pub fn part(value: SharedString, index: usize) -> SharedString {
    value
        .split(" | ")
        .nth(index)
        .map(|s| SharedString::from(s.to_owned()))
        .unwrap_or_default()
}

/// Splits a `" | "`-delimited runtime copy string once into a pair of owned `SharedString` values.
pub fn pair(value: SharedString) -> (SharedString, SharedString) {
    value
        .split_once(" | ")
        .map(|(a, b)| (SharedString::from(a.to_owned()), SharedString::from(b.to_owned())))
        .unwrap_or_default()
}

/// Defines a domain crate's runtime-overridable copy module from its key/default pairs.
#[macro_export]
macro_rules! domain_copy {
    ($domain:literal, $($key:ident => $value:literal),* $(,)?) => {
        pub(crate) const DOMAIN: &str = $domain;

        /// All copy keys and default English values for this domain.
        pub const DEFAULTS: &[(&str, &str)] = &[
            $((stringify!($key), $value),)*
        ];

        /// Registers this domain's copy keys with `ely_nsh_base::copy`.
        pub fn register() {
            static DONE: ::std::sync::Once = ::std::sync::Once::new();
            DONE.call_once(|| $crate::copy::register(DOMAIN, DEFAULTS));
        }

        /// Subscribes the current reactive scope to this domain's runtime copy overrides.
        pub(crate) fn track() {
            register();
            $crate::copy::track(DOMAIN);
        }

        $(
            #[allow(non_snake_case)]
            pub(crate) fn $key() -> $crate::copy::SharedString {
                register();
                $crate::copy::get(DOMAIN, stringify!($key), $value)
            }
        )*
    };
}

/// Runtime copy override API for composite domain components (0361-2640).
#[module]
pub struct DomainCopy;

#[module]
impl DomainCopy {
    /// Replaces the runtime copy override table for `domain`; omitted keys fall back to default English.
    pub fn set(domain: String, overrides: BTreeMap<String, String>, _cx: &mut ModuleCx) -> Result<(), String> {
        set(&domain, overrides)
    }

    /// Clears runtime copy overrides for `domain`, or for all domains when omitted.
    pub fn reset(domain: Option<String>, _cx: &mut ModuleCx) -> Result<(), String> {
        match domain {
            Some(name) => reset(&name),
            None => reset_all(),
        }
    }

    /// Returns the effective copy map (defaults with active overrides) for `domain`.
    pub fn get(domain: String, _cx: &mut ModuleCx) -> Result<BTreeMap<String, String>, String> {
        current(&domain)
    }

    /// Returns the loaded domain names registered for runtime copy overrides.
    pub fn domains(_cx: &mut ModuleCx) -> Vec<String> {
        domains()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_rejects_unknown_domain_unknown_key_wrong_segments_missing_placeholders_and_no_surface() {
        register(
            "__test_copy",
            &[
                ("LABEL", "Hello"),
                ("QTY", "{qty} shares"),
                ("LIST", "Cancel {name} | Two | Three"),
            ],
        );
        assert!(set("__missing_domain", BTreeMap::new()).unwrap_err().contains("unknown or unloaded"));
        assert!(
            set("__test_copy", BTreeMap::from([("NO_SUCH".into(), "X".into())]))
                .unwrap_err()
                .contains("unknown copy key")
        );
        assert!(
            set("__test_copy", BTreeMap::from([("LIST".into(), "Only | Two".into())]))
                .unwrap_err()
                .contains("expects 3")
        );
        assert!(
            set("__test_copy", BTreeMap::from([("QTY".into(), "股".into())]))
                .unwrap_err()
                .contains("must preserve placeholder `{qty}`")
        );
        assert!(
            set("__test_copy", BTreeMap::from([("LIST".into(), "Cancel | Two | Three".into())]))
                .unwrap_err()
                .contains("segment 0")
        );
        assert!(
            set("__test_copy", BTreeMap::from([("QTY".into(), "共 {qty} 股".into())]))
                .unwrap_err()
                .contains("active NSH surface")
        );
        assert_eq!(get("__test_copy", "LABEL", "Hello").as_str(), "Hello");
    }
}
