// RamGuard 1.0 — Wise-style automatic memory optimizer for Windows.
// White + orange modern UI · live RAM number in the tray · silent autostart.
// Pure Rust, zero third-party crates. Built natively on the target PC.
#![windows_subsystem = "windows"]
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, unused)]

use std::ffi::CString;
use std::os::windows::process::CommandExt;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------- basic types
#[allow(non_camel_case_types)]
type BOOL = i32;
type HWND = *mut core::ffi::c_void;
type HDC = *mut core::ffi::c_void;
type HICON = *mut core::ffi::c_void;
type HBITMAP = *mut core::ffi::c_void;
type HBRUSH = *mut core::ffi::c_void;
type HFONT = *mut core::ffi::c_void;
type HGDIOBJ = *mut core::ffi::c_void;
type HMENU = *mut core::ffi::c_void;
type HCURSOR = *mut core::ffi::c_void;
type HMODULE = *mut core::ffi::c_void;
type HANDLE = *mut core::ffi::c_void;
type HINSTANCE = *mut core::ffi::c_void;
type LRESULT = isize;
type WPARAM = usize;
type LPARAM = isize;
type WNDPROC = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

const TRUE: BOOL = 1;
const FALSE: BOOL = 0;

// ---------------------------------------------------------------- constants
const WM_TIMER: u32 = 0x113;
const WM_PAINT: u32 = 0x000F;
const WM_DESTROY: u32 = 2;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_NCHITTEST: u32 = 0x0084;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_NULL: u32 = 0;

const TRAY_MSG: u32 = 0x0401; // WM_USER+1
const WM_APP_SHOW: u32 = 0x0403; // WM_USER+3

const NIM_ADD: u32 = 0;
const NIM_MODIFY: u32 = 1;
const NIM_DELETE: u32 = 2;
const NIF_MESSAGE: u32 = 1;
const NIF_ICON: u32 = 2;
const NIF_TIP: u32 = 4;

const WS_POPUP: u32 = 0x8000_0000;
const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;

const HTCLIENT: LRESULT = 1;
const HTCAPTION: LRESULT = 2;

const DT_CENTER: u32 = 0x1;
const DT_VCENTER: u32 = 0x4;
const DT_SINGLELINE: u32 = 0x20;
const DT_NOPREFIX: u32 = 0x800;

const TPM_RETURNCMD: u32 = 0x0100;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const MF_SEPARATOR: u32 = 0x800;

const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const SM_CXSMICON: i32 = 49;
const LOGPIXELSX: i32 = 88;

const TME_LEAVE: u32 = 2;

const SRCCOPY: u32 = 0x00CC_0020;
const BI_RGB: u32 = 0;
const DIB_RGB_COLORS: u32 = 0;

const TH32CS_SNAPPROCESS: u32 = 2;
const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
const PROCESS_SET_QUOTA: u32 = 0x0100;

const TOKEN_QUERY: u32 = 0x8;
const TOKEN_ADJUST_PRIVILEGES: u32 = 0x20;
const SE_PRIVILEGE_ENABLED: u32 = 2;

const SystemMemoryListInformation: i32 = 80;
const MemoryEmptyWorkingSets: u32 = 2;
const MemoryPurgeStandbyList: u32 = 4;

const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
const DWMWCP_ROUND: u32 = 2;

const ERROR_ALREADY_EXISTS: u32 = 183;
const INVALID_HANDLE_AS_USIZE: usize = usize::MAX;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const INFINITE: u32 = 0xFFFF_FFFF;
const SYNCHRONIZE: u32 = 0x0010_0000;
const EVENT_MODIFY_STATE: u32 = 0x0002;

// colors — GDI COLORREF is 0x00BBGGRR
const C_WHITE: u32 = 0x00FF_FFFF;
const C_ORANGE: u32 = 0x0016_73F9; // #F97316
const C_DARK: u32 = 0x0037_291F; // #1F2937
const C_GRAY: u32 = 0x0080_726B; // #6B7280
const C_XGRAY: u32 = 0x00AF_A39C; // #9CA3AF
// colors — GDI+ ARGB is 0xAARRGGBB
const A_WHITE: u32 = 0xFFFF_FFFF;
const A_ORANGE: u32 = 0xFFF9_7316;
const A_ORANGE_DK: u32 = 0xFFEA_580C;
const A_TRACK: u32 = 0xFFF3_F4F6;
const A_BORDER: u32 = 0xFFE5_E7EB;
const A_GRAY: u32 = 0xFF6B_7280;

// ---------------------------------------------------------------- shared state
static INTERVAL: AtomicU32 = AtomicU32::new(3); // seconds, 0 = off
static LAST_SWEEP: AtomicU64 = AtomicU64::new(0);
static SWEEP_NOW: AtomicBool = AtomicBool::new(false);
static FREED_MB: AtomicI64 = AtomicI64::new(-1);
static LOAD: AtomicU32 = AtomicU32::new(0);
static TOTAL_B: AtomicU64 = AtomicU64::new(0);
static AVAIL_B: AtomicU64 = AtomicU64::new(0);
static TRAY_ADDED: AtomicBool = AtomicBool::new(false);
static TRAY_ICON_H: AtomicUsize = AtomicUsize::new(0);
static HWND_MAIN: AtomicUsize = AtomicUsize::new(0);
static TASKBAR_MSG: AtomicU32 = AtomicU32::new(0);
static HOVER_BTN: AtomicBool = AtomicBool::new(false);
static HOVER_CHIP: AtomicI64 = AtomicI64::new(-1);
static APPDATA_DIR: OnceLock<String> = OnceLock::new();

