//! What Tyto remembers: settings, recordings, and the first value of everything it has changed.
//! The watcher and the panel are two processes, so every change is read, made and written under one lock.
use crate::sys;
use serde_json::{json, Map, Value};
use std::path::PathBuf;
use windows::core::*;
use windows::Win32::System::Threading::*;

pub fn dir() -> PathBuf {
    sys::home().join("data")
}
fn file() -> PathBuf {
    dir().join("state.json")
}

struct Lock(sys::Handle);
impl Lock {
    fn take() -> Option<Lock> {
        unsafe {
            let h = sys::Handle(CreateMutexW(None, false, &HSTRING::from(format!("{}State", crate::app::NAME.replace(' ', "")))).ok()?);
            WaitForSingleObject(h.0, 5000);
            Some(Lock(h))
        }
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        unsafe {
            let _ = ReleaseMutex(self.0 .0);
        }
    }
}

/// `None` when the file is there but cannot be understood. Nothing may be written over it then: the original
/// values in it would be lost.
fn load() -> Option<Value> {
    match std::fs::read_to_string(file()) {
        Ok(t) => serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok().filter(Value::is_object),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(json!({ "AutoRecord": true })),
        Err(_) => None,
    }
}
pub fn read() -> Value {
    let _l = Lock::take();
    load().unwrap_or_else(|| json!({}))
}
/// Whether the settings can be understood.
pub fn readable() -> bool {
    let _l = Lock::take();
    load().is_some()
}
/// Puts the copy from before the last change in place of a damaged file, which stays beside it.
pub fn recover() -> bool {
    let _l = Lock::take();
    let bak = dir().join("state.json.bak");
    let good = std::fs::read_to_string(&bak).is_ok_and(|t| serde_json::from_str::<Value>(&t).is_ok_and(|v| v.is_object()));
    good && std::fs::rename(file(), dir().join("state.json.damaged")).is_ok() && std::fs::copy(bak, file()).is_ok()
}
/// Returns false if nothing could be saved.
pub fn edit(f: impl FnOnce(&mut Value)) -> bool {
    let _l = Lock::take();
    let Some(mut v) = load() else { return false };
    f(&mut v);
    let (to, tmp) = (file(), dir().join("state.json.tmp"));
    let _ = std::fs::create_dir_all(dir());
    if std::fs::write(&tmp, v.to_string()).is_err() {
        return false;
    }
    let _ = std::fs::copy(&to, dir().join("state.json.bak"));
    std::fs::rename(&tmp, &to).is_ok()
}

pub fn on(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}
/// On until somebody switches it off.
pub fn unless_off(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(true)
}
pub fn set(key: &str, on: bool) {
    edit(|v| v[key] = on.into());
}
pub fn list<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_array).map_or(&[], |a| a)
}
pub fn list_mut<'a>(v: &'a mut Value, key: &str) -> &'a mut Vec<Value> {
    if !v.get(key).is_some_and(Value::is_array) {
        v[key] = json!([]);
    }
    v[key].as_array_mut().unwrap()
}
pub fn map_mut<'a>(v: &'a mut Value, key: &str) -> &'a mut Map<String, Value> {
    if !v.get(key).is_some_and(Value::is_object) {
        v[key] = json!({});
    }
    v[key].as_object_mut().unwrap()
}

/// One value as it was before Tyto touched it.
#[derive(Clone, Debug, PartialEq)]
pub struct Original {
    pub feature: String,
    pub place: String,
    pub name: String,
    pub data: Option<String>,
}
impl Original {
    pub fn new(feature: &str, place: &str, name: &str, data: Option<String>) -> Self {
        Self { feature: feature.into(), place: place.into(), name: name.into(), data }
    }
}
/// Keeps the first value seen, so undo always leads back to how things were before Tyto.
pub fn remember(all: &[Original]) -> bool {
    edit(|v| remember_in(v, all))
}
fn remember_in(v: &mut Value, all: &[Original]) {
    let l = list_mut(v, "Originals");
    for o in all {
        if !l.iter().any(|x| x["Feature"] == o.feature.as_str() && x["Place"] == o.place.as_str() && x["Name"] == o.name.as_str()) {
            l.push(json!({ "Feature": o.feature, "Place": o.place, "Name": o.name, "Data": o.data, "Existed": o.data.is_some() }));
        }
    }
}
pub fn originals(v: &Value, feature: &str) -> Vec<Original> {
    let s = |x: &Value, k: &str| x[k].as_str().unwrap_or_default().to_string();
    list(v, "Originals")
        .iter()
        .filter(|x| x["Feature"] == feature)
        .map(|x| Original { feature: feature.into(), place: s(x, "Place"), name: s(x, "Name"), data: x["Data"].as_str().filter(|_| x["Existed"] != false).map(Into::into) })
        .collect()
}
pub fn forget(done: &[Original]) {
    edit(|v| {
        list_mut(v, "Originals").retain(|x| !done.iter().any(|o| x["Feature"] == o.feature.as_str() && x["Place"] == o.place.as_str() && x["Name"] == o.name.as_str()));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_first_value_is_the_one_that_stays() {
        let mut v = json!({});
        remember_in(&mut v, &[Original::new("gpu", "k", "a", None), Original::new("driver", "nvidia", "x", Some("1".into()))]);
        remember_in(&mut v, &[Original::new("gpu", "k", "a", Some("2".into()))]);
        assert_eq!(originals(&v, "gpu"), [Original::new("gpu", "k", "a", None)]);
        assert_eq!(originals(&v, "driver")[0].data.as_deref(), Some("1"));
    }
    #[test]
    fn reads_what_version_2_wrote() {
        let v: Value = serde_json::from_str(r#"{"Originals":[{"Feature":"startup","Place":"U:Run","Name":"GalaxyClient","Data":null,"Existed":false}],"AutoSort":true}"#).unwrap();
        assert!(on(&v, "AutoSort") && !on(&v, "GameMode"));
        assert_eq!(originals(&v, "startup")[0].data, None);
    }
}
