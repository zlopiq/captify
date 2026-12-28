#![windows_subsystem = "windows"]

mod updater;

use flate2::read::ZlibDecoder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::ffi::{c_void, OsStr};
use std::fs;
use std::io::Read;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

type HWND = isize;
type HINSTANCE = isize;
type HICON = isize;
type HCURSOR = isize;
type HBRUSH = isize;
type HMENU = isize;
type HANDLE = isize;
type LRESULT = isize;
type WPARAM = usize;
type LPARAM = isize;
type BOOL = i32;
type DWORD = u32;
type UINT = u32;
type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;

static BUNDLE_ZLIB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/captify_bundle.bin"));

#[repr(C)]
#[derive(Copy, Clone)]
struct GUID {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const IID_ID2D1_FACTORY: GUID = GUID {
    data1: 0x06152247,
    data2: 0x6f50,
    data3: 0x465a,
    data4: [0x92, 0x45, 0x11, 0x8b, 0xfd, 0x3b, 0x60, 0x07],
};

const IID_IDWRITE_FACTORY: GUID = GUID {
    data1: 0xb859ee5a,
    data2: 0xd838,
    data3: 0x4b5b,
    data4: [0xa2, 0xe8, 0x1a, 0xdc, 0x7d, 0x93, 0xdb, 0x48],
};

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
    time: DWORD,
    pt: POINT,
}

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: UINT,
    style: UINT,
    lpfn_wnd_proc: WNDPROC,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: HICON,
}

