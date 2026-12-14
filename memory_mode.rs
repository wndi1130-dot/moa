pub fn attach_memory_opt(win: &tao::window::Window, view: &wry::WebView) {
    use std::{cell::Cell, rc::Rc};
    use tao::platform::windows::WindowExtWindows;
    use webview2_com::Microsoft::Web::WebView2::Win32 as wv;
    use windows_core::Interface;
    use wry::WebViewExtWindows;
    type Proc = unsafe extern "system" fn(isize, u32, usize, isize, usize, usize) -> isize;
    #[link(name = "comctl32")]
    unsafe extern "system" {
        fn SetWindowSubclass(hwnd: isize, pfn: Proc, id: usize, data: usize) -> i32;
        fn RemoveWindowSubclass(hwnd: isize, pfn: Proc, id: usize) -> i32;
        fn DefSubclassProc(hwnd: isize, msg: u32, wp: usize, lp: isize) -> isize;
    }
    // WebView를 만든 동일 UI 스레드에서만 읽고 쓴다. 창 파괴 시 마지막 참조를 해제한다.
    struct State {
        mem: wv::ICoreWebView2_19,
        low: Cell<bool>,
    }
    // WM_NCDESTROY에서 등록을 끝낸다. COM 재진입 동안은 아래에서 참조를 하나 더 보유한다.
    unsafe extern "system" fn proc(
        hwnd: isize,
        msg: u32,
        wp: usize,
        lp: isize,
        id: usize,
        data: usize,
    ) -> isize {
        if msg == 0x0082 {
            unsafe {
                RemoveWindowSubclass(hwnd, proc, id);
                if data != 0 {
                    drop(Rc::from_raw(data as *const State));
                }
            }
            return unsafe { DefSubclassProc(hwnd, msg, wp, lp) };
        }
        let want = match (msg, wp) {
            (0x0005, 1) => Some(true),
            (0x0005, 0 | 2) => Some(false),
            (0x0006, w) if (w & 0xffff) != 0 && ((w >> 16) & 0xffff) == 0 => Some(false),
            _ => None,
        };
        if let Some(low) = want.filter(|_| data != 0) {
            let st = unsafe {
                Rc::increment_strong_count(data as *const State);
                Rc::from_raw(data as *const State)
            };
            let lv = if low {
                wv::COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            } else {
                wv::COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
            };
            if low != st.low.replace(low) {
                if unsafe { st.mem.SetMemoryUsageTargetLevel(lv) }.is_err() {
                    st.low.set(!low);
                }
                #[cfg(feature = "preview")]
                {
                    let mut actual = wv::COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL;
                    if unsafe { st.mem.MemoryUsageTargetLevel(&mut actual) }.is_ok() && actual == lv
                    {
                        super::TEST_LEVEL.store(
                            if low { 1 } else { 2 },
                            std::sync::atomic::Ordering::Relaxed,
                        );
                    }
                }
            }
        }
        unsafe { DefSubclassProc(hwnd, msg, wp, lp) }
    }
    let Ok(mem) = view.webview().cast::<wv::ICoreWebView2_19>() else {
        return;
    };
    let low = win.is_minimized()
        && unsafe { mem.SetMemoryUsageTargetLevel(wv::COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW) }
            .is_ok();
    let ptr = Rc::into_raw(Rc::new(State {
        mem,
        low: Cell::new(low),
    }));
    if unsafe { SetWindowSubclass(win.hwnd(), proc, 1, ptr as usize) } == 0 {
        unsafe {
            drop(Rc::from_raw(ptr));
        }
    }
}