// ---------------------------------------------------------------- structs
#[allow(non_snake_case)]
#[repr(C)]
#[derive(Clone, Copy)]
struct POINT {
    x: i32,
    y: i32,
}
#[allow(non_snake_case)]
#[repr(C)]
#[derive(Clone, Copy)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
impl RECT {
    fn inside(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
    fn w(&self) -> i32 {
        self.right - self.left
    }
    fn h(&self) -> i32 {
        self.bottom - self.top
    }
}
#[allow(non_snake_case)]
#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    wParam: WPARAM,
    lParam: LPARAM,
    time: u32,
    pt: POINT,
    lPrivate: usize,
}
#[allow(non_snake_case)]
#[repr(C)]
struct WNDCLASSEXW {
    cbSize: u32,
    style: u32,
    lpfnWndProc: Option<WNDPROC>,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: HINSTANCE,
    hIcon: HICON,
    hCursor: HCURSOR,
    hbrBackground: HBRUSH,
    lpszMenuName: *const u16,
    lpszClassName: *const u16,
    hIconSm: HICON,
}
#[allow(non_snake_case)]
#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    fErase: BOOL,
    rcPaint: RECT,
    fRestore: BOOL,
    fIncUpdate: BOOL,
    rgbReserved: [u8; 32],
}
#[allow(non_snake_case)]
#[repr(C)]
struct TRACKMOUSEEVENT {
    cbSize: u32,
    dwFlags: u32,
    hwndTrack: HWND,
    dwHoverTime: u32,
}
#[allow(non_snake_case)]
#[repr(C)]
struct BITMAPINFOHEADER {
    biSize: u32,
    biWidth: i32,
    biHeight: i32,
    biPlanes: u16,
    biBitCount: u16,
    biCompression: u32,
    biSizeImage: u32,
    biXPelsPerMeter: i32,
    biYPelsPerMeter: i32,
    biClrUsed: u32,
    biClrImportant: u32,
}
#[allow(non_snake_case)]
#[repr(C)]
struct BITMAPINFO {
    bmiHeader: BITMAPINFOHEADER,
    bmiColors: [u32; 1],
}
#[allow(non_snake_case)]
#[repr(C)]
struct ICONINFO {
    fIcon: BOOL,
    xHotspot: u32,
    yHotspot: u32,
    hbmMask: HBITMAP,
    hbmColor: HBITMAP,
}
#[allow(non_snake_case)]
#[repr(C)]
struct NOTIFYICONDATAW {
    cbSize: u32,
    hWnd: HWND,
    uID: u32,
    uFlags: u32,
    uCallbackMessage: u32,
    hIcon: HICON,
    szTip: [u16; 128],
    dwState: u32,
    dwStateMask: u32,
    szInfo: [u16; 256],
    uVersion: u32,
    szInfoTitle: [u16; 64],
    dwInfoFlags: u32,
    guidItem: [u8; 16],
    hBalloonIcon: HICON,
}
#[allow(non_snake_case)]
#[repr(C)]
struct MEMORYSTATUSEX {
    dwLength: u32,
    dwMemoryLoad: u32,
    ullTotalPhys: u64,
    ullAvailPhys: u64,
    ullTotalPageFile: u64,
    ullAvailPageFile: u64,
    ullTotalVirtual: u64,
    ullAvailVirtual: u64,
    ullAvailExtendedVirtual: u64,
}
#[allow(non_snake_case)]
#[repr(C)]
struct PROCESSENTRY32W {
    dwSize: u32,
    cntUsage: u32,
    th32ProcessID: u32,
    th32DefaultHeapID: usize,
    th32ModuleID: u32,
    cntThreads: u32,
    th32ParentProcessID: u32,
    pcPriClassBase: i32,
    dwFlags: u32,
    szExeFile: [u16; 260],
}
#[allow(non_snake_case)]
#[repr(C)]
#[derive(Clone, Copy)]
struct LUID {
    LowPart: u32,
    HighPart: i32,
}
#[allow(non_snake_case)]
#[repr(C)]
#[derive(Clone, Copy)]
struct LUID_AND_ATTRIBUTES {
    Luid: LUID,
    Attributes: u32,
}
#[allow(non_snake_case)]
#[repr(C)]
struct TOKEN_PRIVILEGES {
    PrivilegeCount: u32,
    Privileges: [LUID_AND_ATTRIBUTES; 1],
}
#[allow(non_snake_case)]
#[repr(C)]
struct GDIPLUSSTARTUPINPUT {
    GdiplusVersion: u32,
    DebugEventCallback: *mut core::ffi::c_void,
    SuppressBackgroundThread: BOOL,
    SuppressExternalCodecs: BOOL,
}

