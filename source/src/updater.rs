use serde_json::Value;
use std::ffi::{c_void, OsStr};
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

pub const GITHUB_REPO: &str = "zlopiq/captify";
pub const CAPTIFY_VERSION: &str = "1.2.10";

type HInternet = *mut c_void;

#[link(name = "winhttp")]
extern "system" {
    fn WinHttpOpen(
        agent: *const u16,
        access_type: u32,
        proxy: *const u16,
        proxy_bypass: *const u16,
        flags: u32,
    ) -> HInternet;
    fn WinHttpConnect(
        session: HInternet,
        server: *const u16,
        port: u16,
        reserved: u32,
    ) -> HInternet;
    fn WinHttpOpenRequest(
        connect: HInternet,
        verb: *const u16,
        object_name: *const u16,
        version: *const u16,
        referrer: *const u16,
        accept_types: *const *const u16,
        flags: u32,
    ) -> HInternet;
    fn WinHttpSetTimeouts(
        handle: HInternet,
        resolve: i32,
        connect: i32,
        send: i32,
        receive: i32,
    ) -> i32;
    fn WinHttpSetOption(
        handle: HInternet,
        option: u32,
        buffer: *const c_void,
        buf_len: u32,
    ) -> i32;
    fn WinHttpSendRequest(
        request: HInternet,
        headers: *const u16,
        headers_len: u32,
        optional: *const c_void,
        optional_len: u32,
        total_len: u32,
        context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(request: HInternet, reserved: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(
        request: HInternet,
        info_level: u32,
        name: *const u16,
        buffer: *mut c_void,
        buf_len: *mut u32,
        index: *mut u32,
    ) -> i32;
    fn WinHttpQueryDataAvailable(request: HInternet, avail: *mut u32) -> i32;
    fn WinHttpReadData(
        request: HInternet,
        buffer: *mut c_void,
        to_read: u32,
        read: *mut u32,
    ) -> i32;
    fn WinHttpCloseHandle(handle: HInternet) -> i32;
}

const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
const WINHTTP_FLAG_REFRESH: u32 = 0x0000_0100;
const WINHTTP_OPTION_REDIRECT_POLICY: u32 = 88;
const WINHTTP_OPTION_REDIRECT_POLICY_NEVER: u32 = 0;
const WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS: u32 = 2;
const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
const WINHTTP_QUERY_LOCATION: u32 = 33;
const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;

#[derive(Clone, Debug)]
pub struct ReleaseInfo {
    pub tag: String,
    #[allow(dead_code)]
    pub exe_url: Option<String>,
}

fn to_w(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

pub fn ver_nums(s: &str) -> Vec<u32> {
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
    while out.len() > 1 && out.last() == Some(&0) {
        out.pop();
    }
    out
}

pub fn is_newer_version(latest_tag: &str, current: &str) -> bool {
    let a = ver_nums(latest_tag);
    let b = ver_nums(current);
    if a.is_empty() {
        return false;
    }
    let n = a.len().max(b.len());
    for i in 0..n {
        let av = a.get(i).copied().unwrap_or(0);
        let bv = b.get(i).copied().unwrap_or(0);
        if av != bv {
            return av > bv;
        }
    }
    false
}

fn parse_url(url: &str) -> Option<(bool, String, u16, String)> {
    let (https, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        return None;
    };
    let (host_port, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let (host, port) = match host_port.rsplit_once(':') {
        Some((h, p)) => match p.parse::<u16>() {
            Ok(num) => (h, num),
            Err(_) => (host_port, if https { 443 } else { 80 }),
        },
        None => (host_port, if https { 443 } else { 80 }),
    };
    if host.is_empty() {
        return None;
    }
    Some((https, host.to_string(), port, path.to_string()))
}

fn fetch_redirect_location(url: &str) -> Result<String, String> {
    let (https, host, port, path) = parse_url(url).ok_or("Invalid URL")?;
    unsafe {
        let agent = to_w(&format!("Captify/{}", CAPTIFY_VERSION));
        let session = WinHttpOpen(agent.as_ptr(), 0, null(), null(), 0);
        if session.is_null() {
            return Err("Could not open HTTP session".into());
        }
        WinHttpSetTimeouts(session, 3000, 3000, 4000, 4000);
        let host_w = to_w(&host);
        let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Err("Connection failed".into());
        }
        let verb = to_w("HEAD");
        let path_w = to_w(&path);
        let flags = WINHTTP_FLAG_REFRESH | if https { WINHTTP_FLAG_SECURE } else { 0 };
        let req = WinHttpOpenRequest(conn, verb.as_ptr(), path_w.as_ptr(), null(), null(), null(), flags);
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("Request open failed".into());
        }
        let no_redir = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        WinHttpSetOption(req, WINHTTP_OPTION_REDIRECT_POLICY, &no_redir as *const u32 as *const c_void, 4);
        let hdr_w = to_w("Cache-Control: no-cache\r\nPragma: no-cache\r\n");
        let ok = WinHttpSendRequest(req, hdr_w.as_ptr(), u32::MAX, null(), 0, 0, 0) != 0
            && WinHttpReceiveResponse(req, null_mut()) != 0;
        if !ok {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("Network request failed".into());
        }
        let mut status: u32 = 0;
        let mut slen: u32 = 4;
        let mut idx: u32 = 0;
        WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status as *mut u32 as *mut c_void,
            &mut slen,
            &mut idx,
        );
        if status != 301 && status != 302 && status != 303 && status != 307 && status != 308 {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err(format!("Unexpected HTTP {}", status));
        }
        let mut buf = [0u16; 1024];
        let mut blen: u32 = (buf.len() * 2) as u32;
        let mut lidx: u32 = 0;
        let got = WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_LOCATION,
            null(),
            buf.as_mut_ptr() as *mut c_void,
            &mut blen,
            &mut lidx,
        );
        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
        if got == 0 || blen == 0 {
            return Err("Missing Location header".into());
        }
        let u16_len = (blen as usize / 2).min(buf.len());
        let loc = String::from_utf16_lossy(&buf[..u16_len]).trim_end_matches('\0').trim().to_string();
        if loc.is_empty() {
            return Err("Empty Location header".into());
        }
        Ok(loc)
    }
}

