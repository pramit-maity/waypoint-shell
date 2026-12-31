//! WebView2 uses a child HWND so that its own compositor and input are retained.
use super::*;
use std::{cell::Cell, rc::Rc};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    Win32::{
        Foundation::{HWND, RECT},
        System::Com::*,
        UI::WindowsAndMessaging::*,
    },
    core::{BOOL, HSTRING, Interface, PWSTR, w},
};
pub fn run(parent: usize, private: bool, rx: mpsc::Receiver<Value>) -> super::Result<()> {
    // All COM calls and all HWND ownership are restricted to this STA.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let parent = HWND(parent as _);
        let host = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            w!("STATIC"),
            w!("Waypoint site"),
            WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            0,
            0,
            1,
            1,
            Some(parent),
            None,
            None,
            None,
        )?;
        let (tx, ready) = mpsc::channel();
        CreateCoreWebView2EnvironmentCompletedHandler::wait_for_async_operation(
            Box::new(|h| CreateCoreWebView2Environment(&h).map_err(Error::WindowsError)),
            Box::new(move |ok, env| {
                let _ = tx.send(ok.and_then(|_| env.ok_or_else(windows::core::Error::from_thread)));
                Ok(())
            }),
        )?;
        let env: ICoreWebView2Environment10 = ready.recv()??.cast()?;
        let options = env.CreateCoreWebView2ControllerOptions()?;
        options.SetIsInPrivateModeEnabled(private)?;
        let (tx, ready) = mpsc::channel();
        CreateCoreWebView2ControllerCompletedHandler::wait_for_async_operation(
            Box::new(move |h| {
                env.CreateCoreWebView2ControllerWithOptions(host, &options, &h)
                    .map_err(Error::WindowsError)
            }),
            Box::new(move |ok, ctl| {
                let _ = tx.send(ok.and_then(|_| ctl.ok_or_else(windows::core::Error::from_thread)));
                Ok(())
            }),
        )?;
        let ctl = ready.recv()??;
        let view = ctl.CoreWebView2()?;
        let settings = view.Settings()?;
        settings.SetIsWebMessageEnabled(false)?;
        settings.SetAreHostObjectsAllowed(false)?;
        let mut token = 0;
        let busy = Rc::new(Cell::new(false));
        let loading = busy.clone();
        view.add_NavigationStarting(
            &NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(a) = args {
                    let mut s = PWSTR::null();
                    a.Uri(&mut s)?;
                    if !web(&take_pwstr(s)) {
                        a.SetCancel(true)?;
                    } else {
                        loading.set(true)
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let done = busy.clone();
        view.add_NavigationCompleted(
            &NavigationCompletedEventHandler::create(Box::new(move |_, _| {
                done.set(false);
                Ok(())
            })),
            &mut token,
        )?;
        view.add_NewWindowRequested(
            &NewWindowRequestedEventHandler::create(Box::new(move |sender, args| {
                if let (Some(v), Some(a)) = (sender, args) {
                    a.SetHandled(true)?;
                    let mut s = PWSTR::null();
                    a.Uri(&mut s)?;
                    let dest = take_pwstr(s);
                    let mut gesture = BOOL::default();
                    a.IsUserInitiated(&mut gesture)?;
                    if gesture.as_bool() && web(&dest) {
                        v.Navigate(&HSTRING::from(dest))?
                    }
                }
                Ok(())
            })),
            &mut token,
        )?;
        let mut last = Value::Null;
        let mut msg = MSG::default();
        'pump: loop {
            for _ in 0..128 {
                if !PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    break;
                }
                if msg.message == WM_QUIT {
                    break 'pump;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if !IsWindow(Some(parent)).as_bool() {
                break;
            }
            loop {
                let c = match rx.try_recv() {
                    Ok(c) => c,
                    Err(mpsc::TryRecvError::Disconnected) => break 'pump,
                    _ => break,
                };
                if let Some(url) = c["visit"].as_str().filter(|s| web(s)) {
                    view.Navigate(&HSTRING::from(url))?
                }
                if let Some(r) = c["rect"].as_array().filter(|r| r.len() == 3) {
                    let dim = |i: usize| r[i].as_i64().unwrap_or(1).clamp(1, 32767) as i32;
                    MoveWindow(host, 0, dim(0), dim(1), dim(2), true)?;
                    ctl.SetBounds(RECT {
                        left: 0,
                        top: 0,
                        right: dim(1),
                        bottom: dim(2),
                    })?;
                    ctl.SetZoomFactor(c["zoom"].as_f64().unwrap_or(1.).clamp(0.5, 2.))?;
                    let visible = c["show"] == true;
                    ctl.SetIsVisible(visible)?;
                    let _ = ShowWindow(host, if visible { SW_SHOWNA } else { SW_HIDE });
                    ctl.NotifyParentWindowPositionChanged()?;
                }
                match c["cmd"].as_str() {
                    Some("back") => {
                        let _ = view.GoBack();
                    }
                    Some("next") => {
                        let _ = view.GoForward();
                    }
                    Some("reload") => view.Reload()?,
                    Some("stop") => view.Stop()?,
                    _ => {}
                }
            }
            let (mut url, mut title) = (PWSTR::null(), PWSTR::null());
            let (mut back, mut next) = (BOOL::default(), BOOL::default());
            view.Source(&mut url)?;
            view.DocumentTitle(&mut title)?;
            view.CanGoBack(&mut back)?;
            view.CanGoForward(&mut next)?;
            emit(
                &mut last,
                &take_pwstr(url),
                &take_pwstr(title),
                back.as_bool(),
                next.as_bool(),
                busy.get(),
            )?;
            MsgWaitForMultipleObjects(None, false, 16, QS_ALLINPUT);
        }
        ctl.Close()?;
        let _ = DestroyWindow(host);
    }
    Ok(())
}
