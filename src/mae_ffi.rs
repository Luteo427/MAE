//! C ABI. Audio contexts belong to their calling thread; strings are copied on entry.
use crate::{AudioSystem, Bank, InstanceId, Result};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    ffi::{CStr, CString, c_char},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};
thread_local! {
 static CONTEXTS:RefCell<BTreeMap<u64,AudioSystem>>=const{RefCell::new(BTreeMap::new())};
 static LIVE:RefCell<BTreeMap<u64,crate::live::LiveServer>>=const{RefCell::new(BTreeMap::new())};
 static ERROR:RefCell<CString>=RefCell::new(CString::default());
}
static NEXT: AtomicU64 = AtomicU64::new(1);
fn run<T: Default>(f: impl FnOnce() -> Result<T>) -> T {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    let msg = match result {
        Ok(Ok(v)) => {
            ERROR.with(|e| *e.borrow_mut() = CString::default());
            return v;
        }
        Ok(Err(e)) => e.to_string(),
        Err(_) => "MAE runtime panic".to_owned(),
    };
    ERROR.with(|e| *e.borrow_mut() = CString::new(msg.replace('\0', " ")).unwrap_or_default());
    T::default()
}
unsafe fn string(p: *const c_char) -> Result<String> {
    if p.is_null() {
        return Err("Null string".into());
    }
    Ok(unsafe { CStr::from_ptr(p) }.to_str()?.to_owned())
}
fn with<T>(id: u64, f: impl FnOnce(&mut AudioSystem) -> Result<T>) -> Result<T> {
    CONTEXTS.with(|c| {
        f(c.borrow_mut()
            .get_mut(&id)
            .ok_or("Unknown context on this thread")?)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn mae_version() -> u32 {
    0x000200
}
#[unsafe(no_mangle)]
pub extern "C" fn mae_error() -> *const c_char {
    ERROR.with(|e| e.borrow().as_ptr())
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mae_open(path: *const c_char) -> u64 {
    run(|| {
        let path = unsafe { string(path) }?;
        let sys = AudioSystem::open(Bank::load(Path::new(&path))?)?;
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        CONTEXTS.with(|c| c.borrow_mut().insert(id, sys));
        Ok(id)
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn mae_close(id: u64) -> i32 {
    run(|| {
        LIVE.with(|l| l.borrow_mut().remove(&id));
        CONTEXTS
            .with(|c| c.borrow_mut().remove(&id))
            .ok_or("Unknown context")?;
        Ok(1)
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mae_play(id: u64, path: *const c_char, value: f32) -> u64 {
    run(|| {
        let path = unsafe { string(path) }?;
        with(id, |s| Ok(s.play(&path, value, [0.; 3])?.0))
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn mae_update(id: u64) -> i32 {
    run(|| {
        with(id, |s| {
            LIVE.with(|l| -> Result<()> {
                if let Some(server) = l.borrow().get(&id) {
                    server.update(s)?
                } else {
                    s.update()
                }
                Ok(())
            })?;
            Ok(1)
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn mae_stop(id: u64, instance: u64) -> i32 {
    run(|| with(id, |s| Ok(s.stop(InstanceId(instance)) as i32)))
}
#[unsafe(no_mangle)]
pub extern "C" fn mae_parameter(id: u64, instance: u64, value: f32) -> i32 {
    run(|| {
        with(id, |s| {
            s.controls(InstanceId(instance))
                .ok_or("Inactive voice")?
                .set_parameter(value);
            Ok(1)
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn mae_position(id: u64, instance: u64, x: f32, y: f32, z: f32) -> i32 {
    run(|| {
        with(id, |s| {
            s.controls(InstanceId(instance))
                .ok_or("Inactive voice")?
                .set_position(x, y, z);
            Ok(1)
        })
    })
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mae_global(id: u64, name: *const c_char, value: f32) -> i32 {
    run(|| {
        let name = unsafe { string(name) }?;
        with(id, |s| {
            s.set_global(&name, value)?;
            Ok(1)
        })
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn mae_snapshot(id: u64, index: u32) -> i32 {
    run(|| {
        with(id, |s| {
            s.recall_snapshot(index as usize)?;
            Ok(1)
        })
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn mae_live(id: u64, port: u16) -> i32 {
    run(|| {
        with(id, |_| {
            if port == 0 {
                LIVE.with(|l| l.borrow_mut().remove(&id));
            } else {
                if LIVE.with(|l| l.borrow().get(&id).and_then(|s| s.port().ok()) == Some(port)) {
                    return Ok(1);
                }
                let server = crate::live::LiveServer::open(port)?;
                LIVE.with(|l| l.borrow_mut().insert(id, server));
            }
            Ok(1)
        })
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn mae_named_parameter(
    id: u64,
    instance: u64,
    name: *const c_char,
    value: f32,
) -> i32 {
    run(|| {
        let name = unsafe { string(name) }?;
        with(id, |s| {
            s.controls(InstanceId(instance))
                .ok_or("Inactive voice")?
                .set_named(&name, value)?;
            Ok(1)
        })
    })
}
