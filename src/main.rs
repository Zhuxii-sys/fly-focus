#![windows_subsystem = "windows"]
#![allow(unsafe_op_in_unsafe_fn)]
use std::{
    cell::RefCell,
    collections::HashMap,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            DirectWrite::*,
            Gdi::*,
        },
        System::{Diagnostics::Debug::MessageBeep, LibraryLoader::GetModuleHandleW},
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
    core::*,
};
const MODES: [&str; 3] = ["专注", "短休息", "长休息"];
const DARK: u32 = 0x3c444e;
const BG: u32 = 0xf4f6f6;
const INK: u32 = 0x171d23;
const MUTED: u32 = 0x64707c;
const WHITE: u32 = 0xffffff;
const TEAL: u32 = 0x178ba4;
const WIDTH: i32 = 900;
const HEIGHT: i32 = 560;
struct Clock {
    mode: usize,
    mins: [u64; 3],
    left: Duration,
    end: Option<Instant>,
    count: u64,
    total: u64,
    done: bool,
}
impl Clock {
    fn new() -> Self {
        Self {
            mode: 0,
            mins: [25, 5, 15],
            left: Duration::from_secs(1500),
            end: None,
            count: 0,
            total: 0,
            done: false,
        }
    }
    fn full(&self) -> Duration {
        Duration::from_secs(self.mins[self.mode] * 60)
    }
    fn reset(&mut self, m: usize) {
        self.mode = m;
        self.end = None;
        self.left = self.full();
        self.done = false;
    }
    fn tick(&mut self, now: Instant) -> bool {
        if let Some(e) = self.end {
            self.left = e.saturating_duration_since(now);
            if self.left.is_zero() {
                self.end = None;
                self.done = true;
                if self.mode == 0 {
                    self.count += 1;
                    self.total += self.mins[0];
                }
                return true;
            }
        }
        false
    }
    fn toggle(&mut self, now: Instant) {
        if self.end.is_some() {
            self.tick(now);
            self.end = None;
        } else {
            if self.done {
                self.reset(if self.mode != 0 {
                    0
                } else if self.count % 4 == 0 {
                    2
                } else {
                    1
                });
            }
            self.end = Some(now + self.left);
        }
    }
}
fn color(v: u32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: (v >> 16) as f32 / 255.,
        g: ((v >> 8) & 255) as f32 / 255.,
        b: (v & 255) as f32 / 255.,
        a: 1.,
    }
}
struct Canvas {
    rt: ID2D1HwndRenderTarget,
    brush: ID2D1SolidColorBrush,
    dw: IDWriteFactory,
    fonts: HashMap<(i32, bool, bool), IDWriteTextFormat>,
}
impl Canvas {
    unsafe fn new(h: HWND, dpi: u32) -> Result<Self> {
        let f: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let dw = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let mut r = RECT::default();
        GetClientRect(h, &mut r)?;
        let rt = f.CreateHwndRenderTarget(
            &D2D1_RENDER_TARGET_PROPERTIES {
                dpiX: dpi as f32,
                dpiY: dpi as f32,
                ..Default::default()
            },
            &D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd: h,
                pixelSize: D2D_SIZE_U {
                    width: r.right as _,
                    height: r.bottom as _,
                },
                ..Default::default()
            },
        )?;
        let brush = rt.CreateSolidColorBrush(&color(WHITE), None)?;
        Ok(Self {
            rt,
            brush,
            dw,
            fonts: HashMap::new(),
        })
    }
    unsafe fn panel(&self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
        self.brush.SetColor(&color(c));
        self.rt.FillRoundedRectangle(
            &D2D1_ROUNDED_RECT {
                rect: rect(x, y, w, h),
                radiusX: r as _,
                radiusY: r as _,
            },
            &self.brush,
        )
    }
    unsafe fn text(
        &mut self,
        s: &str,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        size: i32,
        b: bool,
        center: bool,
        c: u32,
    ) -> Result<()> {
        let key = (size, b, center);
        if let std::collections::hash_map::Entry::Vacant(entry) = self.fonts.entry(key) {
            let font = self.dw.CreateTextFormat(
                if size > 60 {
                    w!("Segoe UI")
                } else {
                    w!("Microsoft YaHei UI")
                },
                None,
                if b {
                    DWRITE_FONT_WEIGHT_BOLD
                } else {
                    DWRITE_FONT_WEIGHT_NORMAL
                },
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size as _,
                w!("zh-CN"),
            )?;
            font.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            if center {
                font.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
            }
            entry.insert(font);
        }
        self.brush.SetColor(&color(c));
        self.rt.DrawText(
            &s.encode_utf16().collect::<Vec<_>>(),
            &self.fonts[&key],
            &rect(x, y, w, h),
            &self.brush,
            D2D1_DRAW_TEXT_OPTIONS_NONE,
            DWRITE_MEASURING_MODE_NATURAL,
        );
        Ok(())
    }
}
fn rect(x: i32, y: i32, w: i32, h: i32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: x as _,
        top: y as _,
        right: (x + w) as _,
        bottom: (y + h) as _,
    }
}
struct App {
    clock: Clock,
    canvas: Option<Canvas>,
    dpi: u32,
    hover: i32,
}
fn hit(x: i32, y: i32) -> i32 {
    for (i, (a, b, w, h)) in [
        (222, 12, 64, 42),
        (292, 12, 76, 42),
        (374, 12, 76, 42),
        (358, 298, 210, 48),
        (580, 298, 100, 48),
        (408, 114, 42, 42),
        (648, 114, 42, 42),
    ]
    .into_iter()
    .enumerate()
    {
        if x >= a && x < a + w && y >= b && y < b + h {
            return i as i32;
        }
    }
    -1
}
impl App {
    unsafe fn paint(&mut self, h: HWND) -> Result<()> {
        if self.canvas.is_none() {
            self.canvas = Some(Canvas::new(h, self.dpi)?);
        }
        let p = self.canvas.as_mut().unwrap();
        let c = &self.clock;
        let hover = self.hover;
        let accent = [TEAL, 0x298262, 0x705ca2][c.mode];
        let state = if c.done {
            "计时完成"
        } else if c.end.is_some() {
            ["正在专注", "短休息中", "长休息中"][c.mode]
        } else if c.left < c.full() {
            "已暂停"
        } else {
            "准备开始"
        };
        let action = if c.done {
            if c.mode != 0 {
                "开始专注"
            } else if c.count % 4 == 0 {
                "开始长休息"
            } else {
                "开始短休息"
            }
        } else if c.end.is_some() {
            "暂停"
        } else if c.left < c.full() {
            "继续"
        } else {
            ["开始专注", "开始短休息", "开始长休息"][c.mode]
        };
        p.rt.BeginDraw();
        p.rt.Clear(Some(&color(BG)));
        p.panel(0, 0, 198, 560, 0, DARK);
        p.text(state, 20, 20, 170, 44, 25, true, false, WHITE)?;
        p.text(
            &format!("第 {} 轮  /  {}", c.count / 4 + 1, MODES[c.mode]),
            21,
            67,
            170,
            32,
            14,
            false,
            false,
            0xc9d2db,
        )?;
        for i in 0..4 {
            p.panel(
                21 + i * 39,
                111,
                32,
                6,
                3,
                if i < (c.count % 4) as i32 {
                    0x56d4db
                } else {
                    0x5d6873
                },
            );
        }
        p.text(
            "每 4 次专注后长休息",
            21,
            128,
            170,
            26,
            13,
            false,
            false,
            0xc9d2db,
        )?;
        p.text("番茄钟", 21, 495, 160, 28, 17, true, false, WHITE)?;
        p.text("Fly Focus", 21, 519, 160, 22, 11, false, false, 0xc9d2db)?;
        for (i, (x, w)) in [(222, 64), (292, 76), (374, 76)].into_iter().enumerate() {
            if hover == i as i32 {
                p.panel(x, 12, w, 42, 6, 0xe6ebed);
            }
            p.text(
                MODES[i],
                x,
                12,
                w,
                42,
                17,
                i == c.mode,
                true,
                if i == c.mode { INK } else { MUTED },
            )?;
            if i == c.mode {
                p.panel(x + 11, 51, w - 22, 3, 1, INK);
            }
        }
        p.text(
            "空格  开始 / 暂停     R  重置",
            661,
            12,
            215,
            42,
            13,
            false,
            true,
            MUTED,
        )?;
        p.panel(222, 68, 654, 307, 9, WHITE);
        p.panel(222, 68, 654, 6, 3, accent);
        p.text(
            &format!("{}分钟  ·  {}", c.mins[c.mode], MODES[c.mode]),
            450,
            114,
            198,
            42,
            17,
            true,
            true,
            INK,
        )?;
        for (id, x, label) in [(5, 408, "−"), (6, 648, "+")] {
            p.panel(x, 114, 42, 42, 7, if hover == id { 0xe3edef } else { BG });
            p.text(
                label,
                x,
                113,
                42,
                42,
                21,
                false,
                true,
                if c.end.is_some() { 0xbcc5cc } else { INK },
            )?;
        }
        let sec = c.left.as_secs_f64().ceil() as u64;
        p.text(
            &format!("{:02}:{:02}", sec / 60, sec % 60),
            222,
            150,
            654,
            117,
            90,
            true,
            true,
            INK,
        )?;
        p.panel(358, 269, 382, 5, 2, 0xe6ebee);
        let progress = 1. - c.left.as_secs_f64() / c.full().as_secs_f64();
        let n = (382. * progress).round() as i32;
        if n > 0 {
            p.panel(358, 269, n, 5, 2, accent);
        }
        p.panel(358, 298, 210, 48, 7, if hover == 3 { DARK } else { accent });
        p.text(action, 358, 298, 210, 48, 18, true, true, WHITE)?;
        p.panel(580, 298, 100, 48, 7, if hover == 4 { 0xe3edef } else { BG });
        p.text("重置", 580, 298, 100, 48, 16, true, true, INK)?;
        p.text("本次统计", 224, 387, 120, 39, 17, true, false, INK)?;
        p.text("关闭窗口后清零", 732, 387, 145, 39, 13, false, true, MUTED)?;
        for (i, (label, value, col)) in [
            ("完成专注", format!("{} 次", c.count), INK),
            ("累计专注", format!("{} 分钟", c.total), accent),
            (
                "距离长休息",
                format!(
                    "{} 次",
                    if c.done && c.mode == 0 && c.count % 4 == 0 {
                        0
                    } else {
                        4 - c.count % 4
                    }
                ),
                0x705ca2,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 222 + i as i32 * 221;
            p.panel(x, 430, 212, 103, 9, WHITE);
            p.text(label, x, 441, 212, 30, 15, false, true, MUTED)?;
            p.text(&value, x, 470, 212, 48, 25, true, true, col)?;
        }
        p.rt.EndDraw(None, None)
    }
}
thread_local! {static APP:RefCell<App>=RefCell::new(App{clock:Clock::new(),canvas:None,dpi:96,hover:-1});}
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_DESTROY => PostQuitMessage(0),
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let _ = BeginPaint(h, &mut ps);
            let result = APP.with_borrow_mut(|a| a.paint(h));
            let _ = EndPaint(h, &ps);
            if let Err(e) = result {
                APP.with_borrow_mut(|a| a.canvas = None);
                if e.code() == D2DERR_RECREATE_TARGET {
                    let _ = InvalidateRect(Some(h), None, false);
                } else {
                    show_error(e);
                    PostQuitMessage(1);
                }
            }
        }
        WM_TIMER | WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_KEYDOWN => {
            let mut ring = false;
            let mut running = false;
            let redraw = APP.with_borrow_mut(|a| {
                let x = (l.0 as i16 as i32) * 96 / a.dpi as i32;
                let y = ((l.0 >> 16) as i16 as i32) * 96 / a.dpi as i32;
                let mut id = hit(x, y);
                if m == WM_MOUSEMOVE {
                    if a.hover == id {
                        return false;
                    }
                    a.hover = id;
                    return true;
                }
                if m == WM_KEYDOWN {
                    if l.0 & (1 << 30) != 0 {
                        return false;
                    }
                    id = match w.0 {
                        32 => 3,
                        82 => 4,
                        _ => return false,
                    };
                }
                let c = &mut a.clock;
                let now = Instant::now();
                let old = c.left.as_secs_f64().ceil();
                ring = c.tick(now);
                if m == WM_TIMER && !ring && old == c.left.as_secs_f64().ceil() {
                    return false;
                }
                if m != WM_TIMER && !ring {
                    let mode = c.mode;
                    match id {
                        0..=2 if mode != id as usize => c.reset(id as usize),
                        3 => c.toggle(now),
                        4 => c.reset(mode),
                        5 | 6 if c.end.is_none() => {
                            c.mins[mode] = (c.mins[mode] as i32 + if id == 5 { -1 } else { 1 })
                                .clamp(1, 99) as u64;
                            c.reset(mode)
                        }
                        _ => {}
                    }
                }
                running = c.end.is_some();
                true
            });
            if redraw {
                if m != WM_MOUSEMOVE {
                    if running {
                        SetTimer(Some(h), 1, 150, None);
                    } else {
                        let _ = KillTimer(Some(h), 1);
                    }
                }
                let _ = InvalidateRect(Some(h), None, false);
            }
            if ring {
                let _ = MessageBeep(MB_ICONINFORMATION);
                let _ = FlashWindow(h, true);
            }
        }
        _ => return DefWindowProcW(h, m, w, l),
    }
    LRESULT(0)
}
unsafe fn show_error(e: Error) {
    let _ = MessageBoxW(
        None,
        &HSTRING::from(e.to_string()),
        w!("番茄钟"),
        MB_ICONERROR,
    );
}
unsafe fn run() -> Result<()> {
    let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
    let dpi = GetDpiForSystem();
    APP.with_borrow_mut(|a| a.dpi = dpi);
    let instance: HINSTANCE = GetModuleHandleW(None)?.into();
    let name = w!("FlyFocus");
    let wc = WNDCLASSW {
        hInstance: instance,
        lpszClassName: name,
        lpfnWndProc: Some(proc),
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        ..Default::default()
    };
    if RegisterClassW(&wc) == 0 {
        return Err(Error::from_thread());
    }
    let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
    let mut r = RECT {
        right: WIDTH * dpi as i32 / 96,
        bottom: HEIGHT * dpi as i32 / 96,
        ..Default::default()
    };
    AdjustWindowRectExForDpi(&mut r, style, false, WINDOW_EX_STYLE(0), dpi)?;
    let h = CreateWindowExW(
        WINDOW_EX_STYLE(0),
        name,
        w!("番茄钟  ·  Fly Focus"),
        style,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        r.right - r.left,
        r.bottom - r.top,
        None,
        None,
        Some(instance),
        None,
    )?;
    let _ = ShowWindow(h, SW_SHOW);
    let mut msg = MSG::default();
    while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
        DispatchMessageW(&msg);
    }
    Ok(())
}
fn main() {
    unsafe {
        if let Err(e) = run() {
            show_error(e)
        }
    }
}
#[test]
fn cycle() {
    let mut c = Clock::new();
    let t = Instant::now();
    c.toggle(t);
    c.toggle(t + Duration::from_secs(3));
    assert_eq!(c.left.as_secs(), 1497);
    c.toggle(t + Duration::from_secs(10));
    assert!(c.tick(t + Duration::from_secs(1507)));
    assert!(!c.tick(t + Duration::from_secs(1508)));
    assert_eq!(c.total, 25);
    c.toggle(t);
    assert_eq!(c.mode, 1);
    c.count = 3;
    c.reset(0);
    c.toggle(t);
    assert!(c.tick(t + c.full()));
    c.toggle(t);
    assert_eq!(c.mode, 2);
}