pub fn http_get_bytes_with_timeout(
    url: &str,
    extra_headers: &str,
    max_bytes: usize,
    connect_ms: i32,
    recv_ms: i32,
) -> Result<Vec<u8>, String> {
    let (https, host, port, path) = parse_url(url).ok_or("Invalid URL")?;
    unsafe {
        let agent = to_w(&format!("Captify/{}", CAPTIFY_VERSION));
        let session = WinHttpOpen(agent.as_ptr(), 0, null(), null(), 0);
        if session.is_null() {
            return Err("Could not open HTTP session".into());
        }
        WinHttpSetTimeouts(session, connect_ms, connect_ms, connect_ms * 2, recv_ms);
        let host_w = to_w(&host);
        let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Err("Connection failed".into());
        }
        let verb = to_w("GET");
        let path_w = to_w(&path);
        let flags = WINHTTP_FLAG_REFRESH | if https { WINHTTP_FLAG_SECURE } else { 0 };
        let req = WinHttpOpenRequest(conn, verb.as_ptr(), path_w.as_ptr(), null(), null(), null(), flags);
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("Request open failed".into());
        }
        let redir = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        WinHttpSetOption(req, WINHTTP_OPTION_REDIRECT_POLICY, &redir as *const u32 as *const c_void, 4);

        let hdr_w;
        let (hdr_ptr, hdr_len) = if extra_headers.is_empty() {
            (null(), 0)
        } else {
            hdr_w = to_w(extra_headers);
            (hdr_w.as_ptr(), u32::MAX)
        };
        let sent = WinHttpSendRequest(req, hdr_ptr, hdr_len, null(), 0, 0, 0);
        let ok_recv = sent != 0 && WinHttpReceiveResponse(req, null_mut()) != 0;
        if !ok_recv {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("Network request failed".into());
        }
        let mut status: u32 = 0;
        let mut slen: u32 = 4;
        let mut idx: u32 = 0;
        WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status as *mut u32 as *mut c_void,
            &mut slen,
            &mut idx,
        );
        if !(200..300).contains(&status) {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err(format!("HTTP {}", status));
        }
        let mut body = Vec::new();
        let mut buf = [0u8; 16384];
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                break;
            }
            let want = (avail as usize).min(buf.len()) as u32;
            let mut got: u32 = 0;
            if WinHttpReadData(req, buf.as_mut_ptr() as *mut c_void, want, &mut got) == 0 || got == 0 {
                break;
            }
            if body.len() + got as usize > max_bytes {
                WinHttpCloseHandle(req);
                WinHttpCloseHandle(conn);
                WinHttpCloseHandle(session);
                return Err("Response too large".into());
            }
            body.extend_from_slice(&buf[..got as usize]);
        }
        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
        Ok(body)
    }
}

