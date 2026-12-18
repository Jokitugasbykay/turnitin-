//! The DOM bridge writes UTF-8 events into a bounded buffer and immediately
//! reads each rendered result. No user-supplied pointer is dereferenced by Rust.
use super::*;
use std::cell::RefCell;
thread_local! {
 static APP:RefCell<App>=RefCell::new(App::default());
 static IN:RefCell<[u8;32768]>=const{RefCell::new([0;32768])};
 static OUT:RefCell<String>=const{RefCell::new(String::new())};
}
#[no_mangle]
pub extern "C" fn input() -> *mut u8 {
    IN.with(|b| b.borrow_mut().as_mut_ptr())
}
#[no_mangle]
pub extern "C" fn length() -> usize {
    OUT.with(|b| b.borrow().len())
}
#[no_mangle]
pub extern "C" fn dispatch(len: usize, i: usize) -> *const u8 {
    let result = IN.with(|b| {
        let b = b.borrow();
        let text = std::str::from_utf8(&b[..len.min(b.len())]).unwrap_or("");
        let (cmd, value) = text.split_once('\n').unwrap_or((text, ""));
        if cmd == "check" {
            let mut params = value.splitn(3, '\n');
            let mime = params.next().unwrap_or("");
            let hex = params.next().unwrap_or("");
            let name = params.next().unwrap_or("");
            let head: Vec<u8> = hex
                .as_bytes()
                .chunks_exact(2)
                .filter_map(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok())
                .collect();
            return evidence::check(name, mime, i, &head)
                .err()
                .unwrap_or("")
                .to_string();
        }
        APP.with(|app| {
            let mut app = app.borrow_mut();
            app.dispatch(cmd, i, value);
            let mut urls = Vec::new();
            for p in app
                .s
                .draft
                .files
                .iter()
                .chain(app.s.claims.iter().flat_map(|c| c.files.iter()))
                .flatten()
            {
                if p.url.starts_with("blob:") {
                    urls.push(p.url.as_str())
                }
            }
            format!("{}\n{}\n{}", app.page, urls.join(" "), app.html())
        })
    });
    OUT.with(|out| {
        let mut out = out.borrow_mut();
        *out = result;
        out.as_ptr()
    })
}
