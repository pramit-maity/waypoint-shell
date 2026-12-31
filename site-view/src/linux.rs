//! GTK3 + WebKitGTK 4.1, embedded in the X11/XWayland GPUI client area.
//! GTK and WebKit objects never cross threads. All borrowed strings are copied
//! before returning to the event loop. WebKit keeps its default process sandbox.
use super::*;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    ptr::null_mut,
};
type Ptr = *mut c_void;
use std::sync::atomic::{AtomicBool, Ordering};
// Exactly one GTK top-level and one view live in this process. The embedding
// X11 window can vanish before the command pipe is closed by the parent.
static DESTROYED: AtomicBool = AtomicBool::new(false);
unsafe extern "C" fn destroyed(_: Ptr, _: Ptr) {
    DESTROYED.store(true, Ordering::Relaxed)
}
#[link(name = "gtk-3")]
unsafe extern "C" {
    fn gtk_init_check(argc: Ptr, argv: Ptr) -> i32;
    fn gtk_window_new(kind: i32) -> Ptr;
    fn gtk_widget_realize(w: Ptr);
    fn gtk_widget_get_window(w: Ptr) -> Ptr;
    fn gtk_container_add(w: Ptr, child: Ptr);
    fn gtk_widget_show_all(w: Ptr);
    fn gtk_widget_hide(w: Ptr);
    fn gtk_widget_destroy(w: Ptr);
    fn gtk_widget_grab_focus(w: Ptr);
    fn gtk_window_resize(w: Ptr, width: i32, height: i32);
    fn gtk_main_iteration_do(block: i32) -> i32;
    fn gtk_events_pending() -> i32;
}
#[link(name = "gdk-3")]
unsafe extern "C" {
    fn gdk_x11_window_get_xid(w: Ptr) -> u64;
    fn gdk_display_get_default() -> Ptr;
    fn gdk_x11_display_get_xdisplay(display: Ptr) -> Ptr;
}
#[link(name = "X11")]
unsafe extern "C" {
    fn XReparentWindow(d: Ptr, xid: u64, parent: u64, x: i32, y: i32) -> i32;
    fn XMoveResizeWindow(d: Ptr, xid: u64, x: i32, y: i32, w: u32, h: u32) -> i32;
    fn XFlush(d: Ptr) -> i32;
}
#[link(name = "gobject-2.0")]
unsafe extern "C" {
    fn g_signal_connect_data(
        obj: Ptr,
        signal: *const c_char,
        callback: *const c_void,
        data: Ptr,
        cleanup: Ptr,
        flags: u32,
    ) -> u64;
    fn g_object_unref(obj: Ptr);
}
#[link(name = "webkit2gtk-4.1")]
unsafe extern "C" {
    fn webkit_web_view_new() -> Ptr;
    fn webkit_web_context_new_ephemeral() -> Ptr;
    fn webkit_web_view_new_with_context(context: Ptr) -> Ptr;
    fn webkit_web_view_load_uri(w: Ptr, url: *const c_char);
    fn webkit_web_view_get_uri(w: Ptr) -> *const c_char;
    fn webkit_web_view_get_title(w: Ptr) -> *const c_char;
    fn webkit_web_view_is_loading(w: Ptr) -> i32;
    fn webkit_web_view_can_go_back(w: Ptr) -> i32;
    fn webkit_web_view_can_go_forward(w: Ptr) -> i32;
    fn webkit_web_view_go_forward(w: Ptr);
    fn webkit_web_view_go_back(w: Ptr);
    fn webkit_web_view_reload(w: Ptr);
    fn webkit_web_view_stop_loading(w: Ptr);
    fn webkit_web_view_set_zoom_level(w: Ptr, level: f64);
    fn webkit_navigation_policy_decision_get_navigation_action(decision: Ptr) -> Ptr;
    fn webkit_navigation_action_get_request(action: Ptr) -> Ptr;
    fn webkit_navigation_action_is_user_gesture(action: Ptr) -> i32;
    fn webkit_uri_request_get_uri(request: Ptr) -> *const c_char;
    fn webkit_policy_decision_ignore(decision: Ptr);
}
unsafe fn text(s: *const c_char) -> String {
    if s.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned()
    }
}
unsafe extern "C" fn policy(view: Ptr, decision: Ptr, kind: i32, _: Ptr) -> i32 {
    if kind != 0 && kind != 1 {
        return 0;
    }
    unsafe {
        let action = webkit_navigation_policy_decision_get_navigation_action(decision);
        let request = webkit_navigation_action_get_request(action);
        let raw = webkit_uri_request_get_uri(request);
        let uri = text(raw);
        if kind == 0 && (web(&uri) || uri == "about:blank" || uri.starts_with("blob:https://")) {
            return 0;
        }
        if kind == 1 && web(&uri) && webkit_navigation_action_is_user_gesture(action) != 0 {
            webkit_web_view_load_uri(view, raw);
        }
        webkit_policy_decision_ignore(decision);
        1
    }
}
pub fn run(parent: usize, private: bool, rx: mpsc::Receiver<Value>) -> Result<()> {
    unsafe {
        if gtk_init_check(null_mut(), null_mut()) == 0 {
            return Err("X11 display unavailable".into());
        }
        let win = gtk_window_new(1);
        let view = if private {
            let context = webkit_web_context_new_ephemeral();
            let v = webkit_web_view_new_with_context(context);
            g_object_unref(context);
            v
        } else {
            webkit_web_view_new()
        };
        if view.is_null() || win.is_null() {
            return Err("Could not initialize WebKit".into());
        }
        g_signal_connect_data(
            view,
            c"decide-policy".as_ptr(),
            policy as *const c_void,
            null_mut(),
            null_mut(),
            0,
        );
        for widget in [win, view] {
            g_signal_connect_data(
                widget,
                c"destroy".as_ptr(),
                destroyed as *const c_void,
                null_mut(),
                null_mut(),
                0,
            );
        }
        gtk_container_add(win, view);
        gtk_widget_realize(win);
        let d = gdk_x11_display_get_xdisplay(gdk_display_get_default());
        let xid = gdk_x11_window_get_xid(gtk_widget_get_window(win));
        XReparentWindow(d, xid, parent as u64, 0, 0);
        XFlush(d);
        let mut last = Value::Null;
        let mut mapped = false;
        'pump: loop {
            for _ in 0..100 {
                if gtk_events_pending() == 0 {
                    break;
                }
                gtk_main_iteration_do(0);
                if DESTROYED.load(Ordering::Relaxed) {
                    return Ok(());
                }
            }
            loop {
                let c = match rx.try_recv() {
                    Ok(c) => c,
                    Err(mpsc::TryRecvError::Disconnected) => break 'pump,
                    _ => break,
                };
                if c["cmd"] == "quit" {
                    break 'pump;
                }
                if let Some(s) = c["visit"].as_str().filter(|s| web(s)) {
                    webkit_web_view_load_uri(view, CString::new(s)?.as_ptr());
                }
                if let Some(r) = c["rect"].as_array().filter(|r| r.len() == 3) {
                    let dim = |i: usize| r[i].as_i64().unwrap_or(1).clamp(1, 32767) as i32;
                    gtk_window_resize(win, dim(1), dim(2));
                    webkit_web_view_set_zoom_level(
                        view,
                        c["zoom"].as_f64().unwrap_or(1.).clamp(0.5, 2.),
                    );
                    let visible = c["show"] == true;
                    if visible && !mapped {
                        gtk_widget_show_all(win);
                        gtk_widget_grab_focus(view)
                    }
                    if !visible && mapped {
                        gtk_widget_hide(win)
                    }
                    mapped = visible;
                    XMoveResizeWindow(d, xid, 0, dim(0), dim(1) as u32, dim(2) as u32);
                    XFlush(d);
                }
                match c["cmd"].as_str() {
                    Some("back") => webkit_web_view_go_back(view),
                    Some("next") => webkit_web_view_go_forward(view),
                    Some("reload") => webkit_web_view_reload(view),
                    Some("stop") => webkit_web_view_stop_loading(view),
                    _ => {}
                }
            }
            emit(
                &mut last,
                &text(webkit_web_view_get_uri(view)),
                &text(webkit_web_view_get_title(view)),
                webkit_web_view_can_go_back(view) != 0,
                webkit_web_view_can_go_forward(view) != 0,
                webkit_web_view_is_loading(view) != 0,
            )?;
            thread::sleep(std::time::Duration::from_millis(if mapped {
                10
            } else {
                45
            }));
        }
        gtk_widget_destroy(win);
    }
    Ok(())
}