fn fetch_latest_tag_from_atom() -> Option<String> {
    let url = format!(
        "https://github.com/{}/releases.atom?t={}",
        GITHUB_REPO,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    );
    let data = http_get_bytes_with_timeout(&url, "Cache-Control: no-cache\r\n", 256 * 1024, 3000, 4000).ok()?;
    let txt = std::str::from_utf8(&data).ok()?;
    let entry_pos = txt.find("<entry>")?;
    let entry = &txt[entry_pos..];
    let t1 = entry.find("<title>")? + 7;
    let t2 = entry[t1..].find("</title>")? + t1;
    let tag = entry[t1..t2].trim();
    if tag.is_empty() {
        return None;
    }
    Some(tag.to_string())
}

pub fn fetch_latest_release() -> Result<ReleaseInfo, String> {
    let bust = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let redir_url = format!("https://github.com/{}/releases/latest?t={}", GITHUB_REPO, bust);
    if let Ok(loc) = fetch_redirect_location(&redir_url) {
        if let Some(pos) = loc.rfind("/tag/") {
            let tag = loc[pos + 5..]
                .split(['?', '#'])
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            if !tag.is_empty() {
                let exe_url = format!(
                    "https://github.com/{}/releases/download/{}/Captify.exe",
                    GITHUB_REPO, tag
                );
                return Ok(ReleaseInfo {
                    tag,
                    exe_url: Some(exe_url),
                });
            }
        }
    }

    if let Some(tag) = fetch_latest_tag_from_atom() {
        let exe_url = format!(
            "https://github.com/{}/releases/download/{}/Captify.exe",
            GITHUB_REPO, tag
        );
        return Ok(ReleaseInfo {
            tag,
            exe_url: Some(exe_url),
        });
    }

    let url = format!("https://api.github.com/repos/{}/releases/latest", GITHUB_REPO);
    let data = http_get_bytes_with_timeout(
        &url,
        "Accept: application/vnd.github+json\r\n",
        2 * 1024 * 1024,
        3000,
        4000,
    )?;
    let val: Value = serde_json::from_slice(&data).map_err(|_| "Invalid release JSON")?;
    let tag = val
        .get("tag_name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or("Missing tag_name")?;
    let mut exe_url = None;
    if let Some(assets) = val.get("assets").and_then(|v| v.as_array()) {
        for a in assets {
            let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
            if name.eq_ignore_ascii_case("Captify.exe") {
                if let Some(u) = a.get("browser_download_url").and_then(|v| v.as_str()) {
                    exe_url = Some(u.to_string());
                    break;
                }
            }
        }
    }
    Ok(ReleaseInfo { tag, exe_url })
}

#[allow(dead_code)]
pub fn download_exe(url: &str, dest: &Path) -> Result<(), String> {
    let data = http_get_bytes_with_timeout(url, "", 64 * 1024 * 1024, 8000, 60000)?;
    if data.len() < 100_000 || &data[0..2] != b"MZ" {
        return Err("Downloaded file is not a valid Windows executable".into());
    }
    if let Some(par) = dest.parent() {
        let _ = fs::create_dir_all(par);
    }
    fs::write(dest, data).map_err(|e| format!("Write failed: {}", e))?;
    Ok(())
}