#[repr(C)]
struct TRACKMOUSEEVENT {
    cb_size: DWORD,
    dw_flags: DWORD,
    hwnd_track: HWND,
    dw_hover_time: DWORD,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct D2D1ColorF {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct D2D1RectF {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct D2D1RoundedRect {
    rect: D2D1RectF,
    radius_x: f32,
    radius_y: f32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct D2D1SizeU {
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct D2D1PixelFormat {
    format: u32,
    alpha_mode: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct D2D1RenderTargetProps {
    rt_type: u32,
    pixel_format: D2D1PixelFormat,
    dpi_x: f32,
    dpi_y: f32,
    usage: u32,
    min_level: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct D2D1HwndRenderTargetProps {
    hwnd: HWND,
    pixel_size: D2D1SizeU,
    present_options: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct D2D1StrokeStyleProps {
    start_cap: u32,
    end_cap: u32,
    dash_cap: u32,
    line_join: u32,
    miter_limit: f32,
    dash_style: u32,
    dash_offset: f32,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct DWriteTrimming {
    granularity: u32,
    delimiter: u32,
    delimiter_count: u32,
}

#[link(name = "d2d1")]
extern "system" {
    fn D2D1CreateFactory(
        factory_type: u32,
        riid: *const GUID,
        opts: *const c_void,
        factory: *mut *mut c_void,
    ) -> i32;
}

#[link(name = "dwrite")]
extern "system" {
    fn DWriteCreateFactory(
        factory_type: u32,
        riid: *const GUID,
        factory: *mut *mut c_void,
    ) -> i32;
}

#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> BOOL;
    fn GetDpiForWindow(hwnd: HWND) -> UINT;
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        ex_style: DWORD,
        class_name: *const u16,
        window_name: *const u16,
        style: DWORD,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        inst: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
    fn FindWindowW(class_name: *const u16, window_name: *const u16) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT;
    fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: UINT, max: UINT) -> BOOL;
    fn TranslateMessage(msg: *const MSG) -> BOOL;
    fn DispatchMessageW(msg: *const MSG) -> LRESULT;
    fn PostQuitMessage(code: i32);
    fn ShowWindow(hwnd: HWND, cmd: i32) -> BOOL;
    fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> BOOL;
    fn GetClientRect(hwnd: HWND, rect: *mut RECT) -> BOOL;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: UINT) -> BOOL;
    fn ValidateRect(hwnd: HWND, rect: *const RECT) -> BOOL;
    fn InvalidateRect(hwnd: HWND, rect: *const RECT, erase: BOOL) -> BOOL;
    fn LoadCursorW(inst: HINSTANCE, name: *const u16) -> HCURSOR;
    fn LoadIconW(inst: HINSTANCE, name: *const u16) -> HICON;
    fn LoadImageW(inst: HINSTANCE, name: *const u16, typ: UINT, cx: i32, cy: i32, flags: UINT) -> HANDLE;
    fn SendMessageW(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT;
    fn SetCursor(hcur: HCURSOR) -> HCURSOR;
    fn TrackMouseEvent(tme: *mut TRACKMOUSEEVENT) -> BOOL;
    fn SetCapture(hwnd: HWND) -> HWND;
    fn ReleaseCapture() -> BOOL;
    fn GetCursorPos(pt: *mut POINT) -> BOOL;
    fn GetSystemMetrics(idx: i32) -> i32;
    fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn PostMessageW(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
    fn CreateMutexW(sa: *const c_void, init_owner: BOOL, name: *const u16) -> HANDLE;
    fn GetLastError() -> DWORD;
    fn CloseHandle(h: HANDLE) -> BOOL;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: HWND, attr: DWORD, val: *const c_void, cb: DWORD) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
    fn SHCreateItemFromParsingName(
        psz_path: *const u16,
        pbc: *mut c_void,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(pv_reserved: *mut c_void, dw_coinit: u32) -> i32;
    fn CoUninitialize();
    fn CoCreateInstance(
        rclsid: *const GUID,
        punk_outer: *mut c_void,
        cls_ctx: u32,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> i32;
    fn CoTaskMemFree(pv: *mut c_void);
}

const CLSID_FILE_OPEN_DIALOG: GUID = GUID {
    data1: 0xDC1C5A9C,
    data2: 0xE88A,
    data3: 0x4DDE,
    data4: [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7],
};
const IID_IFILE_OPEN_DIALOG: GUID = GUID {
    data1: 0xD57C7288,
    data2: 0xD4AD,
    data3: 0x4768,
    data4: [0xBE, 0x02, 0x9D, 0x96, 0x95, 0x32, 0xD9, 0x60],
};
const IID_ISHELL_ITEM: GUID = GUID {
    data1: 0x43826D1E,
    data2: 0xE718,
    data3: 0x42EE,
    data4: [0xBC, 0x55, 0xA1, 0xE2, 0x61, 0xC3, 0x7B, 0xFE],
};

static PICK_DIR_OPEN: AtomicBool = AtomicBool::new(false);

const WS_POPUP: DWORD = 0x80000000;
const SW_SHOW: i32 = 5;
const SW_RESTORE: i32 = 9;
const SW_MINIMIZE: i32 = 6;
const SWP_SHOWWINDOW: UINT = 0x0040;
const SWP_NOZORDER: UINT = 0x0004;

const WM_DESTROY: UINT = 0x0002;
const WM_SIZE: UINT = 0x0005;
const WM_PAINT: UINT = 0x000F;
const WM_ERASEBKGND: UINT = 0x0014;
const WM_SETCURSOR: UINT = 0x0020;
const WM_KEYDOWN: UINT = 0x0100;
const WM_MOUSEMOVE: UINT = 0x0200;
const WM_LBUTTONDOWN: UINT = 0x0201;
const WM_LBUTTONUP: UINT = 0x0202;
const WM_MOUSELEAVE: UINT = 0x02A3;
const WM_APP_REFRESH: UINT = 0x8001;
const WM_APP_RELAUNCH: UINT = 0x8002;
const WM_SETICON: UINT = 0x0080;
const ICON_SMALL: WPARAM = 0;
const ICON_BIG: WPARAM = 1;
const IMAGE_ICON: UINT = 1;
const SM_CXICON: i32 = 11;
const SM_CYICON: i32 = 12;
const SM_CXSMICON: i32 = 49;
const SM_CYSMICON: i32 = 50;
const VK_ESCAPE: usize = 0x1B;

const TME_LEAVE: DWORD = 0x00000002;
const IDC_HAND: *const u16 = 32649 as *const u16;
const IDC_ARROW: *const u16 = 32512 as *const u16;
const ERROR_ALREADY_EXISTS: DWORD = 183;
const CREATE_NO_WINDOW: DWORD = 0x08000000;
const D2DERR_RECREATE_TARGET: i32 = 0x8899000Cu32 as i32;

const WIN_W: f32 = 500.0;
const WIN_H: f32 = 372.0;
const VERSION: &str = "1.2.19";

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct MinimalCfg {
    active_theme: String,
    accent_override: String,
    window_opacity: i32,
    show_titlebar_button: bool,
    attach_settings_button: bool,
    button_label: String,
    recolor_text: bool,
    scan_interval_ms: u32,
    hide_update_popup: bool,
    hide_splash: bool,
    shortcut_profile: String,
    captify_hotkey: String,
    decrypt_default_fps: String,
    decrypt_default_res: String,
    decrypt_default_bitrate: String,
    decrypt_default_format: String,
    decrypt_default_codec: String,
    decrypt_default_colorspace: String,
    decrypt_out_dir: String,
    decrypt_open_explorer: bool,
    cce_auto_uncompound: bool,
    enabled_plugins: HashMap<String, bool>,
}

fn default_downloads_dir() -> String {
    if Path::new(r"E:\Downloads").is_dir() {
        return r"E:\Downloads".into();
    }
    if let Some(u) = env::var_os("USERPROFILE") {
        return PathBuf::from(u).join("Downloads").to_string_lossy().into_owned();
    }
    r"C:\Downloads".into()
}

impl Default for MinimalCfg {
    fn default() -> Self {
        let mut ep = HashMap::new();
        ep.insert("p4f".into(), true);
        ep.insert("caption_templates".into(), false);
        ep.insert("hide_update_popup".into(), true);
        ep.insert("oled_enhancer".into(), false);
        ep.insert("quick_backup".into(), true);
        ep.insert("open_drafts".into(), true);
        Self {
            active_theme: "catppuccin_mocha".into(),
            accent_override: String::new(),
            window_opacity: 100,
            show_titlebar_button: true,
            attach_settings_button: true,
            button_label: "Captify".into(),
            recolor_text: false,
            scan_interval_ms: 400,
            hide_update_popup: true,
            hide_splash: false,
            shortcut_profile: "Custom1".into(),
            captify_hotkey: "Ctrl+Shift+F12".into(),
            decrypt_default_fps: "60".into(),
            decrypt_default_res: "1080p".into(),
            decrypt_default_bitrate: "good".into(),
            decrypt_default_format: "mp4".into(),
            decrypt_default_codec: "h264".into(),
            decrypt_default_colorspace: "rec709".into(),
            decrypt_out_dir: default_downloads_dir(),
            decrypt_open_explorer: true,
            cce_auto_uncompound: true,
            enabled_plugins: ep,
        }
    }
}

#[derive(Clone)]
struct CapCutVer {
    ver_str: String,
    exe_path: PathBuf,
    dir_path: PathBuf,
    qt_major: u8,
    qt_minor: u8,
}

#[derive(Clone, Copy)]
struct HitZone {
    id: i32,
    rect: D2D1RectF,
}

struct D2DRes {
    d2d_factory: *mut c_void,
    dwrite_factory: *mut c_void,
    rt: *mut c_void,
    round_stroke: *mut c_void,
    fmt_title: *mut c_void,
    fmt_label: *mut c_void,
    fmt_val: *mut c_void,
    fmt_val_center: *mut c_void,
    fmt_btn: *mut c_void,
    fmt_btn_semi: *mut c_void,
    fmt_small: *mut c_void,
}

unsafe impl Send for D2DRes {}

impl Default for D2DRes {
    fn default() -> Self {
        Self {
            d2d_factory: null_mut(),
            dwrite_factory: null_mut(),
            rt: null_mut(),
            round_stroke: null_mut(),
            fmt_title: null_mut(),
            fmt_label: null_mut(),
            fmt_val: null_mut(),
            fmt_val_center: null_mut(),
            fmt_btn: null_mut(),
            fmt_btn_semi: null_mut(),
            fmt_small: null_mut(),
        }
    }
}

struct AppState {
    base_dir: PathBuf,
    hwnd: HWND,
    dragging: bool,
    drag_cur: POINT,
    drag_rect: RECT,
    hover_id: i32,
    pressed_id: i32,
    hits: Vec<HitZone>,
    capcut_ver: Option<CapCutVer>,
    dll_ok: bool,
    dll_synced: bool,
    installed: bool,
    theme_count: usize,
    status_msg: String,
    status_ok: i32,
    gfx: D2DRes,
}

static STATE: OnceLock<Mutex<AppState>> = OnceLock::new();

fn app() -> &'static Mutex<AppState> {
    STATE.get().unwrap()
}

fn hex_col(r: u8, g: u8, b: u8, a: f32) -> D2D1ColorF {
    D2D1ColorF {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a,
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn to_wide_len(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().collect()
}

fn pack_pt(x: f32, y: f32) -> u64 {
    (x.to_bits() as u64) | ((y.to_bits() as u64) << 32)
}

fn pt_in_f(r: D2D1RectF, x: f32, y: f32) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn loword(l: LPARAM) -> i16 {
    (l & 0xFFFF) as i16
}

fn hiword(l: LPARAM) -> i16 {
    ((l >> 16) & 0xFFFF) as i16
}

fn resolve_install_dir() -> PathBuf {
    if let Ok(cur_exe) = env::current_exe() {
        if let Some(d) = cur_exe.parent() {
            let dir_nm = d
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_lowercase();
            if d.join("config.json").is_file() || dir_nm == "captify" {
                return d.to_path_buf();
            }
        }
    }
    if let Some(la) = env::var_os("LOCALAPPDATA") {
        return PathBuf::from(la).join("Captify");
    }
    PathBuf::from(r"E:\Captify")
}

fn migrate_cfg_p4f(cfg: &mut MinimalCfg) -> bool {
    let mut changed = false;
    if let Some(old_val) = cfg.enabled_plugins.remove("compoundclipexporter") {
        cfg.enabled_plugins.entry("p4f".into()).or_insert(old_val);
        changed = true;
    }
    if !cfg.enabled_plugins.contains_key("p4f") {
        cfg.enabled_plugins.insert("p4f".into(), true);
        changed = true;
    }
    if !cfg.enabled_plugins.contains_key("caption_templates") {
        cfg.enabled_plugins.insert("caption_templates".into(), false);
        changed = true;
    }
    changed
}

fn ensure_config_file(base_dir: &Path) -> bool {
    let cfg_p = base_dir.join("config.json");
    if let Some(mut cfg) = fs::read_to_string(&cfg_p)
        .ok()
        .and_then(|s| serde_json::from_str::<MinimalCfg>(&s).ok())
    {
        if migrate_cfg_p4f(&mut cfg) {
            if let Ok(s) = serde_json::to_string_pretty(&cfg) {
                return fs::write(&cfg_p, s).is_ok();
            }
        }
        return false;
    }
    if let Some(la) = env::var_os("LOCALAPPDATA") {
        let la_cfg = PathBuf::from(la).join("Captify").join("config.json");
        if la_cfg != cfg_p {
            if let Some(mut cfg) = fs::read_to_string(&la_cfg)
                .ok()
                .and_then(|s| serde_json::from_str::<MinimalCfg>(&s).ok())
            {
                let _ = migrate_cfg_p4f(&mut cfg);
                if let Ok(s) = serde_json::to_string_pretty(&cfg) {
                    return fs::write(&cfg_p, s).is_ok();
                }
            }
        }
    }
    if let Ok(s) = serde_json::to_string_pretty(&MinimalCfg::default()) {
        return fs::write(&cfg_p, s).is_ok();
    }
    false
}

fn extract_embedded_bundle(base_dir: &Path, force_all: bool) -> Result<usize, String> {
    let _ = fs::create_dir_all(base_dir);
    for sub in ["themes", "plugins", "runtime", r"runtime\qt_plugins\generic", "backups"] {
        let _ = fs::create_dir_all(base_dir.join(sub));
    }

    let mut dec = ZlibDecoder::new(BUNDLE_ZLIB);
    let mut raw = Vec::new();
    dec.read_to_end(&mut raw).map_err(|e| format!("Bundle decompress failed: {}", e))?;
    if raw.len() < 4 {
        return Err("Embedded bundle is corrupted".into());
    }

    let count = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]) as usize;
    let mut pos = 4usize;
    let mut written = 0usize;

    for _ in 0..count {
        if pos + 3 > raw.len() {
            return Err("Truncated bundle entry".into());
        }
        let overwrite = raw[pos];
        pos += 1;
        let path_len = u16::from_le_bytes([raw[pos], raw[pos + 1]]) as usize;
        pos += 2;
        if pos + path_len + 4 > raw.len() {
            return Err("Truncated bundle path".into());
        }
        let rel_path = std::str::from_utf8(&raw[pos..pos + path_len])
            .map_err(|_| "Invalid bundle path")?;
        pos += path_len;
        let data_len = u32::from_le_bytes([raw[pos], raw[pos + 1], raw[pos + 2], raw[pos + 3]]) as usize;
        pos += 4;
        if pos + data_len > raw.len() {
            return Err("Truncated bundle payload".into());
        }
        let data = &raw[pos..pos + data_len];
        pos += data_len;

        let dst = base_dir.join(rel_path);
        let is_legacy_plugin = rel_path.starts_with(r"plugins\")
            && rel_path.ends_with(".js")
            && fs::read_to_string(&dst)
                .map(|t| {
                    t.contains("Captify Core")
                        || t.contains("Captify Community")
                        || t.contains("Export without Pro popups and hide Pro labels.")
                        || t.contains("Hides the update popup on startup.")
                        || t.contains("Makes dark panels pure black.")
                        || t.contains("Opens your CapCut projects folder.")
                        || t.contains("Backs up your latest CapCut project.")
                        || t.contains("Export Pro projects for free and hide Pro badges.")
                        || t.contains("Save and reuse caption styles in My templates.")
                })
                .unwrap_or(false);
        if !force_all && overwrite == 0 && dst.is_file() && !is_legacy_plugin {
            continue;
        }
        if dst.is_file() {
            if let Ok(existing) = fs::read(&dst) {
                if existing == data {
                    continue;
                }
            }
        }
        if let Some(par) = dst.parent() {
            let _ = fs::create_dir_all(par);
        }
        if fs::write(&dst, data).is_ok() {
            written += 1;
        }
    }

    if ensure_config_file(base_dir) {
        written += 1;
    }

    for (sub, stem, old_ext, new_ext) in [
        ("themes", "default", "json", "css"),
        ("themes", "catppuccin_mocha", "json", "css"),
        ("themes", "crimson_oled", "json", "css"),
        ("themes", "emerald_hacker", "json", "css"),
        ("themes", "midnight_purple", "json", "css"),
        ("themes", "nord_frost", "json", "css"),
        ("themes", "oled_purple", "json", "css"),
        ("plugins", "compoundclipexporter", "json", "js"),
        ("plugins", "hide_update_popup", "json", "js"),
        ("plugins", "oled_enhancer", "json", "js"),
        ("plugins", "open_drafts", "json", "js"),
        ("plugins", "quick_backup", "json", "js"),
    ] {
        let old_p = base_dir.join(sub).join(format!("{}.{}", stem, old_ext));
        let new_p = base_dir.join(sub).join(format!("{}.{}", stem, new_ext));
        if old_p.is_file() && new_p.is_file() {
            let _ = fs::remove_file(&old_p);
        }
    }
    let old_cce_js = base_dir.join("plugins").join("compoundclipexporter.js");
    let new_p4f_js = base_dir.join("plugins").join("p4f.js");
    if old_cce_js.is_file() && new_p4f_js.is_file() {
        let _ = fs::remove_file(&old_cce_js);
    }

    if let Ok(cur_exe) = env::current_exe() {
        let target_exe = base_dir.join("Captify.exe");
        let same = fs::canonicalize(&cur_exe)
            .ok()
            .zip(fs::canonicalize(&target_exe).ok())
            .map(|(a, b)| a == b)
            .unwrap_or(false);
        if !same && (force_all || !target_exe.is_file()) {
            let _ = fs::copy(&cur_exe, &target_exe);
        }
    }

    Ok(written)
}

fn parse_ver_nums(s: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let mut cur = 0u32;
    let mut in_d = false;
    for b in s.bytes() {
        if b.is_ascii_digit() {
            cur = cur.saturating_mul(10).saturating_add((b - b'0') as u32);
            in_d = true;
        } else if in_d {
            out.push(cur);
            cur = 0;
            in_d = false;
        }
    }
    if in_d {
        out.push(cur);
    }
    out
}

fn detect_qt_version(qt_core_path: &Path) -> (u8, u8, String) {
    if let Ok(bytes) = fs::read(qt_core_path) {
        let ndl = b"Qt 6.";
        if let Some(pos) = bytes.windows(ndl.len()).position(|w| w == ndl) {
            let tail = &bytes[pos + 3..(pos + 24).min(bytes.len())];
            let s = String::from_utf8_lossy(tail);
            let tok = s.split_whitespace().next().unwrap_or("6.2.2");
            let nums = parse_ver_nums(tok);
            let maj = nums.first().copied().unwrap_or(6) as u8;
            let min = nums.get(1).copied().unwrap_or(2) as u8;
            return (maj, min, format!("Qt {}", tok));
        }
    }
    (6, 2, "Qt 6.2.2".into())
}

fn detect_latest_capcut() -> Option<CapCutVer> {
    let mut roots = Vec::new();
    if let Some(la) = env::var_os("LOCALAPPDATA") {
        roots.push(PathBuf::from(la).join(r"CapCut\Apps"));
    }
    if let Some(pf) = env::var_os("PROGRAMFILES") {
        roots.push(PathBuf::from(pf).join("CapCut"));
    }
    let mut found = Vec::new();
    for root in roots {
        if let Ok(rd) = fs::read_dir(&root) {
            for ent in rd.flatten() {
                let p = ent.path();
                if !p.is_dir() {
                    continue;
                }
                let exe = p.join("CapCut.exe");
                let qt = p.join("Qt6Core.dll");
                if exe.is_file() && qt.is_file() {
                    let vstr = ent.file_name().to_string_lossy().into_owned();
                    let vnums = parse_ver_nums(&vstr);
                    if !vnums.is_empty() {
                        found.push((vnums, vstr, exe, p, qt));
                    }
                }
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().next().map(|(_v, vstr, exe, dir, qt)| {
        let (maj, min, _qstr) = detect_qt_version(&qt);
        CapCutVer {
            ver_str: vstr,
            exe_path: exe,
            dir_path: dir,
            qt_major: maj,
            qt_minor: min,
        }
    })
}

fn plugin_dll_path(base_dir: &Path) -> PathBuf {
    base_dir.join(r"runtime\qt_plugins\generic\captify.dll")
}

fn clean_stale_dlls(base_dir: &Path) -> usize {
    let mut removed = 0usize;
    let d = base_dir.join(r"runtime\qt_plugins\generic");
    if let Ok(rd) = fs::read_dir(&d) {
        for ent in rd.flatten() {
            let nm = ent.file_name().to_string_lossy().to_lowercase();
            if nm.starts_with("captify.dll.old") && fs::remove_file(ent.path()).is_ok() {
                removed += 1;
            }
        }
    }
    removed
}

fn check_dll_qt(base_dir: &Path, maj: u8, min: u8) -> (bool, bool) {
    let dll = plugin_dll_path(base_dir);
    let data = match fs::read(&dll) {
        Ok(v) => v,
        Err(_) => return (false, false),
    };
    let magic = b"QTMETADATA !\x00";
    if let Some(pos) = data.windows(magic.len()).position(|w| w == magic) {
        if pos + 15 < data.len() {
            return (true, data[pos + 13] == maj && data[pos + 14] == min);
        }
    }
    (true, false)
}

fn sync_plugin_qt_version(base_dir: &Path, maj: u8, min: u8) -> Result<bool, String> {
    let _ = clean_stale_dlls(base_dir);
    let dll = plugin_dll_path(base_dir);
    let mut data = fs::read(&dll).map_err(|_| "captify.dll is missing".to_string())?;
    let magic = b"QTMETADATA !\x00";
    if let Some(pos) = data.windows(magic.len()).position(|w| w == magic) {
        if pos + 15 < data.len() {
            if data[pos + 13] != maj || data[pos + 14] != min {
                data[pos + 13] = maj;
                data[pos + 14] = min;
                fs::write(&dll, data).map_err(|e| format!("Could not update captify.dll: {}", e))?;
                return Ok(true);
            }
            return Ok(false);
        }
    }
    Err("Qt metadata header not found in captify.dll".into())
}

fn count_themes(base_dir: &Path) -> usize {
    let mut n = 0usize;
    if let Ok(rd) = fs::read_dir(base_dir.join("themes")) {
        for ent in rd.flatten() {
            if ent.path().extension().and_then(|e| e.to_str()) == Some("css") {
                n += 1;
            }
        }
    }
    n
}

fn desktop_capcut_lnk() -> Option<PathBuf> {
    env::var_os("USERPROFILE").map(|u| PathBuf::from(u).join(r"Desktop\CapCut.lnk"))
}

fn capcut_shortcut_targets(base_dir: &Path) -> Vec<(PathBuf, PathBuf, &'static str)> {
    let mut out = Vec::new();
    if let Some(d) = desktop_capcut_lnk() {
        out.push((d, base_dir.join(r"backups\CapCut.lnk.bak"), "--src1"));
    }
    if let Some(ad) = env::var_os("APPDATA") {
        let adp = PathBuf::from(ad);
        let sm = adp.join(r"Microsoft\Windows\Start Menu\Programs\CapCut\CapCut.lnk");
        if sm.is_file() || sm.parent().map(|p| p.is_dir()).unwrap_or(false) {
            out.push((sm, base_dir.join(r"backups\CapCut_startmenu.lnk.bak"), "--src3"));
        }
        let tb = adp.join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar\CapCut.lnk");
        if tb.is_file() {
            out.push((tb, base_dir.join(r"backups\CapCut_taskbar.lnk.bak"), "--src1"));
        }
    }
    out
}

fn lnk_points_to_captify(lnk: &Path) -> bool {
    if !lnk.is_file() {
        return false;
    }
    if let Ok(raw) = fs::read(lnk) {
        let low_ascii: Vec<u8> = raw.iter().map(|b| b.to_ascii_lowercase()).collect();
        if low_ascii.windows(11).any(|w| w == b"captify.exe") {
            return true;
        }
        let u16_pat: Vec<u8> = "captify.exe".encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        let low_u16: Vec<u8> = raw
            .chunks_exact(2)
            .flat_map(|c| {
                let ch = u16::from_le_bytes([c[0], c[1]]);
                let lc = if (b'A' as u16..=b'Z' as u16).contains(&ch) { ch + 32 } else { ch };
                lc.to_le_bytes()
            })
            .collect();
        if low_u16.windows(u16_pat.len()).any(|w| w == u16_pat.as_slice()) {
            return true;
        }
    }
    false
}

fn is_shortcut_installed(base_dir: &Path) -> bool {
    base_dir.join("Captify.exe").is_file()
        && capcut_shortcut_targets(base_dir)
            .iter()
            .any(|(lnk, _, _)| lnk_points_to_captify(lnk))
}

fn normalize_picked_install_dir(picked: &Path) -> PathBuf {
    if picked.join("Captify.exe").is_file() || picked.join("config.json").is_file() {
        return picked.to_path_buf();
    }
    let name_low = picked
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if name_low.contains("captify") {
        return picked.to_path_buf();
    }
    let is_empty = fs::read_dir(picked)
        .map(|mut rd| rd.next().is_none())
        .unwrap_or(true);
    if is_empty {
        picked.to_path_buf()
    } else {
        picked.join("Captify")
    }
}

fn spawn_install_folder_picker(hwnd: HWND, cur_dir: PathBuf) {
    if PICK_DIR_OPEN.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let picked = unsafe {
            let hr_init = CoInitializeEx(null_mut(), 2);
            let mut result_path: Option<PathBuf> = None;
            let mut dlg: *mut c_void = null_mut();
            if CoCreateInstance(
                &CLSID_FILE_OPEN_DIALOG,
                null_mut(),
                1,
                &IID_IFILE_OPEN_DIALOG,
                &mut dlg,
            ) >= 0
                && !dlg.is_null()
            {
                let vt = *(dlg as *const *const usize);
                let show_fn: extern "system" fn(*mut c_void, HWND) -> i32 = std::mem::transmute(*vt.add(3));
                let set_opts: extern "system" fn(*mut c_void, u32) -> i32 = std::mem::transmute(*vt.add(9));
                let get_opts: extern "system" fn(*mut c_void, *mut u32) -> i32 = std::mem::transmute(*vt.add(10));
                let set_folder: extern "system" fn(*mut c_void, *mut c_void) -> i32 = std::mem::transmute(*vt.add(12));
                let set_title: extern "system" fn(*mut c_void, *const u16) -> i32 = std::mem::transmute(*vt.add(17));
                let get_result: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 = std::mem::transmute(*vt.add(20));

                let mut opts: u32 = 0;
                get_opts(dlg, &mut opts);
                set_opts(dlg, opts | 0x20 | 0x40 | 0x800);

                let title_w = to_wide("Choose install folder");
                set_title(dlg, title_w.as_ptr());

                let init_dir = if cur_dir.is_dir() {
                    Some(cur_dir.as_path())
                } else {
                    cur_dir.parent().filter(|p| p.is_dir())
                };
                if let Some(d) = init_dir {
                    let p_w = to_wide(&d.to_string_lossy());
                    let mut folder_item: *mut c_void = null_mut();
                    if SHCreateItemFromParsingName(p_w.as_ptr(), null_mut(), &IID_ISHELL_ITEM, &mut folder_item) >= 0
                        && !folder_item.is_null()
                    {
                        set_folder(dlg, folder_item);
                        com_release(folder_item);
                    }
                }

                if show_fn(dlg, hwnd) >= 0 {
                    let mut item: *mut c_void = null_mut();
                    if get_result(dlg, &mut item) >= 0 && !item.is_null() {
                        let ivt = *(item as *const *const usize);
                        let get_name: extern "system" fn(*mut c_void, u32, *mut *mut u16) -> i32 =
                            std::mem::transmute(*ivt.add(5));
                        let mut psz: *mut u16 = null_mut();
                        if get_name(item, 0x80058000, &mut psz) >= 0 && !psz.is_null() {
                            let mut len = 0usize;
                            while *psz.add(len) != 0 {
                                len += 1;
                            }
                            let s = String::from_utf16_lossy(std::slice::from_raw_parts(psz, len));
                            if !s.trim().is_empty() {
                                result_path = Some(PathBuf::from(s.trim()));
                            }
                            CoTaskMemFree(psz as *mut c_void);
                        }
                        com_release(item);
                    }
                }
                com_release(dlg);
            }
            if hr_init >= 0 {
                CoUninitialize();
            }
            result_path
        };
        PICK_DIR_OPEN.store(false, Ordering::SeqCst);
        if let Some(raw_dir) = picked {
            let chosen = normalize_picked_install_dir(&raw_dir);
            if let Some(m) = STATE.get() {
                if let Ok(mut st) = m.lock() {
                    st.base_dir = chosen;
                    st.status_ok = 0;
                    st.status_msg = "Folder updated.".into();
                    refresh_status(&mut st);
                }
            }
            unsafe { PostMessageW(hwnd, WM_APP_REFRESH, 0, 0); }
        }
    });
}

fn clean_stale_exes(base_dir: &Path) {
    let old_p = base_dir.join("Captify.old.exe");
    if old_p.is_file() {
        let _ = fs::remove_file(&old_p);
    }
    let new_p = base_dir.join("Captify.new.exe");
    if new_p.is_file() {
        let _ = fs::remove_file(&new_p);
    }
}

fn fetch_and_apply_latest_exe(base_dir: &Path) -> Result<Option<String>, String> {
    clean_stale_exes(base_dir);
    let rel = updater::fetch_latest_release()?;
    if !updater::is_newer_version(&rel.tag, updater::CAPTIFY_VERSION) {
        return Ok(None);
    }
    let exe_url = rel
        .exe_url
        .ok_or_else(|| format!("Release {} has no Captify.exe asset", rel.tag))?;
    let new_exe = base_dir.join("Captify.new.exe");
    let dst_exe = base_dir.join("Captify.exe");
    let old_exe = base_dir.join("Captify.old.exe");
    updater::download_exe(&exe_url, &new_exe)?;
    if dst_exe.is_file() {
        let _ = fs::remove_file(&old_exe);
        fs::rename(&dst_exe, &old_exe)
            .map_err(|e| format!("Could not swap Captify.exe: {}", e))?;
    }
    if let Err(e) = fs::rename(&new_exe, &dst_exe) {
        if old_exe.is_file() {
            let _ = fs::rename(&old_exe, &dst_exe);
        }
        return Err(format!("Could not install new Captify.exe: {}", e));
    }
    let _ = Command::new(&dst_exe)
        .args(["--extract", &base_dir.to_string_lossy()])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    Ok(Some(rel.tag))
}

fn is_running_from_dir(base_dir: &Path) -> bool {
    let Ok(cur_exe) = env::current_exe() else {
        return false;
    };
    let target_exe = base_dir.join("Captify.exe");
    fs::canonicalize(&cur_exe)
        .ok()
        .zip(fs::canonicalize(&target_exe).ok())
        .map(|(a, b)| a == b)
        .unwrap_or(false)
}

fn copy_self_to_install_dir(base_dir: &Path) {
    let Ok(cur_exe) = env::current_exe() else {
        return;
    };
    let target_exe = base_dir.join("Captify.exe");
    let same = fs::canonicalize(&cur_exe)
        .ok()
        .zip(fs::canonicalize(&target_exe).ok())
        .map(|(a, b)| a == b)
        .unwrap_or(false);
    if same {
        return;
    }
    let _ = fs::create_dir_all(base_dir);
    if fs::copy(&cur_exe, &target_exe).is_err() && target_exe.is_file() {
        let old_exe = base_dir.join("Captify.old.exe");
        let _ = fs::remove_file(&old_exe);
        if fs::rename(&target_exe, &old_exe).is_ok() {
            if fs::copy(&cur_exe, &target_exe).is_err() {
                let _ = fs::rename(&old_exe, &target_exe);
            }
        }
    }
}

fn create_captify_shortcuts(base_dir: &Path) -> usize {
    let exe = base_dir.join("Captify.exe");
    let exe_esc = exe.display().to_string().replace('\'', "''");
    let dir_esc = base_dir.display().to_string().replace('\'', "''");
    let mut cmds = Vec::new();
    let mut expected = 0usize;

    if let Some(u) = env::var_os("USERPROFILE") {
        let d_lnk = PathBuf::from(u).join(r"Desktop\Captify.lnk");
        if let Some(par) = d_lnk.parent() {
            let _ = fs::create_dir_all(par);
        }
        let d_esc = d_lnk.display().to_string().replace('\'', "''");
        cmds.push(format!(
            "$s = $ws.CreateShortcut('{}'); $s.TargetPath = '{}'; $s.Arguments = ''; $s.WorkingDirectory = '{}'; $s.IconLocation = '{},0'; $s.Description = 'Captify Launcher'; $s.Save()",
            d_esc, exe_esc, dir_esc, exe_esc
        ));
        expected += 1;
    }

    if let Some(ad) = env::var_os("APPDATA") {
        let sm_dir = PathBuf::from(ad).join(r"Microsoft\Windows\Start Menu\Programs\Captify");
        let _ = fs::create_dir_all(&sm_dir);
        let sm_lnk = sm_dir.join("Captify.lnk");
        let sm_esc = sm_lnk.display().to_string().replace('\'', "''");
        cmds.push(format!(
            "$s = $ws.CreateShortcut('{}'); $s.TargetPath = '{}'; $s.Arguments = ''; $s.WorkingDirectory = '{}'; $s.IconLocation = '{},0'; $s.Description = 'Captify Launcher'; $s.Save()",
            sm_esc, exe_esc, dir_esc, exe_esc
        ));
        let fld_lnk = sm_dir.join("Captify Folder.lnk");
        let fld_esc = fld_lnk.display().to_string().replace('\'', "''");
        cmds.push(format!(
            "$s = $ws.CreateShortcut('{}'); $s.TargetPath = '{}'; $s.Description = 'Open Captify Folder'; $s.Save()",
            fld_esc, dir_esc
        ));
        expected += 2;
    }

    if cmds.is_empty() {
        return 0;
    }
    let ps = format!("$ws = New-Object -ComObject WScript.Shell; {}", cmds.join("; "));
    let ok = Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if ok { expected } else { 0 }
}

fn remove_captify_shortcuts() {
    if let Some(u) = env::var_os("USERPROFILE") {
        let d_lnk = PathBuf::from(u).join(r"Desktop\Captify.lnk");
        if d_lnk.is_file() {
            let _ = fs::remove_file(&d_lnk);
        }
    }
    if let Some(ad) = env::var_os("APPDATA") {
        let sm_dir = PathBuf::from(ad).join(r"Microsoft\Windows\Start Menu\Programs\Captify");
        if sm_dir.is_dir() {
            let _ = fs::remove_dir_all(&sm_dir);
        }
    }
}

fn install_to_shortcut_inner(base_dir: &Path) -> Result<(String, Option<String>, bool), String> {
    let fetched_tag = fetch_and_apply_latest_exe(base_dir).ok().flatten();
    if fetched_tag.is_none() {
        extract_embedded_bundle(base_dir, false)?;
        copy_self_to_install_dir(base_dir);
    }
    if let Some(ver) = detect_latest_capcut() {
        let _ = sync_plugin_qt_version(base_dir, ver.qt_major, ver.qt_minor);
    }
    let targets = capcut_shortcut_targets(base_dir);
    if targets.is_empty() {
        return Err("No CapCut shortcut locations found".into());
    }
    let captify_exe = base_dir.join("Captify.exe");
    let capcut_ico = env::var_os("LOCALAPPDATA")
        .map(|la| PathBuf::from(la).join(r"CapCut\Apps\CapCut.exe"))
        .unwrap_or_else(|| captify_exe.clone());
    let mut updated = 0usize;
    for (lnk, bak, _) in targets {
        if lnk.is_file() && !bak.is_file() && !lnk_points_to_captify(&lnk) {
            let _ = fs::copy(&lnk, &bak);
        }
        if let Some(par) = lnk.parent() {
            let _ = fs::create_dir_all(par);
        }
        let ps = format!(
            "$ws = New-Object -ComObject WScript.Shell; $s = $ws.CreateShortcut('{}'); $s.TargetPath = '{}'; $s.Arguments = '--launch'; $s.WorkingDirectory = '{}'; $s.IconLocation = '{},0'; $s.Description = 'CapCut with Captify'; $s.Save()",
            lnk.display().to_string().replace('\'', "''"),
            captify_exe.display().to_string().replace('\'', "''"),
            base_dir.display().to_string().replace('\'', "''"),
            capcut_ico.display().to_string().replace('\'', "''")
        );
        let ok = Command::new("powershell")
            .args(["-NoProfile", "-Command", &ps])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            updated += 1;
        }
    }
    let _ = create_captify_shortcuts(base_dir);
    let from_outside = !is_running_from_dir(base_dir);
    let relaunch_installed = fetched_tag.is_some() || from_outside;
    if updated > 0 {
        if let Some(tag) = fetched_tag {
            Ok((format!("Installed {}.", tag), Some(tag), relaunch_installed))
        } else if from_outside {
            Ok(("Installed. Opening...".into(), None, true))
        } else {
            Ok(("Installed.".into(), None, false))
        }
    } else {
        Err("Failed to update CapCut shortcuts".into())
    }
}

fn install_to_shortcut(base_dir: &Path) -> Result<String, String> {
    install_to_shortcut_inner(base_dir).map(|(msg, _, _)| msg)
}

fn remove_install_dir(dir: &Path, self_inside: bool) -> bool {
    if !dir.is_dir() {
        return false;
    }
    if dir.join("source").join("Cargo.toml").is_file() {
        for sub in ["runtime", "backups"] {
            let p = dir.join(sub);
            if p.is_dir() {
                let _ = fs::remove_dir_all(&p);
            }
        }
        return false;
    }
    for sub in ["runtime", "overrides", "backups"] {
        let p = dir.join(sub);
        if p.is_dir() {
            let _ = fs::remove_dir_all(&p);
        }
    }
    for nm in ["Captify.old.exe", "Captify.new.exe"] {
        let p = dir.join(nm);
        if p.is_file() {
            let _ = fs::remove_file(&p);
        }
    }
    if self_inside {
        let exe = dir.join("Captify.exe");
        let exe_esc = exe.display().to_string().replace('\'', "''");
        let ps = format!(
            "Start-Sleep -Milliseconds 800; Remove-Item -LiteralPath '{}' -Force -ErrorAction SilentlyContinue",
            exe_esc
        );
        let _ = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &ps])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .spawn();
        true
    } else {
        let exe = dir.join("Captify.exe");
        if exe.is_file() {
            let _ = fs::remove_file(&exe);
        }
        let _ = fs::remove_dir(dir);
        false
    }
}

fn uninstall_from_shortcut_inner(base_dir: &Path) -> Result<(String, bool), String> {
    remove_captify_shortcuts();
    let orig = env::var_os("LOCALAPPDATA")
        .map(|la| PathBuf::from(la).join(r"CapCut\Apps\CapCut.exe"));
    for (lnk, bak, def_arg) in capcut_shortcut_targets(base_dir) {
        if bak.is_file() {
            if fs::copy(&bak, &lnk).is_ok() {
                let _ = fs::remove_file(&bak);
            }
        } else if let Some(ref orig_p) = orig {
            if lnk_points_to_captify(&lnk) {
                let ps = format!(
                    "$ws = New-Object -ComObject WScript.Shell; $s = $ws.CreateShortcut('{}'); $s.TargetPath = '{}'; $s.Arguments = '{}'; $s.IconLocation = '{},0'; $s.Save()",
                    lnk.display().to_string().replace('\'', "''"),
                    orig_p.display().to_string().replace('\'', "''"),
                    def_arg,
                    orig_p.display().to_string().replace('\'', "''")
                );
                let _ = Command::new("powershell")
                    .args(["-NoProfile", "-Command", &ps])
                    .creation_flags(CREATE_NO_WINDOW)
                    .status();
            }
        }
    }
    if is_capcut_running() && is_captify_live_fresh(base_dir) {
        let _ = Command::new("taskkill")
            .args(["/F", "/IM", "CapCut.exe"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        for _ in 0..15 {
            if !is_capcut_running() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
    }
    let mut close_self = false;
    if let Some(la) = env::var_os("LOCALAPPDATA") {
        let la_cap = PathBuf::from(la).join("Captify");
        let same = fs::canonicalize(&la_cap)
            .ok()
            .zip(fs::canonicalize(base_dir).ok())
            .map(|(a, b)| a == b)
            .unwrap_or(false);
        if !same && la_cap.is_dir() {
            if remove_install_dir(&la_cap, is_running_from_dir(&la_cap)) {
                close_self = true;
            }
        }
    }
    if remove_install_dir(base_dir, is_running_from_dir(base_dir)) {
        close_self = true;
    }
    let msg = if close_self {
        "Uninstalled. Closing...".into()
    } else {
        "Uninstalled.".into()
    };
    Ok((msg, close_self))
}

fn uninstall_from_shortcut(base_dir: &Path) -> Result<String, String> {
    uninstall_from_shortcut_inner(base_dir).map(|(msg, _)| msg)
}

fn run_update(base_dir: &Path) -> Result<String, String> {
    let remote = fetch_and_apply_latest_exe(base_dir);
    let mut remote_tag = None;
    let mut offline_note = false;
    match remote {
        Ok(Some(tag)) => {
            remote_tag = Some(tag);
        }
        Ok(None) => {
            let _ = extract_embedded_bundle(base_dir, false)?;
        }
        Err(_) => {
            offline_note = true;
            let _ = extract_embedded_bundle(base_dir, false)?;
        }
    }
    let ver = detect_latest_capcut();
    if let Some(ref v) = ver {
        let _ = sync_plugin_qt_version(base_dir, v.qt_major, v.qt_minor)?;
    }
    if let Some(tag) = remote_tag {
        Ok(format!("Updated to {}.", tag))
    } else if offline_note {
        Ok("Offline.".into())
    } else {
        Ok("Up to date.".into())
    }
}

fn run_repair(base_dir: &Path) -> Result<String, String> {
    let mut fixed = extract_embedded_bundle(base_dir, true)?;
    fixed += clean_stale_dlls(base_dir);
    let ver = detect_latest_capcut().ok_or("CapCut not found")?;
    if sync_plugin_qt_version(base_dir, ver.qt_major, ver.qt_minor)? {
        fixed += 1;
    }
    if is_shortcut_installed(base_dir) {
        let _ = install_to_shortcut(base_dir);
    }
    if fixed > 0 {
        Ok("Repaired.".into())
    } else {
        Ok("Everything looks good.".into())
    }
}

fn is_capcut_running() -> bool {
    Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq CapCut.exe", "/FO", "CSV", "/NH"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains("capcut.exe"))
        .unwrap_or(false)
}

fn is_captify_live_fresh(base_dir: &Path) -> bool {
    let p = base_dir.join(r"runtime\live_state.txt");
    let txt = match fs::read_to_string(&p) {
        Ok(s) => s,
        Err(_) => return false,
    };
    let mut ts_val: Option<u64> = None;
    for ln in txt.lines() {
        if let Some(v) = ln.strip_prefix("ts=") {
            ts_val = v.trim().parse::<u64>().ok();
            break;
        }
    }
    let now_s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    ts_val.map(|t| now_s.saturating_sub(t) <= 6).unwrap_or(false)
}

fn append_runtime_log(base_dir: &Path, msg: &str) {
    use std::io::Write;
    let rt = base_dir.join("runtime");
    let _ = fs::create_dir_all(&rt);
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(rt.join("cce_log.txt"))
    {
        let _ = writeln!(f, "[{}] {}", ts, msg);
    }
}

fn sync_project_timeline_files(project_dir: &Path, data: &[u8]) -> usize {
    let mut synced = 0usize;
    for nm in ["draft_content.json.bak", "template-2.tmp"] {
        let p = project_dir.join(nm);
        if p.is_file() && fs::write(&p, data).is_ok() {
            synced += 1;
        }
    }
    let tl_root = project_dir.join("Timelines");
    if let Ok(rd) = fs::read_dir(&tl_root) {
        for ent in rd.flatten() {
            let td = ent.path();
            if !td.is_dir() {
                continue;
            }
            let dc = td.join("draft_content.json");
            if dc.is_file() && fs::write(&dc, data).is_ok() {
                synced += 1;
            }
            for nm in ["draft_content.json.bak", "template-2.tmp"] {
                let p = td.join(nm);
                if p.is_file() && fs::write(&p, data).is_ok() {
                    synced += 1;
                }
            }
            let patch_dir = td.join("attachment").join("patch");
            for nm in ["mini_draft.json", "patch.json"] {
                let pp = patch_dir.join(nm);
                if pp.is_file() {
                    let _ = fs::remove_file(&pp);
                }
            }
        }
    }
    synced
}

fn apply_draft_and_restart(base_dir: &Path, pending: &Path, draft: &Path) {
    append_runtime_log(base_dir, &format!("restart worker start pending={} draft={}", pending.display(), draft.display()));
    std::thread::sleep(std::time::Duration::from_millis(350));
    let _ = Command::new("taskkill")
        .args(["/F", "/IM", "CapCut.exe"])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
    for i in 0..35 {
        if !is_capcut_running() {
            break;
        }
        if i == 10 {
            let _ = Command::new("taskkill")
                .args(["/F", "/IM", "CapCut.exe"])
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    if pending.is_file() {
        let want_len = fs::metadata(pending).map(|m| m.len()).unwrap_or(0);
        let mut applied = false;
        let mut last_err = String::new();
        for _ in 0..12 {
            match fs::copy(pending, draft) {
                Ok(n) if n == want_len || want_len == 0 => {
                    applied = true;
                    break;
                }
                Ok(n) => {
                    last_err = format!("size mismatch {}/{}", n, want_len);
                }
                Err(e) => {
                    last_err = e.to_string();
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(150));
        }
        if applied {
            let mut tl_synced = 0usize;
            if let (Some(pdir), Ok(bytes)) = (draft.parent(), fs::read(draft)) {
                tl_synced = sync_project_timeline_files(pdir, &bytes);
            }
            let _ = fs::remove_file(pending);
            append_runtime_log(base_dir, &format!("restart worker applied draft ({} bytes, synced {} timeline file(s))", want_len, tl_synced));
        } else {
            append_runtime_log(base_dir, &format!("restart worker copy failed: {}", last_err));
        }
    } else {
        append_runtime_log(base_dir, "restart worker pending file missing");
    }
    std::thread::sleep(std::time::Duration::from_millis(250));
    match launch_capcut(base_dir) {
        Ok(msg) => append_runtime_log(base_dir, &format!("restart worker relaunched: {}", msg)),
        Err(e) => append_runtime_log(base_dir, &format!("restart worker relaunch failed: {}", e)),
    }
}

fn launch_capcut(base_dir: &Path) -> Result<String, String> {
    extract_embedded_bundle(base_dir, false)?;
    let ver = detect_latest_capcut().ok_or("No CapCut installation found")?;
    let _ = sync_plugin_qt_version(base_dir, ver.qt_major, ver.qt_minor);

    let running = is_capcut_running();
    let fresh = if running { is_captify_live_fresh(base_dir) } else { false };
    let qt_plg = base_dir.join(r"runtime\qt_plugins");
    let qt_gen = base_dir.join(r"runtime\qt_plugins\generic");
    let cap_plg = ver.dir_path.join("plugins");
    let plg_env = format!("{};{}", qt_plg.display(), cap_plg.display());
    let stub = ver.dir_path.parent().map(|p| p.join("CapCut.exe"));
    let (exe, wd) = match stub {
        Some(ref s) if s.is_file() => (s.clone(), s.parent().unwrap_or(&ver.dir_path).to_path_buf()),
        _ => (ver.exe_path.clone(), ver.dir_path.clone()),
    };

    if running && fresh {
        let _ = Command::new(&exe)
            .arg("--src1")
            .current_dir(&wd)
            .env("QT_PLUGIN_PATH", &plg_env)
            .env("QT_GENERIC_PLUGIN_PATH", &qt_gen)
            .env("QT_QPA_GENERIC_PLUGINS", "captify")
            .spawn();
        return Ok("CapCut is already open.".into());
    }
    if running && !fresh {
        let _ = Command::new("taskkill")
            .args(["/F", "/IM", "CapCut.exe"])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        std::thread::sleep(std::time::Duration::from_millis(700));
    }

    Command::new(&exe)
        .arg("--src1")
        .current_dir(&wd)
        .env("QT_PLUGIN_PATH", plg_env)
        .env("QT_GENERIC_PLUGIN_PATH", qt_gen)
        .env("QT_QPA_GENERIC_PLUGINS", "captify")
        .spawn()
        .map_err(|e| format!("Failed to launch CapCut: {}", e))?;

    Ok("Launched CapCut.".into())
}

fn refresh_status(st: &mut AppState) {
    let bd = st.base_dir.clone();
    st.capcut_ver = detect_latest_capcut();
    st.installed = is_shortcut_installed(&bd);
    st.theme_count = count_themes(&bd);
    if let Some(ref v) = st.capcut_ver {
        let (ok, sync) = check_dll_qt(&bd, v.qt_major, v.qt_minor);
        st.dll_ok = ok;
        st.dll_synced = sync;
    } else {
        st.dll_ok = plugin_dll_path(&bd).is_file();
        st.dll_synced = false;
    }
}

fn get_dpi(hwnd: HWND) -> f32 {
    let d = unsafe { GetDpiForWindow(hwnd) };
    if d >= 72 { d as f32 } else { 96.0 }
}

unsafe fn com_release(ptr: *mut c_void) {
    if !ptr.is_null() {
        let vt = *(ptr as *const *const usize);
        let rel: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vt.add(2));
        rel(ptr);
    }
}

unsafe fn make_text_fmt(
    dw: *mut c_void,
    size: f32,
    weight: u32,
    halign: u32,
    valign: u32,
    ellipsis: bool,
) -> *mut c_void {
    let vt = *(dw as *const *const usize);
    let create_fmt: extern "system" fn(
        *mut c_void,
        *const u16,
        *mut c_void,
        u32,
        u32,
        u32,
        f32,
        *const u16,
        *mut *mut c_void,
    ) -> i32 = std::mem::transmute(*vt.add(15));
    let fam = to_wide("Segoe UI");
    let loc = to_wide("en-US");
    let mut fmt: *mut c_void = null_mut();
    let hr = create_fmt(dw, fam.as_ptr(), null_mut(), weight, 0, 5, size, loc.as_ptr(), &mut fmt);
    if hr < 0 || fmt.is_null() {
        return null_mut();
    }
    let fvt = *(fmt as *const *const usize);
    let set_ta: extern "system" fn(*mut c_void, u32) -> i32 = std::mem::transmute(*fvt.add(3));
    let set_pa: extern "system" fn(*mut c_void, u32) -> i32 = std::mem::transmute(*fvt.add(4));
    let set_ww: extern "system" fn(*mut c_void, u32) -> i32 = std::mem::transmute(*fvt.add(5));
    let set_tr: extern "system" fn(*mut c_void, *const DWriteTrimming, *mut c_void) -> i32 =
        std::mem::transmute(*fvt.add(9));
    set_ta(fmt, halign);
    set_pa(fmt, valign);
    set_ww(fmt, 1);
    if ellipsis {
        let mk_ell: extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> i32 =
            std::mem::transmute(*vt.add(20));
        let mut sign: *mut c_void = null_mut();
        if mk_ell(dw, fmt, &mut sign) >= 0 && !sign.is_null() {
            let trim = DWriteTrimming { granularity: 1, delimiter: 0, delimiter_count: 0 };
            set_tr(fmt, &trim, sign);
            com_release(sign);
        }
    }
    fmt
}

unsafe fn ensure_d2d_base(gfx: &mut D2DRes) -> bool {
    if gfx.d2d_factory.is_null() {
        let mut f: *mut c_void = null_mut();
        if D2D1CreateFactory(0, &IID_ID2D1_FACTORY, null(), &mut f) < 0 || f.is_null() {
            return false;
        }
        gfx.d2d_factory = f;
        let vt = *(f as *const *const usize);
        let mk_ss: extern "system" fn(
            *mut c_void,
            *const D2D1StrokeStyleProps,
            *const f32,
            u32,
            *mut *mut c_void,
        ) -> i32 = std::mem::transmute(*vt.add(11));
        let props = D2D1StrokeStyleProps {
            start_cap: 2,
            end_cap: 2,
            dash_cap: 2,
            line_join: 2,
            miter_limit: 10.0,
            dash_style: 0,
            dash_offset: 0.0,
        };
        let mut ss: *mut c_void = null_mut();
        if mk_ss(f, &props, null(), 0, &mut ss) >= 0 {
            gfx.round_stroke = ss;
        }
    }
    if gfx.dwrite_factory.is_null() {
        let mut dw: *mut c_void = null_mut();
        if DWriteCreateFactory(0, &IID_IDWRITE_FACTORY, &mut dw) < 0 || dw.is_null() {
            return false;
        }
        gfx.dwrite_factory = dw;
        gfx.fmt_title = make_text_fmt(dw, 13.0, 600, 0, 2, false);
        gfx.fmt_label = make_text_fmt(dw, 12.0, 400, 0, 2, false);
        gfx.fmt_val = make_text_fmt(dw, 12.0, 400, 0, 2, true);
        gfx.fmt_val_center = make_text_fmt(dw, 12.0, 400, 2, 2, true);
        gfx.fmt_btn = make_text_fmt(dw, 12.0, 500, 2, 2, false);
        gfx.fmt_btn_semi = make_text_fmt(dw, 12.0, 600, 2, 2, false);
        gfx.fmt_small = make_text_fmt(dw, 11.2, 400, 0, 2, true);
    }
    true
}

unsafe fn ensure_rt(hwnd: HWND, gfx: &mut D2DRes) -> bool {
    if !ensure_d2d_base(gfx) {
        return false;
    }
    if !gfx.rt.is_null() {
        return true;
    }
    let mut rc = RECT::default();
    GetClientRect(hwnd, &mut rc);
    let pw = (rc.right - rc.left).max(1) as u32;
    let ph = (rc.bottom - rc.top).max(1) as u32;
    let dpi = get_dpi(hwnd);
    let rtp = D2D1RenderTargetProps {
        rt_type: 0,
        pixel_format: D2D1PixelFormat { format: 0, alpha_mode: 0 },
        dpi_x: dpi,
        dpi_y: dpi,
        usage: 0,
        min_level: 0,
    };
    let hrtp = D2D1HwndRenderTargetProps {
        hwnd,
        pixel_size: D2D1SizeU { width: pw, height: ph },
        present_options: 0,
    };
    let vt = *(gfx.d2d_factory as *const *const usize);
    let mk_rt: extern "system" fn(
        *mut c_void,
        *const D2D1RenderTargetProps,
        *const D2D1HwndRenderTargetProps,
        *mut *mut c_void,
    ) -> i32 = std::mem::transmute(*vt.add(14));
    let mut rt: *mut c_void = null_mut();
    if mk_rt(gfx.d2d_factory, &rtp, &hrtp, &mut rt) < 0 || rt.is_null() {
        return false;
    }
    let rvt = *(rt as *const *const usize);
    let set_aa: extern "system" fn(*mut c_void, u32) = std::mem::transmute(*rvt.add(32));
    let set_taa: extern "system" fn(*mut c_void, u32) = std::mem::transmute(*rvt.add(34));
    let set_dpi: extern "system" fn(*mut c_void, f32, f32) = std::mem::transmute(*rvt.add(51));
    set_aa(rt, 0);
    set_taa(rt, 2);
    set_dpi(rt, dpi, dpi);
    gfx.rt = rt;
    true
}

unsafe fn mk_brush(rt: *mut c_void, c: D2D1ColorF) -> *mut c_void {
    let vt = *(rt as *const *const usize);
    let f: extern "system" fn(*mut c_void, *const D2D1ColorF, *const c_void, *mut *mut c_void) -> i32 =
        std::mem::transmute(*vt.add(8));
    let mut b: *mut c_void = null_mut();
    f(rt, &c, null(), &mut b);
    b
}

unsafe fn fill_rr(rt: *mut c_void, r: D2D1RectF, rad: f32, c: D2D1ColorF) {
    let b = mk_brush(rt, c);
    if b.is_null() { return; }
    let vt = *(rt as *const *const usize);
    let f: extern "system" fn(*mut c_void, *const D2D1RoundedRect, *mut c_void) =
        std::mem::transmute(*vt.add(19));
    let rr = D2D1RoundedRect { rect: r, radius_x: rad, radius_y: rad };
    f(rt, &rr, b);
    com_release(b);
}

unsafe fn draw_rr(rt: *mut c_void, r: D2D1RectF, rad: f32, c: D2D1ColorF, width: f32) {
    let b = mk_brush(rt, c);
    if b.is_null() { return; }
    let vt = *(rt as *const *const usize);
    let f: extern "system" fn(*mut c_void, *const D2D1RoundedRect, *mut c_void, f32, *mut c_void) =
        std::mem::transmute(*vt.add(18));
    let rr = D2D1RoundedRect { rect: r, radius_x: rad, radius_y: rad };
    f(rt, &rr, b, width, null_mut());
    com_release(b);
}

unsafe fn fill_rect(rt: *mut c_void, r: D2D1RectF, c: D2D1ColorF) {
    let b = mk_brush(rt, c);
    if b.is_null() { return; }
    let vt = *(rt as *const *const usize);
    let f: extern "system" fn(*mut c_void, *const D2D1RectF, *mut c_void) =
        std::mem::transmute(*vt.add(17));
    f(rt, &r, b);
    com_release(b);
}

unsafe fn draw_line(rt: *mut c_void, x0: f32, y0: f32, x1: f32, y1: f32, c: D2D1ColorF, width: f32, ss: *mut c_void) {
    let b = mk_brush(rt, c);
    if b.is_null() { return; }
    let vt = *(rt as *const *const usize);
    let f: extern "system" fn(*mut c_void, u64, u64, *mut c_void, f32, *mut c_void) =
        std::mem::transmute(*vt.add(15));
    f(rt, pack_pt(x0, y0), pack_pt(x1, y1), b, width, ss);
    com_release(b);
}

unsafe fn draw_txt(rt: *mut c_void, fmt: *mut c_void, s: &str, r: D2D1RectF, c: D2D1ColorF) {
    if fmt.is_null() { return; }
    let b = mk_brush(rt, c);
    if b.is_null() { return; }
    let w = to_wide_len(s);
    let vt = *(rt as *const *const usize);
    let f: extern "system" fn(
        *mut c_void,
        *const u16,
        u32,
        *mut c_void,
        *const D2D1RectF,
        *mut c_void,
        u32,
        u32,
    ) = std::mem::transmute(*vt.add(27));
    f(rt, w.as_ptr(), w.len() as u32, fmt, &r, b, 2, 0);
    com_release(b);
}

unsafe fn draw_folder_icon(rt: *mut c_void, x: f32, y: f32, col: D2D1ColorF, ss: *mut c_void) {
    let r_tab = D2D1RectF { left: x, top: y, right: x + 5.8, bottom: y + 3.4 };
    let r_body = D2D1RectF { left: x, top: y + 2.2, right: x + 13.0, bottom: y + 10.6 };
    draw_rr(rt, r_tab, 1.0, col, 1.2);
    fill_rr(rt, D2D1RectF { left: x + 0.6, top: y + 2.8, right: x + 12.4, bottom: y + 10.0 }, 1.0, hex_col(39, 39, 43, 1.0));
    draw_rr(rt, r_body, 1.5, col, 1.2);
    draw_line(rt, x + 0.8, y + 2.4, x + 5.4, y + 2.4, col, 0.7, ss);
}

unsafe fn paint(hwnd: HWND) {
    let mut st = app().lock().unwrap();
    if !ensure_rt(hwnd, &mut st.gfx) {
        ValidateRect(hwnd, null());
        return;
    }
    let rt = st.gfx.rt;
    let ss = st.gfx.round_stroke;
    let hov = st.hover_id;
    let prs = st.pressed_id;
    let installed = st.installed;
    let ver = st.capcut_ver.clone();
    let base_str = st.base_dir.to_string_lossy().into_owned();
    let theme_cnt = st.theme_count;
    let status_msg = st.status_msg.clone();
    let status_ok = st.status_ok;

    let bg = hex_col(27, 27, 29, 1.0);
    let ctrl = hex_col(39, 39, 43, 1.0);
    let ctrl_hov = hex_col(50, 50, 56, 1.0);
    let ctrl_prs = hex_col(32, 32, 36, 1.0);
    let sec_btn = hex_col(44, 44, 49, 1.0);
    let sec_hov = hex_col(55, 55, 61, 1.0);
    let line = hex_col(45, 45, 50, 1.0);
    let hairline = hex_col(42, 42, 46, 1.0);
    let txt_pri = hex_col(240, 240, 243, 1.0);
    let txt_lbl = hex_col(156, 156, 166, 1.0);
    let txt_dim = hex_col(112, 112, 122, 1.0);
    let txt_mid = hex_col(200, 200, 208, 1.0);
    let icon_col = hex_col(170, 170, 180, 1.0);
    let cyan = hex_col(0, 196, 204, 1.0);
    let cyan_hov = hex_col(26, 211, 219, 1.0);
    let cyan_prs = hex_col(0, 174, 181, 1.0);
    let cyan_ink = hex_col(11, 18, 19, 1.0);
    let err_col = hex_col(242, 107, 107, 1.0);
    let ok_col = hex_col(34, 211, 216, 1.0);

    let rvt = *(rt as *const *const usize);
    let begin_draw: extern "system" fn(*mut c_void) = std::mem::transmute(*rvt.add(48));
    let end_draw: extern "system" fn(*mut c_void, *mut u64, *mut u64) -> i32 = std::mem::transmute(*rvt.add(49));
    let clear: extern "system" fn(*mut c_void, *const D2D1ColorF) = std::mem::transmute(*rvt.add(47));

    begin_draw(rt);
    clear(rt, &bg);
    draw_rr(
        rt,
        D2D1RectF { left: 0.5, top: 0.5, right: WIN_W - 0.5, bottom: WIN_H - 0.5 },
        8.0,
        line,
        1.0,
    );

    let mut hits: Vec<HitZone> = Vec::new();

    draw_txt(rt, st.gfx.fmt_title, "Captify", D2D1RectF { left: 18.0, top: 0.0, right: 90.0, bottom: 42.0 }, txt_pri);
    draw_txt(rt, st.gfx.fmt_small, VERSION, D2D1RectF { left: 66.0, top: 1.0, right: 120.0, bottom: 42.0 }, txt_dim);

    let r_min = D2D1RectF { left: 434.0, top: 8.0, right: 460.0, bottom: 34.0 };
    let r_cls = D2D1RectF { left: 464.0, top: 8.0, right: 490.0, bottom: 34.0 };
    hits.push(HitZone { id: 2, rect: r_min });
    hits.push(HitZone { id: 1, rect: r_cls });
    if hov == 2 {
        fill_rr(rt, r_min, 4.0, if prs == 2 { ctrl_prs } else { ctrl_hov });
    }
    draw_line(
        rt,
        442.0,
        21.0,
        452.0,
        21.0,
        if hov == 2 { txt_pri } else { icon_col },
        1.25,
        ss,
    );
    if hov == 1 {
        fill_rr(rt, r_cls, 4.0, if prs == 1 { hex_col(160, 40, 45, 1.0) } else { ctrl_hov });
    }
    let x_col = if hov == 1 { hex_col(255, 255, 255, 1.0) } else { icon_col };
    draw_line(rt, 472.5, 16.5, 481.5, 25.5, x_col, 1.3, ss);
    draw_line(rt, 481.5, 16.5, 472.5, 25.5, x_col, 1.3, ss);

    fill_rect(rt, D2D1RectF { left: 0.0, top: 42.0, right: WIN_W, bottom: 43.0 }, hairline);

    let lx = 22.0;
    let lr = 126.0;
    let vx = 132.0;
    let vr = 478.0;

    draw_txt(rt, st.gfx.fmt_label, "CapCut", D2D1RectF { left: lx, top: 58.0, right: lr, bottom: 86.0 }, txt_lbl);
    match &ver {
        Some(v) => {
            draw_txt(
                rt,
                st.gfx.fmt_val,
                &v.ver_str,
                D2D1RectF { left: vx, top: 58.0, right: vr, bottom: 86.0 },
                txt_pri,
            );
        }
        None => {
            draw_txt(rt, st.gfx.fmt_val, "Not found", D2D1RectF { left: vx, top: 58.0, right: vr, bottom: 86.0 }, err_col);
        }
    }

    draw_txt(rt, st.gfx.fmt_label, "Folder", D2D1RectF { left: lx, top: 96.0, right: lr, bottom: 124.0 }, txt_lbl);
    let r_path = D2D1RectF { left: vx, top: 96.0, right: 442.0, bottom: 124.0 };
    fill_rr(rt, r_path, 4.0, ctrl);
    draw_txt(rt, st.gfx.fmt_val, &base_str, D2D1RectF { left: vx + 10.0, top: 96.0, right: 432.0, bottom: 124.0 }, txt_pri);

    let r_open_base = D2D1RectF { left: 450.0, top: 96.0, right: 478.0, bottom: 124.0 };
    hits.push(HitZone { id: 22, rect: r_open_base });
    fill_rr(
        rt,
        r_open_base,
        4.0,
        if prs == 22 { ctrl_prs } else if hov == 22 { ctrl_hov } else { ctrl },
    );
    draw_folder_icon(rt, 457.5, 104.5, if hov == 22 { txt_pri } else { icon_col }, ss);

    draw_txt(rt, st.gfx.fmt_label, "Shortcuts", D2D1RectF { left: lx, top: 134.0, right: lr, bottom: 162.0 }, txt_lbl);
    draw_txt(
        rt,
        st.gfx.fmt_val,
        if installed { "Installed" } else { "Not installed" },
        D2D1RectF { left: vx, top: 134.0, right: vr, bottom: 162.0 },
        if installed { txt_pri } else { txt_lbl },
    );

    draw_txt(rt, st.gfx.fmt_label, "Included", D2D1RectF { left: lx, top: 172.0, right: lr, bottom: 200.0 }, txt_lbl);
    let inc_txt = if theme_cnt > 0 {
        format!("{} themes, plugins", theme_cnt)
    } else {
        "Themes, plugins".into()
    };
    draw_txt(rt, st.gfx.fmt_val, &inc_txt, D2D1RectF { left: vx, top: 172.0, right: vr, bottom: 200.0 }, txt_mid);

    fill_rect(rt, D2D1RectF { left: lx, top: 212.0, right: vr, bottom: 213.0 }, hairline);

    draw_txt(rt, st.gfx.fmt_label, "Folders", D2D1RectF { left: lx, top: 226.0, right: lr, bottom: 254.0 }, txt_lbl);
    let r_thm = D2D1RectF { left: vx, top: 226.0, right: 301.0, bottom: 254.0 };
    let r_plg = D2D1RectF { left: 309.0, top: 226.0, right: vr, bottom: 254.0 };
    hits.push(HitZone { id: 20, rect: r_thm });
    hits.push(HitZone { id: 21, rect: r_plg });
    fill_rr(rt, r_thm, 4.0, if prs == 20 { ctrl_prs } else if hov == 20 { ctrl_hov } else { ctrl });
    draw_folder_icon(rt, 180.0, 234.5, if hov == 20 { txt_pri } else { icon_col }, ss);
    draw_txt(rt, st.gfx.fmt_btn, "Themes", D2D1RectF { left: 196.0, top: 226.0, right: 266.0, bottom: 254.0 }, txt_pri);

    fill_rr(rt, r_plg, 4.0, if prs == 21 { ctrl_prs } else if hov == 21 { ctrl_hov } else { ctrl });
    draw_folder_icon(rt, 358.0, 234.5, if hov == 21 { txt_pri } else { icon_col }, ss);
    draw_txt(rt, st.gfx.fmt_btn, "Plugins", D2D1RectF { left: 374.0, top: 226.0, right: 444.0, bottom: 254.0 }, txt_pri);

    draw_txt(rt, st.gfx.fmt_label, "Manage", D2D1RectF { left: lx, top: 264.0, right: lr, bottom: 292.0 }, txt_lbl);
    if installed {
        let gap = 8.0;
        let bw = (vr - vx - gap * 2.0) / 3.0;
        let r_upd = D2D1RectF { left: vx, top: 264.0, right: vx + bw, bottom: 292.0 };
        let r_rep = D2D1RectF { left: r_upd.right + gap, top: 264.0, right: r_upd.right + gap + bw, bottom: 292.0 };
        let r_uni = D2D1RectF { left: r_rep.right + gap, top: 264.0, right: vr, bottom: 292.0 };
        hits.push(HitZone { id: 12, rect: r_upd });
        hits.push(HitZone { id: 13, rect: r_rep });
        hits.push(HitZone { id: 14, rect: r_uni });
        for (id, rect, lbl, tc) in [
            (12, r_upd, "Update", txt_pri),
            (13, r_rep, "Repair", txt_pri),
            (14, r_uni, "Uninstall", err_col),
        ] {
            fill_rr(rt, rect, 4.0, if prs == id { ctrl_prs } else if hov == id { ctrl_hov } else { ctrl });
            draw_txt(rt, st.gfx.fmt_btn, lbl, rect, tc);
        }
    } else {
        let r_upd = D2D1RectF { left: vx, top: 264.0, right: 301.0, bottom: 292.0 };
        let r_rep = D2D1RectF { left: 309.0, top: 264.0, right: vr, bottom: 292.0 };
        hits.push(HitZone { id: 12, rect: r_upd });
        hits.push(HitZone { id: 13, rect: r_rep });
        for (id, rect, lbl) in [(12, r_upd, "Update"), (13, r_rep, "Repair")] {
            fill_rr(rt, rect, 4.0, if prs == id { ctrl_prs } else if hov == id { ctrl_hov } else { ctrl });
            draw_txt(rt, st.gfx.fmt_btn, lbl, rect, txt_pri);
        }
    }

    fill_rect(rt, D2D1RectF { left: 0.0, top: 318.0, right: WIN_W, bottom: 319.0 }, hairline);

    let st_col = if status_ok > 0 { ok_col } else if status_ok < 0 { err_col } else { txt_dim };
    let st_txt = if status_msg.is_empty() {
        "Settings -> Captify inside CapCut".to_string()
    } else {
        status_msg
    };
    draw_txt(rt, st.gfx.fmt_small, &st_txt, D2D1RectF { left: lx, top: 319.0, right: 274.0, bottom: WIN_H }, st_col);

    if installed {
        let r_pri = D2D1RectF { left: 282.0, top: 330.0, right: 396.0, bottom: 360.0 };
        let r_sec = D2D1RectF { left: 404.0, top: 330.0, right: 478.0, bottom: 360.0 };
        hits.push(HitZone { id: 10, rect: r_pri });
        hits.push(HitZone { id: 1, rect: r_sec });
        fill_rr(rt, r_pri, 4.0, if prs == 10 { cyan_prs } else if hov == 10 { cyan_hov } else { cyan });
        draw_txt(rt, st.gfx.fmt_btn_semi, "Launch CapCut", r_pri, cyan_ink);
        fill_rr(rt, r_sec, 4.0, if prs == 1 { ctrl_prs } else if hov == 1 { sec_hov } else { sec_btn });
        draw_txt(rt, st.gfx.fmt_btn, "Close", r_sec, txt_pri);
    } else {
        let r_pri = D2D1RectF { left: 296.0, top: 330.0, right: 386.0, bottom: 360.0 };
        let r_sec = D2D1RectF { left: 394.0, top: 330.0, right: 478.0, bottom: 360.0 };
        hits.push(HitZone { id: 11, rect: r_pri });
        hits.push(HitZone { id: 10, rect: r_sec });
        fill_rr(rt, r_pri, 4.0, if prs == 11 { cyan_prs } else if hov == 11 { cyan_hov } else { cyan });
        draw_txt(rt, st.gfx.fmt_btn_semi, "Install", r_pri, cyan_ink);
        fill_rr(rt, r_sec, 4.0, if prs == 10 { ctrl_prs } else if hov == 10 { sec_hov } else { sec_btn });
        draw_txt(rt, st.gfx.fmt_btn, "Launch", r_sec, txt_pri);
    }

    let hr = end_draw(rt, null_mut(), null_mut());
    if hr == D2DERR_RECREATE_TARGET {
        com_release(st.gfx.rt);
        st.gfx.rt = null_mut();
    }
    st.hits = hits;
    ValidateRect(hwnd, null());
}

fn start_update_worker(hwnd: HWND, bd: PathBuf, silent_if_current: bool) {
    std::thread::spawn(move || {
        let remote = fetch_and_apply_latest_exe(&bd);
        let mut updated_tag = None;
        let msg_opt: Option<(i32, String)> = match remote {
            Ok(Some(tag)) => {
                append_runtime_log(&bd, &format!("auto-update downloaded {}", tag));
                updated_tag = Some(tag.clone());
                Some((1, format!("Updated to {}.", tag)))
            }
            Ok(None) => {
                if silent_if_current && !is_shortcut_installed(&bd) {
                    None
                } else {
                    let _ = extract_embedded_bundle(&bd, false);
                    if let Ok(cur_exe) = env::current_exe() {
                        let target_exe = bd.join("Captify.exe");
                        let same = fs::canonicalize(&cur_exe)
                            .ok()
                            .zip(fs::canonicalize(&target_exe).ok())
                            .map(|(a, b)| a == b)
                            .unwrap_or(false);
                        if !same {
                            let _ = fs::copy(&cur_exe, &target_exe);
                        }
                    }
                    let changed = detect_latest_capcut()
                        .and_then(|v| sync_plugin_qt_version(&bd, v.qt_major, v.qt_minor).ok())
                        .unwrap_or(false);
                    if silent_if_current && !changed {
                        None
                    } else {
                        Some((1, "Up to date.".into()))
                    }
                }
            }
            Err(e) => {
                append_runtime_log(&bd, &format!("auto-update check failed: {}", e));
                if is_shortcut_installed(&bd) && !plugin_dll_path(&bd).is_file() {
                    let _ = extract_embedded_bundle(&bd, false);
                }
                if silent_if_current {
                    None
                } else {
                    Some((0, "Offline.".into()))
                }
            }
        };
        if let Some((ok, text)) = msg_opt {
            if let Some(m) = STATE.get() {
                if let Ok(mut st) = m.lock() {
                    st.status_ok = ok;
                    st.status_msg = text;
                    refresh_status(&mut st);
                }
            }
            unsafe { PostMessageW(hwnd, WM_APP_REFRESH, 0, 0); }
        }
        if let Some(tag) = updated_tag {
            std::thread::sleep(std::time::Duration::from_millis(350));
            let new_exe = bd.join("Captify.exe");
            let _ = Command::new(&new_exe)
                .args(["--no-auto-update", "--wait-restart", "--updated", &tag])
                .spawn();
            unsafe { PostMessageW(hwnd, WM_APP_RELAUNCH, 0, 0); }
        }
    });
}

fn handle_click(id: i32) {
    if id == 1 {
        let hwnd = app().lock().unwrap().hwnd;
        unsafe { DestroyWindow(hwnd); }
        return;
    }
    if id == 2 {
        let hwnd = app().lock().unwrap().hwnd;
        unsafe { ShowWindow(hwnd, SW_MINIMIZE); }
        return;
    }
    if id == 10 {
        let (hwnd, bd) = {
            let mut st = app().lock().unwrap();
            st.status_ok = 0;
            st.status_msg = "Launching CapCut...".into();
            (st.hwnd, st.base_dir.clone())
        };
        unsafe { InvalidateRect(hwnd, null(), 0); }
        let res = launch_capcut(&bd);
        {
            let mut st = app().lock().unwrap();
            match res {
                Ok(m) => { st.status_ok = 1; st.status_msg = m; }
                Err(e) => { st.status_ok = -1; st.status_msg = e; }
            }
            refresh_status(&mut st);
        }
        unsafe { InvalidateRect(hwnd, null(), 0); }
        return;
    }
    if id == 12 {
        let (hwnd, bd) = {
            let mut st = app().lock().unwrap();
            st.status_ok = 0;
            st.status_msg = "Checking updates...".into();
            (st.hwnd, st.base_dir.clone())
        };
        unsafe { InvalidateRect(hwnd, null(), 0); }
        start_update_worker(hwnd, bd, false);
        return;
    }
    if id == 11 {
        let (hwnd, bd) = {
            let mut st = app().lock().unwrap();
            st.status_ok = 0;
            st.status_msg = "Installing...".into();
            (st.hwnd, st.base_dir.clone())
        };
        unsafe { InvalidateRect(hwnd, null(), 0); }
        std::thread::spawn(move || {
            let res = install_to_shortcut_inner(&bd);
            let mut relaunch_tag = None;
            let mut should_relaunch = false;
            if let Some(m) = STATE.get() {
                if let Ok(mut st) = m.lock() {
                    match res {
                        Ok((msg, tag_opt, do_relaunch)) => {
                            st.status_ok = 1;
                            st.status_msg = msg;
                            relaunch_tag = tag_opt;
                            should_relaunch = do_relaunch;
                        }
                        Err(e) => { st.status_ok = -1; st.status_msg = e; }
                    }
                    refresh_status(&mut st);
                }
            }
            unsafe { PostMessageW(hwnd, WM_APP_REFRESH, 0, 0); }
            if should_relaunch {
                std::thread::sleep(std::time::Duration::from_millis(250));
                let new_exe = bd.join("Captify.exe");
                if let Some(tag) = relaunch_tag {
                    let _ = Command::new(&new_exe)
                        .args(["--no-auto-update", "--wait-restart", "--updated", &tag])
                        .spawn();
                } else {
                    let _ = Command::new(&new_exe)
                        .args(["--no-auto-update", "--wait-restart", "--installed"])
                        .spawn();
                }
                unsafe { PostMessageW(hwnd, WM_APP_RELAUNCH, 0, 0); }
            }
        });
        return;
    }
    if id == 14 {
        let (hwnd, bd) = {
            let mut st = app().lock().unwrap();
            st.status_ok = 0;
            st.status_msg = "Uninstalling...".into();
            (st.hwnd, st.base_dir.clone())
        };
        unsafe { InvalidateRect(hwnd, null(), 0); }
        std::thread::spawn(move || {
            let res = uninstall_from_shortcut_inner(&bd);
            let mut close_self = false;
            if let Some(m) = STATE.get() {
                if let Ok(mut st) = m.lock() {
                    match res {
                        Ok((msg, do_close)) => {
                            st.status_ok = 1;
                            st.status_msg = msg;
                            close_self = do_close;
                        }
                        Err(e) => {
                            st.status_ok = -1;
                            st.status_msg = e;
                        }
                    }
                    refresh_status(&mut st);
                }
            }
            unsafe { PostMessageW(hwnd, WM_APP_REFRESH, 0, 0); }
            if close_self {
                std::thread::sleep(std::time::Duration::from_millis(400));
                unsafe { PostMessageW(hwnd, WM_APP_RELAUNCH, 0, 0); }
            }
        });
        return;
    }
    if id == 22 {
        let (hwnd, bd) = {
            let st = app().lock().unwrap();
            (st.hwnd, st.base_dir.clone())
        };
        spawn_install_folder_picker(hwnd, bd);
        return;
    }
    let hwnd = {
        let mut st = app().lock().unwrap();
        let bd = st.base_dir.clone();
        match id {
            13 => match run_repair(&bd) {
                Ok(m) => { st.status_ok = 1; st.status_msg = m; }
                Err(e) => { st.status_ok = -1; st.status_msg = e; }
            },
            20 => {
                let d = bd.join("themes");
                let _ = fs::create_dir_all(&d);
                let _ = Command::new("explorer.exe").arg(&d).spawn();
                st.status_ok = 0;
                st.status_msg = "Opened themes.".into();
            }
            21 => {
                let d = bd.join("plugins");
                let _ = fs::create_dir_all(&d);
                let _ = Command::new("explorer.exe").arg(&d).spawn();
                st.status_ok = 0;
                st.status_msg = "Opened plugins.".into();
            }
            _ => {}
        }
        refresh_status(&mut st);
        st.hwnd
    };
    unsafe { InvalidateRect(hwnd, null(), 0); }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            if STATE.get().is_some() {
                paint(hwnd);
            }
            0
        }
        WM_SIZE => {
            if let Some(m) = STATE.get() {
                let st = m.lock().unwrap();
                if !st.gfx.rt.is_null() {
                    let pw = (lp & 0xFFFF) as u32;
                    let ph = ((lp >> 16) & 0xFFFF) as u32;
                    if pw > 0 && ph > 0 {
                        let vt = *(st.gfx.rt as *const *const usize);
                        let rsz: extern "system" fn(*mut c_void, *const D2D1SizeU) -> i32 =
                            std::mem::transmute(*vt.add(58));
                        let sz = D2D1SizeU { width: pw, height: ph };
                        rsz(st.gfx.rt, &sz);
                    }
                }
            }
            0
        }
        WM_SETCURSOR => {
            let over = app().lock().unwrap().hover_id >= 0;
            SetCursor(LoadCursorW(0, if over { IDC_HAND } else { IDC_ARROW }));
            1
        }
        WM_KEYDOWN => {
            if wp == VK_ESCAPE {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let s = get_dpi(hwnd) / 96.0;
            let mx = loword(lp) as f32 / s;
            let my = hiword(lp) as f32 / s;
            let hid = app().lock().unwrap().hits.iter().find(|z| pt_in_f(z.rect, mx, my)).map(|z| z.id).unwrap_or(-1);
            if hid >= 0 {
                app().lock().unwrap().pressed_id = hid;
                SetCapture(hwnd);
                InvalidateRect(hwnd, null(), 0);
            } else if my < 42.0 {
                let mut pt = POINT::default();
                let mut rc = RECT::default();
                GetCursorPos(&mut pt);
                GetWindowRect(hwnd, &mut rc);
                let mut st = app().lock().unwrap();
                st.dragging = true;
                st.drag_cur = pt;
                st.drag_rect = rc;
                SetCapture(hwnd);
            }
            0
        }
        WM_MOUSEMOVE => {
            let s = get_dpi(hwnd) / 96.0;
            let mx = loword(lp) as f32 / s;
            let my = hiword(lp) as f32 / s;
            let mut repaint = false;
            {
                let mut st = app().lock().unwrap();
                if st.dragging {
                    let mut pt = POINT::default();
                    GetCursorPos(&mut pt);
                    let nx = st.drag_rect.left + (pt.x - st.drag_cur.x);
                    let ny = st.drag_rect.top + (pt.y - st.drag_cur.y);
                    SetWindowPos(hwnd, 0, nx, ny, 0, 0, SWP_NOZORDER | SWP_SHOWWINDOW | 1);
                } else {
                    let hid = st.hits.iter().find(|z| pt_in_f(z.rect, mx, my)).map(|z| z.id).unwrap_or(-1);
                    if st.hover_id != hid {
                        st.hover_id = hid;
                        repaint = true;
                    }
                    let mut tme = TRACKMOUSEEVENT {
                        cb_size: std::mem::size_of::<TRACKMOUSEEVENT>() as DWORD,
                        dw_flags: TME_LEAVE,
                        hwnd_track: hwnd,
                        dw_hover_time: 0,
                    };
                    TrackMouseEvent(&mut tme);
                }
            }
            if repaint {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_MOUSELEAVE => {
            let mut st = app().lock().unwrap();
            st.hover_id = -1;
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_APP_REFRESH => {
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_APP_RELAUNCH => {
            DestroyWindow(hwnd);
            0
        }
        WM_LBUTTONUP => {
            let (was_drag, pid) = {
                let mut st = app().lock().unwrap();
                let d = st.dragging;
                let p = st.pressed_id;
                st.dragging = false;
                st.pressed_id = -1;
                (d, p)
            };
            ReleaseCapture();
            if was_drag {
                return 0;
            }
            let s = get_dpi(hwnd) / 96.0;
            let mx = loword(lp) as f32 / s;
            let my = hiword(lp) as f32 / s;
            let hid = app().lock().unwrap().hits.iter().find(|z| pt_in_f(z.rect, mx, my)).map(|z| z.id).unwrap_or(-1);
            InvalidateRect(hwnd, null(), 0);
            if pid >= 0 && hid == pid {
                handle_click(hid);
            }
            0
        }
        WM_DESTROY => {
            {
                let mut st = app().lock().unwrap();
                com_release(st.gfx.rt);
                st.gfx.rt = null_mut();
                com_release(st.gfx.round_stroke);
                st.gfx.round_stroke = null_mut();
                com_release(st.gfx.fmt_title);
                com_release(st.gfx.fmt_label);
                com_release(st.gfx.fmt_val);
                com_release(st.gfx.fmt_val_center);
                com_release(st.gfx.fmt_btn);
                com_release(st.gfx.fmt_btn_semi);
                com_release(st.gfx.fmt_small);
                com_release(st.gfx.dwrite_factory);
                com_release(st.gfx.d2d_factory);
                st.gfx = D2DRes::default();
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Some(pos) = args.iter().position(|a| a == "--extract") {
        if let Some(dir_s) = args.get(pos + 1) {
            let _ = extract_embedded_bundle(Path::new(dir_s), true);
            return;
        }
    }
    let base_dir = resolve_install_dir();
    clean_stale_exes(&base_dir);
    if let Some(pos) = args.iter().position(|a| a == "--apply-draft-and-restart") {
        if let (Some(pending_s), Some(draft_s)) = (args.get(pos + 1), args.get(pos + 2)) {
            apply_draft_and_restart(&base_dir, Path::new(pending_s), Path::new(draft_s));
        }
        return;
    }
    let auto_update_gui = args.iter().any(|a| a == "--update-gui");
    let no_auto_update = args.iter().any(|a| a == "--no-auto-update");
    let wait_restart = args.iter().any(|a| a == "--wait-restart");
    let installed_banner = args.iter().any(|a| a == "--installed");
    let updated_banner = args
        .iter()
        .position(|a| a == "--updated")
        .and_then(|i| args.get(i + 1))
        .cloned();
    if args.iter().any(|a| a == "--launch") {
        if !no_auto_update {
            if let Ok(Some(_tag)) = fetch_and_apply_latest_exe(&base_dir) {
                let new_exe = base_dir.join("Captify.exe");
                if Command::new(&new_exe)
                    .args(["--launch", "--no-auto-update"])
                    .spawn()
                    .is_ok()
                {
                    return;
                }
            }
        }
        let _ = launch_capcut(&base_dir);
        return;
    }
    if args.iter().any(|a| a == "--install") {
        let _ = install_to_shortcut(&base_dir);
        return;
    }
    if args.iter().any(|a| a == "--uninstall") {
        let _ = uninstall_from_shortcut(&base_dir);
        return;
    }
    if args.iter().any(|a| a == "--repair") {
        let _ = run_repair(&base_dir);
        return;
    }
    if args.iter().any(|a| a == "--update") {
        let _ = run_update(&base_dir);
        return;
    }

    if is_shortcut_installed(&base_dir) && (!plugin_dll_path(&base_dir).is_file() || no_auto_update) {
        let _ = extract_embedded_bundle(&base_dir, false);
    }
    if wait_restart {
        std::thread::sleep(std::time::Duration::from_millis(500));
    }

    unsafe {
        let app_id_w = to_wide("Captify.Launcher");
        SetCurrentProcessExplicitAppUserModelID(app_id_w.as_ptr());
        SetProcessDPIAware();
        let cls_w = to_wide("CaptifyInstallerCls");
        let mtx_w = to_wide("Local\\CaptifyInstallerSingleInstance");
        let mut mtx: HANDLE = 0;
        let max_tries = if wait_restart { 25 } else { 1 };
        for attempt in 0..max_tries {
            mtx = CreateMutexW(null(), 1, mtx_w.as_ptr());
            if mtx != 0 && GetLastError() == ERROR_ALREADY_EXISTS {
                CloseHandle(mtx);
                mtx = 0;
                if attempt + 1 < max_tries {
                    std::thread::sleep(std::time::Duration::from_millis(100));
                    continue;
                }
                let existing = FindWindowW(cls_w.as_ptr(), null());
                if existing != 0 {
                    ShowWindow(existing, SW_RESTORE);
                    SetForegroundWindow(existing);
                }
                return;
            }
            break;
        }

        let hinst = GetModuleHandleW(null());
        let big_cx = GetSystemMetrics(SM_CXICON).max(32);
        let big_cy = GetSystemMetrics(SM_CYICON).max(32);
        let sm_cx = GetSystemMetrics(SM_CXSMICON).max(16);
        let sm_cy = GetSystemMetrics(SM_CYSMICON).max(16);
        let mut hicon_big = LoadImageW(hinst, 1 as *const u16, IMAGE_ICON, big_cx, big_cy, 0);
        if hicon_big == 0 {
            hicon_big = LoadIconW(hinst, 1 as *const u16);
        }
        let mut hicon_sm = LoadImageW(hinst, 1 as *const u16, IMAGE_ICON, sm_cx, sm_cy, 0);
        if hicon_sm == 0 {
            hicon_sm = hicon_big;
        }
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as UINT,
            style: 0,
            lpfn_wnd_proc: wnd_proc,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: hicon_big,
            h_cursor: LoadCursorW(0, IDC_ARROW),
            hbr_background: 0,
            lpsz_menu_name: null(),
            lpsz_class_name: cls_w.as_ptr(),
            h_icon_sm: hicon_sm,
        };
        RegisterClassExW(&wc);

        let title = to_wide("Captify");
        let hwnd = CreateWindowExW(
            0,
            cls_w.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            100,
            100,
            WIN_W as i32,
            WIN_H as i32,
            0,
            0,
            hinst,
            null_mut(),
        );
        if hicon_big != 0 {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG, hicon_big);
        }
        if hicon_sm != 0 {
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL, hicon_sm);
        }

        let s = get_dpi(hwnd) / 96.0;
        let ww = (WIN_W * s).round() as i32;
        let wh = (WIN_H * s).round() as i32;
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let px = ((sw - ww) / 2).max(16);
        let py = ((sh - wh) / 2).max(16);

        let mut st = AppState {
            base_dir: base_dir.clone(),
            hwnd,
            dragging: false,
            drag_cur: POINT::default(),
            drag_rect: RECT::default(),
            hover_id: -1,
            pressed_id: -1,
            hits: Vec::new(),
            capcut_ver: None,
            dll_ok: false,
            dll_synced: false,
            installed: false,
            theme_count: 0,
            status_msg: updated_banner
                .as_ref()
                .map(|t| format!("Updated to {}.", t))
                .or_else(|| {
                    if installed_banner {
                        Some("Installed.".into())
                    } else {
                        None
                    }
                })
                .unwrap_or_default(),
            status_ok: if updated_banner.is_some() || installed_banner { 1 } else { 0 },
            gfx: D2DRes::default(),
        };
        refresh_status(&mut st);
        let _ = STATE.set(Mutex::new(st));

        let corner: DWORD = 2;
        DwmSetWindowAttribute(hwnd, 33, &corner as *const DWORD as *const c_void, 4);
        SetWindowPos(hwnd, 0, px, py, ww, wh, SWP_NOZORDER | SWP_SHOWWINDOW);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        InvalidateRect(hwnd, null(), 0);

        if auto_update_gui {
            handle_click(12);
        } else if !no_auto_update {
            start_update_worker(hwnd, base_dir, true);
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if mtx != 0 {
            CloseHandle(mtx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uninstall_and_folder_pick_helpers() {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = env::temp_dir().join(format!("captify_uninst_test_{}", ts));

        let norm = root.join("norm_captify");
        for sub in ["themes", "plugins", "overrides", "runtime", "backups", "caption_templates"] {
            fs::create_dir_all(norm.join(sub)).unwrap();
            fs::write(norm.join(sub).join("x.txt"), "1").unwrap();
        }
        fs::write(norm.join("config.json"), "{}").unwrap();
        fs::write(norm.join("Captify.exe"), "bin").unwrap();
        fs::write(norm.join("Captify.old.exe"), "old").unwrap();
        assert!(!remove_install_dir(&norm, false));
        assert!(norm.join("themes").join("x.txt").is_file());
        assert!(norm.join("plugins").join("x.txt").is_file());
        assert!(norm.join("caption_templates").join("x.txt").is_file());
        assert!(norm.join("config.json").is_file());
        assert!(!norm.join("runtime").exists());
        assert!(!norm.join("overrides").exists());
        assert!(!norm.join("backups").exists());
        assert!(!norm.join("Captify.exe").exists());
        assert!(!norm.join("Captify.old.exe").exists());

        let shared = root.join("shared_dir");
        fs::create_dir_all(shared.join("themes")).unwrap();
        fs::create_dir_all(shared.join("runtime")).unwrap();
        fs::write(shared.join("themes").join("a.css"), "").unwrap();
        fs::write(shared.join("runtime").join("r.txt"), "").unwrap();
        fs::write(shared.join("config.json"), "{}").unwrap();
        fs::write(shared.join("Captify.exe"), "bin").unwrap();
        fs::write(shared.join("keep.txt"), "user").unwrap();
        assert!(!remove_install_dir(&shared, false));
        assert!(shared.join("keep.txt").is_file());
        assert!(shared.join("themes").join("a.css").is_file());
        assert!(shared.join("config.json").is_file());
        assert!(!shared.join("runtime").exists());
        assert!(!shared.join("Captify.exe").exists());

        let dev = root.join("dev_repo");
        fs::create_dir_all(dev.join("source")).unwrap();
        fs::create_dir_all(dev.join("themes")).unwrap();
        fs::create_dir_all(dev.join("runtime")).unwrap();
        fs::write(dev.join("source").join("Cargo.toml"), "").unwrap();
        fs::write(dev.join("themes").join("a.css"), "").unwrap();
        fs::write(dev.join("runtime").join("x.txt"), "").unwrap();
        fs::write(dev.join("config.json"), "{}").unwrap();
        assert!(!remove_install_dir(&dev, false));
        assert!(dev.join("source").join("Cargo.toml").is_file());
        assert!(dev.join("themes").join("a.css").is_file());
        assert!(dev.join("config.json").is_file());
        assert!(!dev.join("runtime").exists());

        let mig = root.join("mig_dir");
        fs::create_dir_all(&mig).unwrap();
        fs::write(
            mig.join("config.json"),
            r#"{"active_theme":"nord_frost","enabled_plugins":{"compoundclipexporter":false}}"#,
        )
        .unwrap();
        assert!(ensure_config_file(&mig));
        let mig_cfg: MinimalCfg =
            serde_json::from_str(&fs::read_to_string(mig.join("config.json")).unwrap()).unwrap();
        assert_eq!(mig_cfg.active_theme, "nord_frost");
        assert_eq!(mig_cfg.enabled_plugins.get("p4f"), Some(&false));
        assert!(!mig_cfg.enabled_plugins.contains_key("compoundclipexporter"));

        let empty_dir = root.join("empty_pick");
        fs::create_dir_all(&empty_dir).unwrap();
        assert_eq!(normalize_picked_install_dir(&empty_dir), empty_dir);

        let named_dir = root.join("MyCaptify");
        fs::create_dir_all(&named_dir).unwrap();
        fs::write(named_dir.join("other.txt"), "x").unwrap();
        assert_eq!(normalize_picked_install_dir(&named_dir), named_dir);

        let nonempty_dir = root.join("Apps");
        fs::create_dir_all(&nonempty_dir).unwrap();
        fs::write(nonempty_dir.join("other.txt"), "x").unwrap();
        assert_eq!(normalize_picked_install_dir(&nonempty_dir), nonempty_dir.join("Captify"));

        let _ = fs::remove_dir_all(&root);
    }
}