// ---------------------------------------------------------------- static imports
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HMODULE;
    fn GetProcAddress(h: HMODULE, name: *const u8) -> *mut core::ffi::c_void;
    fn GetLastError() -> u32;
    fn GetCurrentProcess() -> HANDLE;
    fn CloseHandle(h: HANDLE) -> BOOL;
    fn LoadLibraryW(name: *const u16) -> HMODULE;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> HANDLE;
    fn Process32FirstW(h: HANDLE, e: *mut PROCESSENTRY32W) -> BOOL;
    fn Process32NextW(h: HANDLE, e: *mut PROCESSENTRY32W) -> BOOL;
    fn OpenProcess(access: u32, inherit: BOOL, pid: u32) -> HANDLE;
    fn GlobalMemoryStatusEx(b: &mut MEMORYSTATUSEX) -> BOOL;
    fn CreateMutexW(sa: *mut core::ffi::c_void, initial: BOOL, name: *const u16) -> HANDLE;
    fn CreateEventW(sa: *mut core::ffi::c_void, manual: BOOL, state: BOOL, name: *const u16) -> HANDLE;
    fn OpenEventW(access: u32, inherit: BOOL, name: *const u16) -> HANDLE;
    fn SetEvent(h: HANDLE) -> BOOL;
    fn WaitForSingleObject(h: HANDLE, ms: u32) -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(c: &WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        ex: u32, class: *const u16, title: *const u16, style: u32,
        x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: HMENU,
        inst: HINSTANCE, param: *mut core::ffi::c_void,
    ) -> HWND;
    fn DefWindowProcW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT;
    fn ShowWindow(h: HWND, cmd: i32) -> BOOL;
    fn IsWindowVisible(h: HWND) -> BOOL;
    fn DestroyWindow(h: HWND) -> BOOL;
    fn GetMessageW(m: &mut MSG, h: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(m: &MSG) -> BOOL;
    fn DispatchMessageW(m: &MSG) -> LRESULT;
    fn PostQuitMessage(code: i32);
    fn PostMessageW(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> BOOL;
    fn LoadCursorW(inst: HINSTANCE, id: *const u16) -> HCURSOR;
    fn SetTimer(h: HWND, id: usize, ms: u32, proc: usize) -> usize;
    fn KillTimer(h: HWND, id: usize) -> BOOL;
    fn InvalidateRect(h: HWND, r: *const RECT, erase: BOOL) -> BOOL;
    fn BeginPaint(h: HWND, ps: &mut PAINTSTRUCT) -> HDC;
    fn EndPaint(h: HWND, ps: &PAINTSTRUCT) -> BOOL;
    fn FillRect(dc: HDC, r: &RECT, b: HBRUSH) -> i32;
    fn DrawTextW(dc: HDC, s: *const u16, n: i32, r: &mut RECT, flags: u32) -> i32;
    fn SetBkMode(dc: HDC, mode: i32) -> i32;
    fn SetTextColor(dc: HDC, c: u32) -> u32;
    fn SelectObject(dc: HDC, o: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(o: HGDIOBJ) -> BOOL;
    fn DeleteDC(dc: HDC) -> BOOL;
    fn CreateCompatibleDC(dc: HDC) -> HDC;
    fn GetDC(h: HWND) -> HDC;
    fn ReleaseDC(h: HWND, dc: HDC) -> i32;
    fn GetClientRect(h: HWND, r: &mut RECT) -> BOOL;
    fn GetWindowRect(h: HWND, r: &mut RECT) -> BOOL;
    fn ScreenToClient(h: HWND, p: &mut POINT) -> BOOL;
    fn GetSystemMetrics(i: i32) -> i32;
    fn CreateFontW(
        h: i32, w: i32, esc: i32, orient: i32, weight: u32, italic: u32,
        under: u32, strike: u32, charset: u32, outp: u32, clip: u32,
        qual: u32, pitch: u32, face: *const u16,
    ) -> HFONT;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(m: HMENU, flags: u32, id: usize, text: *const u16) -> BOOL;
    fn DestroyMenu(m: HMENU) -> BOOL;
    fn TrackPopupMenu(m: HMENU, flags: u32, x: i32, y: i32, res: i32, h: HWND, r: *const RECT) -> i32;
    fn GetCursorPos(p: &mut POINT) -> BOOL;
    fn SetForegroundWindow(h: HWND) -> BOOL;
    fn TrackMouseEvent(e: &mut TRACKMOUSEEVENT) -> BOOL;
    fn CreateIconIndirect(ii: &mut ICONINFO) -> HICON;
    fn DestroyIcon(h: HICON) -> BOOL;
    fn RegisterWindowMessageW(s: *const u16) -> u32;
    fn SetProcessDPIAware() -> BOOL;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(action: u32, data: &mut NOTIFYICONDATAW) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(c: u32) -> HBRUSH;
    fn CreateDIBSection(dc: HDC, bmi: &BITMAPINFO, usage: u32, bits: *mut *mut core::ffi::c_void, file: HANDLE, off: u32) -> HBITMAP;
    fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const u8) -> HBITMAP;
    fn BitBlt(dc: HDC, x: i32, y: i32, w: i32, h: i32, sdc: HDC, sx: i32, sy: i32, rop: u32) -> BOOL;
    fn GetDeviceCaps(dc: HDC, i: i32) -> i32;
    fn RoundRect(dc: HDC, l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> BOOL;
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(p: HANDLE, access: u32, tok: &mut HANDLE) -> BOOL;
    fn LookupPrivilegeValueW(system: *const u16, name: *const u16, luid: &mut LUID) -> BOOL;
    fn AdjustTokenPrivileges(tok: HANDLE, disable_all: BOOL, new: &TOKEN_PRIVILEGES, len: u32, prev: *mut core::ffi::c_void, ret: *mut u32) -> BOOL;
}

// ---------------------------------------------------------------- dynamically loaded fns
#[derive(Clone, Copy)]
struct GpFns {
    create_from_hdc: unsafe extern "system" fn(HDC, *mut *mut core::ffi::c_void) -> i32,
    del_graphics: unsafe extern "system" fn(*mut core::ffi::c_void) -> i32,
    solid_fill: unsafe extern "system" fn(u32, *mut *mut core::ffi::c_void) -> i32,
    del_brush: unsafe extern "system" fn(*mut core::ffi::c_void) -> i32,
    pen1: unsafe extern "system" fn(u32, f32, u32, *mut *mut core::ffi::c_void) -> i32,
    del_pen: unsafe extern "system" fn(*mut core::ffi::c_void) -> i32,
    create_path: unsafe extern "system" fn(u32, *mut *mut core::ffi::c_void) -> i32,
    del_path: unsafe extern "system" fn(*mut core::ffi::c_void) -> i32,
    add_arc: unsafe extern "system" fn(*mut core::ffi::c_void, f32, f32, f32, f32, f32, f32) -> i32,
    fill_path: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut core::ffi::c_void) -> i32,
    draw_path: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut core::ffi::c_void) -> i32,
}
#[derive(Clone, Copy)]
struct SysFns {
    ews: Option<unsafe extern "system" fn(HANDLE) -> BOOL>,
    nsi: Option<unsafe extern "system" fn(i32, *mut core::ffi::c_void, u32) -> i32>,
    dwa: Option<unsafe extern "system" fn(HWND, u32, *const core::ffi::c_void, u32) -> i32>,
    dpi_win: Option<unsafe extern "system" fn(HWND) -> u32>,
    dpi_ctx: Option<unsafe extern "system" fn(isize) -> BOOL>,
}
static GP: OnceLock<GpFns> = OnceLock::new();
static SYS: OnceLock<SysFns> = OnceLock::new();
static GP_TOKEN: AtomicUsize = AtomicUsize::new(0);

unsafe fn cast<T>(p: *mut core::ffi::c_void) -> Option<T> {
    if p.is_null() {
        None
    } else {
        Some(core::mem::transmute_copy(&p))
    }
}

unsafe fn load_gdiplus() {
    let h = LoadLibraryW(wide("gdiplus.dll").as_ptr());
    if h.is_null() {
        return;
    }
    let get = |n: &str| -> *mut core::ffi::c_void {
        let c = CString::new(n).unwrap();
        unsafe { GetProcAddress(h, c.as_ptr() as *const u8) }
    };
    let g: Option<GpFns> = (|| {
        unsafe {
            Some(GpFns {
                create_from_hdc: cast(get("GdipCreateFromHDC"))?,
                del_graphics: cast(get("GdipDeleteGraphics"))?,
                solid_fill: cast(get("GdipCreateSolidFill"))?,
                del_brush: cast(get("GdipDeleteBrush"))?,
                pen1: cast(get("GdipCreatePen1"))?,
                del_pen: cast(get("GdipDeletePen"))?,
                create_path: cast(get("GdipCreatePath"))?,
                del_path: cast(get("GdipDeletePath"))?,
                add_arc: cast(get("GdipAddPathArc"))?,
                fill_path: cast(get("GdipFillPath"))?,
                draw_path: cast(get("GdipDrawPath"))?,
            })
        }
    })();
    let Some(g) = g else { return };
    let Some(startup) = cast::<unsafe extern "system" fn(*mut usize, *const GDIPLUSSTARTUPINPUT, *mut core::ffi::c_void) -> i32>(get("GdiplusStartup")) else {
        return;
    };
    let mut input = GDIPLUSSTARTUPINPUT {
        GdiplusVersion: 1,
        DebugEventCallback: std::ptr::null_mut(),
        SuppressBackgroundThread: FALSE,
        SuppressExternalCodecs: FALSE,
    };
    let mut token: usize = 0;
    if startup(&mut token, &input, std::ptr::null_mut()) == 0 {
        GP_TOKEN.store(token, Ordering::SeqCst);
        let _ = GP.set(g);
    }
}

