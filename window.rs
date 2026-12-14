use std::time::{Duration, Instant};
use tao::{
    dpi::{LogicalSize, PhysicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Icon, Theme, WindowBuilder},
};
use wry::{NewWindowResponse, WebContext, WebViewBuilder};
#[path = "memory_mode.rs"]
mod memory_mode;
#[cfg(feature = "preview")]
pub static TEST_LEVEL: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

const TITLE: &str = "모아  ·  공모전과 해커톤";

pub fn activate() -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> isize;
        fn IsIconic(window: isize) -> i32;
        fn ShowWindowAsync(window: isize, mode: i32) -> i32;
        fn SetForegroundWindow(window: isize) -> i32;
    }
    let title: Vec<_> = TITLE.encode_utf16().chain(Some(0)).collect();
    // The title lives through the synchronous lookup. Windows owns the returned handle.
    unsafe {
        let handle = FindWindowW(std::ptr::null(), title.as_ptr());
        if handle == 0 {
            return false;
        }
        if IsIconic(handle) != 0 {
            ShowWindowAsync(handle, 9);
        }
        SetForegroundWindow(handle);
    }
    true
}

fn icon() -> Option<Icon> {
    Icon::from_rgba(
        include_bytes!(concat!(env!("OUT_DIR"), "/moa.rgba")).to_vec(),
        64,
        64,
    )
    .ok()
}
pub fn launch(smoke: bool) -> Result<(), Box<dyn std::error::Error>> {
    let events = EventLoopBuilder::<bool>::with_user_event().build();
    let monitor = events
        .primary_monitor()
        .ok_or("화면 크기를 확인할 수 없습니다")?;
    let scale = monitor.scale_factor();
    let screen = monitor.size().to_logical::<f64>(scale);
    let size = LogicalSize::new(
        (screen.width * 0.78).clamp(680., 1120.),
        (screen.height * 0.8).clamp(520., 778.),
    );
    let at = monitor.position();
    let pos = PhysicalPosition::new(
        at.x + ((screen.width - size.width) * scale / 2.) as i32,
        at.y + ((screen.height - size.height) * scale * 0.38) as i32,
    );
    let win = WindowBuilder::new()
        .with_title(TITLE)
        .with_theme(Some(Theme::Dark))
        .with_window_icon(icon())
        .with_visible(!smoke)
        .with_inner_size(size)
        .with_min_inner_size(LogicalSize::new(600., 480.))
        .with_position(pos)
        .build(&events)?;
    let profile = if smoke {
        std::env::temp_dir().join(format!("moa-test-{}", std::process::id()))
    } else {
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("저장 경로 없음")?)
            .join("Moa")
    };
    let mut context = WebContext::new(Some(profile.join("WebView")));
    let proxy = events.create_proxy();
    let mut ui = WebViewBuilder::new_with_web_context(&mut context)
        .with_background_color((20, 21, 24, 255))
        .with_clipboard(true)
        .with_navigation_handler(|url| {
            url.starts_with(&format!("{}/", super::ORIGIN))
                || url == "about:blank"
                || url.starts_with(&format!("blob:{}/", super::ORIGIN))
        })
        .with_new_window_req_handler(|url, _| {
            if url.starts_with("https://") && !url.chars().any(char::is_control) {
                super::open_external(&url, false);
            }
            NewWindowResponse::Deny
        })
        .with_url(format!("{}/", super::ORIGIN));
    if smoke {
        ui=ui.with_initialization_script("window.moaSmoke=true;addEventListener('load',()=>setTimeout(()=>window.ipc.postMessage(document.querySelectorAll('#schedule:not([hidden]) .hourDay').length===7&&window.moa&&innerWidth>500&&!document.querySelector('#dialog').open?'ready':'failed'),150))")
   .with_ipc_handler(move|m|{let _=proxy.send_event(m.body()=="ready");});
    }
    let view = ui.build(&win)?;
    memory_mode::attach_memory_opt(&win, &view);
    let until = Instant::now() + Duration::from_secs(22);
    events.run(move |event, _, flow| {
        let _keep = (&win, &view, &context);
        *flow = if smoke {
            ControlFlow::WaitUntil(until)
        } else {
            ControlFlow::Wait
        };
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => *flow = ControlFlow::Exit,
            Event::UserEvent(ok) if smoke => {
                *flow = ControlFlow::ExitWithCode(if ok { 0 } else { 3 })
            }
            _ if smoke && Instant::now() >= until => *flow = ControlFlow::ExitWithCode(4),
            _ => (),
        }
    })
}