unsafe fn load_sys() {
    let psapi = LoadLibraryW(wide("psapi.dll").as_ptr());
    let ntdll = GetModuleHandleW(wide("ntdll.dll").as_ptr());
    let user32 = GetModuleHandleW(wide("user32.dll").as_ptr());
    let dwmapi = LoadLibraryW(wide("dwmapi.dll").as_ptr());
    let addr = |h: HMODULE, n: &str| -> *mut core::ffi::c_void {
        if h.is_null() {
            return std::ptr::null_mut();
        }
        let c = CString::new(n).unwrap();
        unsafe { GetProcAddress(h, c.as_ptr() as *const u8) }
    };
    let _ = SYS.set(SysFns {
        ews: cast(addr(psapi, "EmptyWorkingSet")),
        nsi: cast(addr(ntdll, "NtSetSystemInformation")),
        dwa: cast(addr(dwmapi, "DwmSetWindowAttribute")),
        dpi_win: cast(addr(user32, "GetDpiForWindow")),
        dpi_ctx: cast(addr(user32, "SetProcessDpiAwarenessContext")),
    });
}

// ---------------------------------------------------------------- helpers
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
unsafe fn dpi_for_window(h: HWND) -> f32 {
    let sys = SYS.get();
    if let Some(s) = sys {
        if let Some(f) = s.dpi_win {
            let d = f(h);
            if d > 0 {
                return d as f32 / 96.0;
            }
        }
    }
    let dc = GetDC(std::ptr::null_mut());
    let d = GetDeviceCaps(dc, LOGPIXELSX);
    ReleaseDC(std::ptr::null_mut(), dc);
    if d <= 0 { 1.0 } else { d as f32 / 96.0 }
}
fn read_mem() {
    unsafe {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut m) != 0 {
            LOAD.store(m.dwMemoryLoad, Ordering::SeqCst);
            TOTAL_B.store(m.ullTotalPhys, Ordering::SeqCst);
            AVAIL_B.store(m.ullAvailPhys, Ordering::SeqCst);
        }
    }
}
fn config_path() -> Option<String> {
    if let Some(d) = APPDATA_DIR.get() {
        return Some(format!("{}\\config.txt", d));
    }
    std::env::var("APPDATA").ok().map(|a| {
        let d = format!("{}\\RamGuard", a);
        let _ = std::fs::create_dir_all(&d);
        let _ = APPDATA_DIR.set(d.clone());
        format!("{}\\config.txt", d)
    })
}
fn load_interval() {
    if let Some(p) = config_path() {
        if let Ok(s) = std::fs::read_to_string(&p) {
            for line in s.lines() {
                if let Some(v) = line.strip_prefix("interval=") {
                    if let Ok(n) = v.trim().parse::<u32>() {
                        INTERVAL.store(n.min(3600), Ordering::SeqCst);
                    }
                }
            }
        }
    }
}
fn save_interval() {
    if let Some(p) = config_path() {
        let _ = std::fs::write(&p, format!("interval={}\n", INTERVAL.load(Ordering::SeqCst)));
    }
}

// ---------------------------------------------------------------- the actual memory sweep (Wise-style)
unsafe fn enable_profile_privilege() -> bool {
    let mut tok: HANDLE = std::ptr::null_mut();
    if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut tok) == 0 {
        return false;
    }
    let mut luid = LUID { LowPart: 0, HighPart: 0 };
    let name = wide("SeProfileSingleProcessPrivilege");
    let ok = LookupPrivilegeValueW(std::ptr::null(), name.as_ptr(), &mut luid) != 0;
    if !ok {
        CloseHandle(tok);
        return false;
    }
    let tp = TOKEN_PRIVILEGES {
        PrivilegeCount: 1,
        Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }],
    };
    AdjustTokenPrivileges(tok, FALSE, &tp, 0, std::ptr::null_mut(), std::ptr::null_mut());
    let success = GetLastError() == 0; // ERROR_SUCCESS when adjusted
    CloseHandle(tok);
    success
}

unsafe fn sweep_once() {
    let before = {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut m) != 0 { m.ullAvailPhys } else { 0 }
    };

    // 1) system-wide: empty all working sets + purge standby list (needs privilege)
    let privileged = enable_profile_privilege();
    if privileged {
        if let Some(s) = SYS.get() {
            if let Some(nsi) = s.nsi {
                let c: u32 = MemoryEmptyWorkingSets;
                nsi(SystemMemoryListInformation, &c as *const u32 as *mut core::ffi::c_void, 4);
                let c2: u32 = MemoryPurgeStandbyList;
                nsi(SystemMemoryListInformation, &c2 as *const u32 as *mut core::ffi::c_void, 4);
            }
        }
    }

    // 2) per-process EmptyWorkingSet sweep (works even without privilege for own processes)
    if let Some(s) = SYS.get() {
        if let Some(ews) = s.ews {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if !snap.is_null() && snap as usize != INVALID_HANDLE_AS_USIZE {
                let mut pe: PROCESSENTRY32W = std::mem::zeroed();
                pe.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
                if Process32FirstW(snap, &mut pe) != 0 {
                    loop {
                        let h = OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_SET_QUOTA, FALSE, pe.th32ProcessID);
                        if !h.is_null() {
                            ews(h);
                            CloseHandle(h);
                        }
                        if Process32NextW(snap, &mut pe) == 0 {
                            break;
                        }
                    }
                }
                CloseHandle(snap);
            }
        }
    }

    let after = {
        let mut m: MEMORYSTATUSEX = std::mem::zeroed();
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&mut m) != 0 { m.ullAvailPhys } else { 0 }
    };
    FREED_MB.store(((after as i64) - (before as i64)) / (1024 * 1024), Ordering::SeqCst);
    LAST_SWEEP.store(now_secs(), Ordering::SeqCst);
}

fn sweep_thread() {
    loop {
        std::thread::sleep(Duration::from_millis(300));
        let interval = INTERVAL.load(Ordering::SeqCst) as u64;
        let forced = SWEEP_NOW.swap(false, Ordering::SeqCst);
        let due = interval > 0 && now_secs().saturating_sub(LAST_SWEEP.load(Ordering::SeqCst)) >= interval;
        if forced || due {
            unsafe { sweep_once() };
        }
    }
}

// ---------------------------------------------------------------- tray icon painter
unsafe fn make_ram_icon(px: i32) -> HICON {
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: px,
            biHeight: -px,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        },
        bmiColors: [0],
    };
    let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
    let wdc = GetDC(std::ptr::null_mut());
    let cdc = CreateCompatibleDC(wdc);
    let bmp = CreateDIBSection(cdc, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
    let old = SelectObject(cdc, bmp as HGDIOBJ);

    let load = LOAD.load(Ordering::SeqCst);
    // white rounded tile
    if let Some(g) = GP.get() {
        let mut gfx: *mut core::ffi::c_void = std::ptr::null_mut();
        if (g.create_from_hdc)(cdc, &mut gfx) == 0 {
            let mut br: *mut core::ffi::c_void = std::ptr::null_mut();
            (g.solid_fill)(A_WHITE, &mut br);
            let mut path: *mut core::ffi::c_void = std::ptr::null_mut();
            (g.create_path)(0, &mut path);
            let r = (px as f32) * 0.28;
            let d = r * 2.0;
            (g.add_arc)(path, 0.0, 0.0, d, d, 180.0, 90.0);
            (g.add_arc)(path, px as f32 - d, 0.0, d, d, 270.0, 90.0);
            (g.add_arc)(path, px as f32 - d, px as f32 - d, d, d, 0.0, 90.0);
            (g.add_arc)(path, 0.0, px as f32 - d, d, d, 90.0, 90.0);
            (g.fill_path)(gfx, br, path);
            (g.del_path)(path);
            (g.del_brush)(br);
            (g.del_graphics)(gfx);
        }
    } else {
        let wb = CreateSolidBrush(C_WHITE);
        let obr = SelectObject(cdc, wb as HGDIOBJ);
        RoundRect(cdc, 0, 0, px, px, (px as f32 * 0.55) as i32, (px as f32 * 0.55) as i32);
        SelectObject(cdc, obr);
        DeleteObject(wb as HGDIOBJ);
    }
    // digits
    let txt = load.to_string();
    let fsize = if txt.len() > 2 { (px * 5 / 10) } else { (px * 7 / 10) };
    let face = wide("Segoe UI");
    let font = CreateFontW(-fsize, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
    let of = SelectObject(cdc, font as HGDIOBJ);
    SetBkMode(cdc, 1);
    SetTextColor(cdc, C_ORANGE);
    let mut r = RECT { left: 0, top: 0, right: px, bottom: px };
    let t16 = wide(&txt);
    DrawTextW(cdc, t16.as_ptr(), -1, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
    SelectObject(cdc, of);
    DeleteObject(font as HGDIOBJ);
    SelectObject(cdc, old);
    // force alpha = 255 everywhere (GDI text writes 0-alpha)
    let n = (px * px) as usize;
    let p32 = bits as *mut u32;
    for i in 0..n {
        let v = p32.add(i).read_volatile();
        p32.add(i).write_volatile(v | 0xFF00_0000);
    }
    DeleteDC(cdc);
    ReleaseDC(std::ptr::null_mut(), wdc);

    let maskbytes = vec![0u8; ((px * px) / 8 + 1) as usize];
    let mask = CreateBitmap(px, px, 1, 1, maskbytes.as_ptr());
    let mut ii = ICONINFO {
        fIcon: TRUE,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: mask,
        hbmColor: bmp,
    };
    let icon = CreateIconIndirect(&mut ii);
    DeleteObject(bmp as HGDIOBJ);
    DeleteObject(mask as HGDIOBJ);
    icon
}

unsafe fn update_tray(hwnd: HWND) {
    read_mem();
    let load = LOAD.load(Ordering::SeqCst);
    let total = TOTAL_B.load(Ordering::SeqCst) as f64;
    let avail = AVAIL_B.load(Ordering::SeqCst) as f64;
    let used = (total - avail) / 1073741824.0;
    let tot = total / 1073741824.0;
    let tip = wide(&format!("RamGuard  {}%  ({:.1} / {:.1} GB used)", load, used, tot));

    let old = TRAY_ICON_H.swap(0, Ordering::SeqCst);
    if old != 0 {
        DestroyIcon(old as HICON);
    }
    let px = GetSystemMetrics(SM_CXSMICON).max(16);
    let hicon = make_ram_icon(px);
    TRAY_ICON_H.store(hicon as usize, Ordering::SeqCst);

    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = TRAY_MSG;
    nid.hIcon = hicon;
    let n = tip.len().min(127);
    nid.szTip[..n].copy_from_slice(&tip[..n]);

    if TRAY_ADDED.load(Ordering::SeqCst) {
        if Shell_NotifyIconW(NIM_MODIFY, &mut nid) == 0 {
            TRAY_ADDED.store(false, Ordering::SeqCst);
        }
    }
    if !TRAY_ADDED.load(Ordering::SeqCst) {
        if Shell_NotifyIconW(NIM_ADD, &mut nid) != 0 {
            TRAY_ADDED.store(true, Ordering::SeqCst);
        }
    }
}

// ---------------------------------------------------------------- dashboard UI
const LW: f32 = 380.0;
const LH: f32 = 300.0;

struct Layout {
    close: RECT,
    big: RECT,
    bar: RECT,
    usage: RECT,
    status: RECT,
    chips: [RECT; 4],
    btn: RECT,
}
const CHIP_LABELS: [&str; 4] = ["1s", "3s", "10s", "Off"];
const CHIP_VALUES: [u32; 4] = [1, 3, 10, 0];

fn layout(s: f32) -> Layout {
    let x = |v: f32| (v * s) as i32;
    let mut chips = [RECT { left: 0, top: 0, right: 0, bottom: 0 }; 4];
    let cw = 70.0f32;
    let gap = 8.0f32;
    let total_w = 4.0 * cw + 3.0 * gap;
    let start = (LW - total_w) / 2.0;
    for i in 0..4 {
        let l = start + i as f32 * (cw + gap);
        chips[i] = RECT { left: x(l), top: x(206.0), right: x(l + cw), bottom: x(236.0) };
    }
    Layout {
        close: RECT { left: x(LW - 38.0), top: x(8.0), right: x(LW - 10.0), bottom: x(34.0) },
        big: RECT { left: 0, top: x(38.0), right: x(LW), bottom: x(120.0) },
        bar: RECT { left: x(24.0), top: x(134.0), right: x(LW - 24.0), bottom: x(148.0) },
        usage: RECT { left: 0, top: x(156.0), right: x(LW), bottom: x(176.0) },
        status: RECT { left: 0, top: x(178.0), right: x(LW), bottom: x(198.0) },
        chips,
        btn: RECT { left: x(24.0), top: x(248.0), right: x(LW - 24.0), bottom: x(286.0) },
    }
}

unsafe fn gp_round(gp: &GpFns, gfx: *mut core::ffi::c_void, r: RECT, radius: i32, fill: u32, stroke: u32) {
    let mut path: *mut core::ffi::c_void = std::ptr::null_mut();
    (gp.create_path)(0, &mut path);
    let rad = radius as f32;
    let d = rad * 2.0;
    let (l, t, w, b) = (r.left as f32, r.top as f32, r.w() as f32, r.bottom as f32);
    (gp.add_arc)(path, l, t, d, d, 180.0, 90.0);
    (gp.add_arc)(path, l + w - d, t, d, d, 270.0, 90.0);
    (gp.add_arc)(path, l + w - d, b - d, d, d, 0.0, 90.0);
    (gp.add_arc)(path, l, b - d, d, d, 90.0, 90.0);
    let mut br: *mut core::ffi::c_void = std::ptr::null_mut();
    (gp.solid_fill)(fill, &mut br);
    (gp.fill_path)(gfx, br, path);
    (gp.del_brush)(br);
    if stroke != 0 {
        let mut pn: *mut core::ffi::c_void = std::ptr::null_mut();
        (gp.pen1)(stroke, 1.0, 2, &mut pn);
        (gp.draw_path)(gfx, pn, path);
        (gp.del_pen)(pn);
    }
    (gp.del_path)(path);
}

fn make_font(size: i32, bold: bool) -> HFONT {
    unsafe {
        let face = wide("Segoe UI Variable Display");
        CreateFontW(
            -size, 0, 0, 0,
            if bold { 700 } else { 400 },
            0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr(),
        )
    }
}
unsafe fn draw_text(hdc: HDC, s: &str, r: &mut RECT, color: u32, flags: u32) {
    let t = wide(s);
    SetTextColor(hdc, color);
    DrawTextW(hdc, t.as_ptr(), -1, r, flags | DT_NOPREFIX);
}

unsafe fn paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    GetClientRect(hwnd, &mut rc);
    let w = rc.w().max(1);
    let h = rc.h().max(1);
    let s = dpi_for_window(hwnd);
    let lay = layout(s);

    // double buffer
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        },
        bmiColors: [0],
    };
    let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
    let wdc = GetDC(std::ptr::null_mut());
    let mem = CreateCompatibleDC(wdc);
    let bmp = CreateDIBSection(mem, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
    let old = SelectObject(mem, bmp as HGDIOBJ);

    // background
    let wb = CreateSolidBrush(C_WHITE);
    let full = RECT { left: 0, top: 0, right: w, bottom: h };
    FillRect(mem, &full, wb);
    DeleteObject(wb as HGDIOBJ);

    let load = LOAD.load(Ordering::SeqCst);
    let total = TOTAL_B.load(Ordering::SeqCst) as f64 / 1073741824.0;
    let used = (TOTAL_B.load(Ordering::SeqCst) - AVAIL_B.load(Ordering::SeqCst)) as f64 / 1073741824.0;
    let interval = INTERVAL.load(Ordering::SeqCst);
    let freed = FREED_MB.load(Ordering::SeqCst);
    let last = LAST_SWEEP.load(Ordering::SeqCst);

    // rounded shapes via GDI+
    if let Some(g) = GP.get() {
        let mut gfx: *mut core::ffi::c_void = std::ptr::null_mut();
        if (g.create_from_hdc)(mem, &mut gfx) == 0 {
            // progress bar
            gp_round(g, gfx, lay.bar, (lay.bar.h() / 2).max(4), A_TRACK, 0);
            let fw = ((lay.bar.w() as f64) * (load as f64) / 100.0).max(lay.bar.h() as f64) as i32;
            if fw > 0 {
                let fill = RECT { left: lay.bar.left, top: lay.bar.top, right: lay.bar.left + fw, bottom: lay.bar.bottom };
                gp_round(g, gfx, fill, (lay.bar.h() / 2).max(4), A_ORANGE, 0);
            }
            // chips
            let sel = if interval == 0 { 3 } else if interval <= 1 { 0 } else if interval <= 3 { 1 } else { 2 };
            for i in 0..4 {
                if i == sel {
                    gp_round(g, gfx, lay.chips[i], 10, A_ORANGE, 0);
                } else {
                    let hover = HOVER_CHIP.load(Ordering::SeqCst) == i as i64;
                    gp_round(g, gfx, lay.chips[i], 10, if hover { 0xFFF9F0EB } else { A_WHITE }, A_BORDER);
                }
            }
            // optimize button
            let hover = HOVER_BTN.load(Ordering::SeqCst);
            gp_round(g, gfx, lay.btn, 12, if hover { A_ORANGE_DK } else { A_ORANGE }, 0);
            (g.del_graphics)(gfx);
        }
    }

    // text
    SetBkMode(mem, 1);
    let f_title = make_font((15.0 * s) as i32, true);
    let of1 = SelectObject(mem, f_title as HGDIOBJ);
    let mut tr = RECT { left: (18.0 * s) as i32, top: (14.0 * s) as i32, right: (120.0 * s) as i32, bottom: (36.0 * s) as i32 };
    draw_text(mem, "RamGuard", &mut tr, C_ORANGE, DT_SINGLELINE);
    let mut sr = RECT { left: (18.0 * s) as i32, top: (33.0 * s) as i32, right: (200.0 * s) as i32, bottom: (52.0 * s) as i32 };
    draw_text(mem, "MEMORY OPTIMIZER", &mut sr, C_GRAY, DT_SINGLELINE);
    SelectObject(mem, of1);
    DeleteObject(f_title as HGDIOBJ);

    let f_big = make_font((52.0 * s) as i32, true);
    let of2 = SelectObject(mem, f_big as HGDIOBJ);
    let mut big = lay.big;
    draw_text(mem, &format!("{}%", load), &mut big, C_ORANGE, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    SelectObject(mem, of2);
    DeleteObject(f_big as HGDIOBJ);

    let f_text = make_font((13.0 * s) as i32, false);
    let of3 = SelectObject(mem, f_text as HGDIOBJ);
    let mut u = lay.usage;
    draw_text(mem, &format!("{:.2} GB of {:.2} GB in use", used, total), &mut u, C_DARK, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    let f_small = make_font((11.5 * s) as i32, false);
    let of4 = SelectObject(mem, f_small as HGDIOBJ);
    let mut st = lay.status;
    let status = if interval == 0 {
        format!("Auto-sweep: off  \u{2022}  last sweep freed {} MB", if freed < 0 { 0 } else { freed })
    } else {
        let elapsed = now_secs().saturating_sub(last);
        let next = (interval as u64).saturating_sub(elapsed);
        format!("Auto-sweep every {}s  \u{2022}  freed {} MB last sweep  \u{2022}  next in {}s", interval, if freed < 0 { 0 } else { freed }, next)
    };
    draw_text(mem, &status, &mut st, C_GRAY, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    SelectObject(mem, of4);
    SelectObject(mem, of3);
    DeleteObject(f_small as HGDIOBJ);
    DeleteObject(f_text as HGDIOBJ);

    let f_chip = make_font((12.5 * s) as i32, true);
    let of5 = SelectObject(mem, f_chip as HGDIOBJ);
    let sel = if interval == 0 { 3 } else if interval <= 1 { 0 } else if interval <= 3 { 1 } else { 2 };
    for i in 0..4 {
        let mut cr = lay.chips[i];
        draw_text(
            mem,
            CHIP_LABELS[i],
            &mut cr,
            if i == sel { C_WHITE } else { C_DARK },
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
    }
    SelectObject(mem, of5);

    let f_btn = make_font((13.5 * s) as i32, true);
    let of6 = SelectObject(mem, f_btn as HGDIOBJ);
    let mut br = lay.btn;
    draw_text(mem, "OPTIMIZE  NOW", &mut br, C_WHITE, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    SelectObject(mem, of6);
    DeleteObject(f_btn as HGDIOBJ);
    DeleteObject(f_chip as HGDIOBJ);

    // close X
    let f_x = make_font((14.0 * s) as i32, false);
    let of7 = SelectObject(mem, f_x as HGDIOBJ);
    let mut xr = lay.close;
    draw_text(mem, "\u{00D7}", &mut xr, C_XGRAY, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    SelectObject(mem, of7);
    DeleteObject(f_x as HGDIOBJ);

    BitBlt(hdc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old);
    DeleteObject(bmp as HGDIOBJ);
    DeleteDC(mem);
    ReleaseDC(std::ptr::null_mut(), wdc);
    EndPaint(hwnd, &ps);
}

// ---------------------------------------------------------------- boot (scheduled task) helpers
fn boot_task_enabled() -> bool {
    let out = std::process::Command::new("schtasks")
        .args(["/query", "/tn", "RamGuard", "/fo", "LIST"])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) => {
            let s = String::from_utf8_lossy(&o.stdout);
            if s.contains("ERROR:") || s.is_empty() {
                false
            } else {
                !s.contains("Disabled")
            }
        }
        Err(_) => false,
    }
}
fn set_boot_task(enable: bool) {
    let _ = std::process::Command::new("schtasks")
        .args(["/change", "/tn", "RamGuard", if enable { "/enable" } else { "/disable" }])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
}

// ---------------------------------------------------------------- window proc
unsafe fn pt_from_lp(l: LPARAM) -> (i32, i32) {
    let v = l as isize as u32;
    let x = (v & 0xFFFF) as u16 as i16 as i32;
    let y = ((v >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

fn show_dashboard() {
    unsafe {
        let h = HWND_MAIN.load(Ordering::SeqCst) as HWND;
        if h.is_null() {
            return;
        }
        ShowWindow(h, SW_SHOW);
        SetForegroundWindow(h);
    }
}
fn toggle_dashboard() {
    unsafe {
        let h = HWND_MAIN.load(Ordering::SeqCst) as HWND;
        if h.is_null() {
            return;
        }
        if IsWindowVisible(h) != 0 {
            ShowWindow(h, SW_HIDE);
        } else {
            ShowWindow(h, SW_SHOW);
            SetForegroundWindow(h);
        }
    }
}

unsafe fn tray_menu(hwnd: HWND) {
    let m = CreatePopupMenu();
    let boot = boot_task_enabled();
    let boot_label = wide(&format!("Start with Windows: {}", if boot { "ON" } else { "OFF" }));
    AppendMenuW(m, 0, 1, wide("Open RamGuard").as_ptr());
    AppendMenuW(m, 0, 2, wide("Optimize now").as_ptr());
    AppendMenuW(m, 0, 3, boot_label.as_ptr());
    AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
    AppendMenuW(m, 0, 9, wide("Exit").as_ptr());
    let mut p = POINT { x: 0, y: 0 };
    GetCursorPos(&mut p);
    SetForegroundWindow(hwnd);
    let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, hwnd, std::ptr::null());
    DestroyMenu(m);
    PostMessageW(hwnd, WM_NULL, 0, 0);
    match id {
        1 => toggle_dashboard(),
        2 => SWEEP_NOW.store(true, Ordering::SeqCst),
        3 => set_boot_task(!boot),
        9 => {
            DestroyWindow(hwnd);
        }
        _ => {}
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg != 0 && msg == TASKBAR_MSG.load(Ordering::SeqCst) && TASKBAR_MSG.load(Ordering::SeqCst) != 0 {
        TRAY_ADDED.store(false, Ordering::SeqCst);
        update_tray(hwnd);
        return 0;
    }
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            paint(hwnd);
            0
        }
        WM_TIMER => {
            if w == 1 {
                update_tray(hwnd);
                InvalidateRect(hwnd, std::ptr::null(), FALSE);
            }
            0
        }
        m if m == TRAY_MSG => {
            match l as u32 {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => toggle_dashboard(),
                WM_RBUTTONUP => tray_menu(hwnd),
                _ => {}
            }
            0
        }
        m if m == WM_APP_SHOW => {
            show_dashboard();
            0
        }
        WM_NCHITTEST => {
            let (sx, sy) = pt_from_lp(l);
            let mut p = POINT { x: sx, y: sy };
            ScreenToClient(hwnd, &mut p);
            let s = dpi_for_window(hwnd);
            let lay = layout(s);
            if lay.close.inside(p.x, p.y) || lay.btn.inside(p.x, p.y) || lay.chips.iter().any(|c| c.inside(p.x, p.y)) {
                HTCLIENT
            } else if p.y < (44.0 * s) as i32 {
                HTCAPTION
            } else {
                HTCLIENT
            }
        }
        WM_MOUSEMOVE => {
            let (x, y) = pt_from_lp(l);
            let s = dpi_for_window(hwnd);
            let lay = layout(s);
            let hb = lay.btn.inside(x, y);
            if HOVER_BTN.load(Ordering::SeqCst) != hb {
                HOVER_BTN.store(hb, Ordering::SeqCst);
                InvalidateRect(hwnd, std::ptr::null(), FALSE);
            }
            let mut hc = -1i64;
            for i in 0..4 {
                if lay.chips[i].inside(x, y) {
                    hc = i as i64;
                }
            }
            if HOVER_CHIP.load(Ordering::SeqCst) != hc {
                HOVER_CHIP.store(hc, Ordering::SeqCst);
                InvalidateRect(hwnd, std::ptr::null(), FALSE);
            }
            if hb || hc >= 0 {
                let mut e = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut e);
            }
            0
        }
        WM_MOUSELEAVE => {
            HOVER_BTN.store(false, Ordering::SeqCst);
            HOVER_CHIP.store(-1, Ordering::SeqCst);
            InvalidateRect(hwnd, std::ptr::null(), FALSE);
            0
        }
        WM_LBUTTONDOWN => {
            let (x, y) = pt_from_lp(l);
            let s = dpi_for_window(hwnd);
            let lay = layout(s);
            if lay.close.inside(x, y) {
                ShowWindow(hwnd, SW_HIDE);
            } else if lay.btn.inside(x, y) {
                SWEEP_NOW.store(true, Ordering::SeqCst);
            } else {
                for i in 0..4 {
                    if lay.chips[i].inside(x, y) {
                        INTERVAL.store(CHIP_VALUES[i], Ordering::SeqCst);
                        save_interval();
                        InvalidateRect(hwnd, std::ptr::null(), FALSE);
                    }
                }
            }
            0
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, 1);
            let old = TRAY_ICON_H.swap(0, Ordering::SeqCst);
            if old != 0 {
                DestroyIcon(old as HICON);
            }
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = 1;
            Shell_NotifyIconW(NIM_DELETE, &mut nid);
            TRAY_ADDED.store(false, Ordering::SeqCst);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

// ---------------------------------------------------------------- main
fn main() {
    unsafe {
        load_sys();
        // per-monitor DPI
        if let Some(s) = SYS.get() {
            if let Some(f) = s.dpi_ctx {
                f(-4isize);
            } else {
                SetProcessDPIAware();
            }
        }
        load_gdiplus();

        // single instance + --show handoff
        let show_requested = std::env::args().any(|a| a == "--show" || a == "--ui");
        let mutex = CreateMutexW(std::ptr::null_mut(), FALSE, wide("Local\\RamGuardSingleton").as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if show_requested {
                let ev = OpenEventW(EVENT_MODIFY_STATE, FALSE, wide("Local\\RamGuardShowUI").as_ptr());
                if !ev.is_null() {
                    SetEvent(ev);
                    CloseHandle(ev);
                }
            }
            return;
        }

        load_interval();
        read_mem();

        let inst = GetModuleHandleW(std::ptr::null());
        let class_name = wide("RamGuardUI");
        let title = wide("RamGuard");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: inst,
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), 32512usize as *const u16),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc);

        let s = {
            let dc = GetDC(std::ptr::null_mut());
            let d = GetDeviceCaps(dc, LOGPIXELSX);
            ReleaseDC(std::ptr::null_mut(), dc);
            if d <= 0 { 1.0 } else { d as f32 / 96.0 }
        };
        let ww = (380.0 * s) as i32;
        let wh = (300.0 * s) as i32;
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            (sw - ww) / 2,
            (sh - wh) / 2,
            ww,
            wh,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            inst,
            std::ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }
        HWND_MAIN.store(hwnd as usize, Ordering::SeqCst);

        // Windows 11 rounded corners
        if let Some(sys) = SYS.get() {
            if let Some(dwa) = sys.dwa {
                let pref: u32 = DWMWCP_ROUND;
                dwa(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &pref as *const u32 as *const core::ffi::c_void, 4);
            }
        }

        // show-UI event (second instance handoff)
        let ev = CreateEventW(std::ptr::null_mut(), FALSE, FALSE, wide("Local\\RamGuardShowUI").as_ptr());
        let ev_usize = ev as usize;
        std::thread::spawn(move || {
            let ev = ev_usize as HANDLE;
            loop {
                if ev.is_null() {
                    return;
                }
                WaitForSingleObject(ev, INFINITE);
                PostMessageW(HWND_MAIN.load(Ordering::SeqCst) as HWND, WM_APP_SHOW, 0, 0);
            }
        });

        TASKBAR_MSG.store(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()), Ordering::SeqCst);

        // tray icon
        update_tray(hwnd);

        // worker thread
        std::thread::spawn(sweep_thread);

        SetTimer(hwnd, 1, 1000, 0);

        if show_requested {
            ShowWindow(hwnd, SW_SHOW);
        }

        let mut m: MSG = std::mem::zeroed();
        loop {
            let r = GetMessageW(&mut m, std::ptr::null_mut(), 0, 0);
            if r <= 0 {
                break;
            }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        if GP_TOKEN.load(Ordering::SeqCst) != 0 {
            // GdiplusShutdown
            if let Some(f) = {
                let h = GetModuleHandleW(wide("gdiplus.dll").as_ptr());
                if h.is_null() { None } else {
                    let c = CString::new("GdiplusShutdown").unwrap();
                    let p = GetProcAddress(h, c.as_ptr() as *const u8);
                    if p.is_null() { None } else { Some(core::mem::transmute::<*mut core::ffi::c_void, unsafe extern "system" fn(usize)>(p)) }
                }
            } {
                f(GP_TOKEN.load(Ordering::SeqCst));
            }
        }
        std::process::exit(0);
    }
}
