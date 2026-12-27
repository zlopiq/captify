use flate2::read::ZlibDecoder;
use std::collections::HashSet;
use std::env;
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const SHA_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub struct CceExportArgs {
    pub project_dir: PathBuf,
    pub project_name: String,
    pub clip_path: Option<PathBuf>,
    pub out_dir: PathBuf,
    pub fps: u32,
    pub res: String,
    pub bitrate: String,
    pub custom_title: String,
    pub format: String,
    pub codec: String,
    pub colorspace: String,
    pub export_video: bool,
    pub export_audio: bool,
    pub audio_format: String,
    pub export_gif: bool,
    pub gif_res: String,
    pub open_explorer: bool,
}

fn sha256_bytes(msg: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut buf = Vec::with_capacity(((msg.len() + 9 + 63) / 64) * 64);
    buf.extend_from_slice(msg);
    buf.push(0x80);
    while buf.len() % 64 != 56 {
        buf.push(0);
    }
    let bit_len = (msg.len() as u64) * 8;
    buf.extend_from_slice(&bit_len.to_be_bytes());
    for blk in buf.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([blk[i * 4], blk[i * 4 + 1], blk[i * 4 + 2], blk[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hv) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hv.wrapping_add(s1).wrapping_add(ch).wrapping_add(SHA_K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hv = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hv);
    }
    let mut out = [0u8; 32];
    for i in 0..8 {
        out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes());
    }
    out
}

fn derive_xor_params(ck: &[u8; 16]) -> (u32, u32, u8) {
    let seed_v = [
        u32::from_le_bytes([ck[0], ck[1], ck[2], ck[3]]),
        u32::from_le_bytes([ck[4], ck[5], ck[6], ck[7]]),
        u32::from_le_bytes([ck[8], ck[9], ck[10], ck[11]]),
        u32::from_le_bytes([ck[12], ck[13], ck[14], ck[15]]),
    ];
    let n_v: usize = 4;
    let s_v: usize = 4;
    let t_v: usize = (n_v - 1) / 2;
    let p_v: usize = (n_v - t_v) / 2;
    let q_v: usize = p_v + t_v;
    let m_v: usize = (s_v + 1).max(n_v);
    let mut st = [0x8b8b8b8bu32; 4];
    for k_i in 0..m_v {
        let xv = st[k_i % n_v] ^ st[(k_i + p_v) % n_v] ^ st[(k_i + n_v - 1) % n_v];
        let r1 = 1664525u32.wrapping_mul(xv ^ (xv >> 27));
        let add_v = if k_i == 0 {
            s_v as u32
        } else if k_i <= s_v {
            seed_v[k_i - 1].wrapping_add((k_i % n_v) as u32)
        } else {
            (k_i % n_v) as u32
        };
        let r2 = r1.wrapping_add(add_v);
        st[(k_i + p_v) % n_v] = st[(k_i + p_v) % n_v].wrapping_add(r1);
        st[(k_i + q_v) % n_v] = st[(k_i + q_v) % n_v].wrapping_add(r2);
        st[k_i % n_v] = r2;
    }
    for k_i in m_v..(m_v + n_v) {
        let xv = st[k_i % n_v]
            .wrapping_add(st[(k_i + p_v) % n_v])
            .wrapping_add(st[(k_i + n_v - 1) % n_v]);
        let r3 = 1566083941u32.wrapping_mul(xv ^ (xv >> 27));
        let r4 = r3.wrapping_sub((k_i % n_v) as u32);
        st[(k_i + p_v) % n_v] ^= r3;
        st[(k_i + q_v) % n_v] ^= r4;
        st[k_i % n_v] = r4;
    }
    let seq_lo = ((st[1] as u64) << 32) | (st[0] as u64);
    let init_st = ((st[3] as u64) << 32) | (st[2] as u64);
    let inc_v = (seq_lo << 1) | 1;
    let mult_v: u64 = 0x5851f42d4c957f2d;
    let mut cur_st = init_st.wrapping_add(inc_v).wrapping_mul(mult_v).wrapping_add(inc_v);
    let mut pcg_next = || -> u32 {
        let old = cur_st;
        cur_st = old.wrapping_mul(mult_v).wrapping_add(inc_v);
        let xsh = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xsh.rotate_right(rot)
    };
    let mut pcg_bound = |bnd: u32| -> u32 {
        let thr = bnd.wrapping_neg() % bnd;
        loop {
            let rv = pcg_next();
            if rv >= thr {
                return rv % bnd;
            }
        }
    };
    let step_out = pcg_bound(0xffc00) + 0x400;
    let len_out = pcg_bound(step_out - 0x98) + 0x64;
    let key_out = (pcg_bound(0xee) + 0x10) as u8;
    (step_out, len_out, key_out)
}

fn collect_bson_keys(buf: &[u8], off: usize, out: &mut Vec<[u8; 16]>) {
    if off + 4 > buf.len() {
        return;
    }
    let doc_len = i32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]);
    if doc_len < 5 {
        return;
    }
    let end_p = (off + doc_len as usize - 1).min(buf.len());
    let mut pos = off + 4;
    while pos < end_p {
        let etype = buf[pos];
        pos += 1;
        if etype == 0 {
            break;
        }
        let mut z = pos;
        while z < end_p && buf[z] != 0 {
            z += 1;
        }
        if z >= end_p {
            break;
        }
        let k_nm = &buf[pos..z];
        pos = z + 1;
        match etype {
            0x02 => {
                if pos + 4 > end_p { break; }
                let slen = i32::from_le_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]]);
                if slen < 1 { break; }
                pos += 4 + slen as usize;
            }
            0x03 | 0x04 => {
                if pos + 4 > end_p { break; }
                let sub_len = i32::from_le_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]]);
                if sub_len < 5 { break; }
                collect_bson_keys(buf, pos, out);
                pos += sub_len as usize;
            }
            0x05 => {
                if pos + 5 > end_p { break; }
                let blen = i32::from_le_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]]);
                if blen < 0 { break; }
                let b_start = pos + 5;
                let b_end = b_start + blen as usize;
                if b_end > end_p { break; }
                if k_nm == b"cipher_key" && blen >= 16 {
                    let mut arr = [0u8; 16];
                    arr.copy_from_slice(&buf[b_start..b_start + 16]);
                    out.push(arr);
                }
                pos = b_end;
            }
            0x08 => pos += 1,
            0x10 => pos += 4,
            0x12 | 0x01 | 0x09 | 0x11 => pos += 8,
            0x0A => {}
            _ => break,
        }
    }
}

fn read_keystore_keys(ks_path: &Path) -> Vec<[u8; 16]> {
    let mut out = Vec::new();
    let Ok(raw) = fs::read(ks_path) else {
        return out;
    };
    if raw.len() < 8 {
        return out;
    }
    let mut dec = ZlibDecoder::new(&raw[4..]);
    let mut dec_buf = Vec::new();
    if dec.read_to_end(&mut dec_buf).is_err() {
        return out;
    }
    collect_bson_keys(&dec_buf, 0, &mut out);
    out
}

fn get_env_path(key: &str, suffix: &str) -> Option<PathBuf> {
    env::var_os(key).map(|v| PathBuf::from(v).join(suffix))
}

fn get_capcut_draft_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut add_dir = |p: PathBuf| {
        if p.is_dir() {
            let k = p.to_string_lossy().to_lowercase();
            if seen.insert(k) {
                out.push(p);
            }
        }
    };
    if let Some(cfg_p) = get_env_path("LOCALAPPDATA", r"CapCut\User Data\Config\globalSetting") {
        if let Ok(txt) = fs::read_to_string(&cfg_p) {
            for ln in txt.lines() {
                if let Some(rest) = ln.trim().strip_prefix("currentCustomDraftPath=") {
                    let clean = rest.trim().replace("\\\\", "\\");
                    if !clean.is_empty() {
                        add_dir(PathBuf::from(clean));
                    }
                }
            }
        }
    }
    add_dir(PathBuf::from(r"E:\Capcut\Projects\CapCut Drafts"));
    if let Some(def_d) = get_env_path("LOCALAPPDATA", r"CapCut\User Data\Projects\com.lveditor.draft") {
        add_dir(def_d);
    }
    out
}

fn find_candidate_keystores(fl_pth: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut add_ks = |p: PathBuf| {
        if p.is_file() {
            let k = p.to_string_lossy().to_lowercase();
            if seen.insert(k) {
                out.push(p);
            }
        }
    };
    let abs_p = fs::canonicalize(fl_pth).unwrap_or_else(|_| fl_pth.to_path_buf());
    let mut cur = abs_p.parent();
    for _ in 0..5 {
        if let Some(d) = cur {
            add_ks(d.join("crypto_key_store.dat"));
            cur = d.parent();
        } else {
            break;
        }
    }
    for d_root in get_capcut_draft_dirs() {
        if let Ok(rd) = fs::read_dir(&d_root) {
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_dir() {
                    add_ks(p.join("crypto_key_store.dat"));
                }
            }
        }
    }
    if let Some(usr_d) = get_env_path("LOCALAPPDATA", r"CapCut\User Data\crypto_key_store.dat") {
        add_ks(usr_d);
    }
    out
}

enum CryptMode {
    Plain,
    Periodic(u32, u32, u8),
}

fn contains_bytes(hay: &[u8], ndl: &[u8]) -> bool {
    hay.windows(ndl.len()).any(|w| w == ndl)
}

fn resolve_clip_crypt_params(fl_pth: &Path) -> io::Result<Option<CryptMode>> {
    let mut f = File::open(fl_pth)?;
    let sz_f = f.metadata()?.len();
    let mut ftr = [0u8; 68];
    let has_ftr = if sz_f > 68 {
        f.seek(SeekFrom::Start(sz_f - 68))?;
        f.read_exact(&mut ftr)?;
        contains_bytes(&ftr, b"bdve")
            && contains_bytes(&ftr, b"crpt")
            && ftr.ends_with(b"size\x00\x00\x00\x44")
    } else {
        false
    };
    if !has_ftr {
        return Ok(Some(CryptMode::Plain));
    }
    let tgt_sha = &ftr[24..56];
    for ks_p in find_candidate_keystores(fl_pth) {
        for ck in read_keystore_keys(&ks_p) {
            let (s_v, l_v, k_v) = derive_xor_params(&ck);
            let mut msg = [0u8; 9];
            msg[0..4].copy_from_slice(&s_v.to_be_bytes());
            msg[4..8].copy_from_slice(&l_v.to_be_bytes());
            msg[8] = k_v;
            if sha256_bytes(&msg).as_slice() == tgt_sha {
                return Ok(Some(CryptMode::Periodic(s_v, l_v, k_v)));
            }
        }
    }
    Ok(None)
}

fn xor_decrypt_native(in_fl: &Path, out_fl: &Path, step_v: u32, len_v: u32, key_v: u8) -> io::Result<()> {
    let mut f_in = BufReader::with_capacity(2 * 1024 * 1024, File::open(in_fl)?);
    let rem_tot = f_in.get_ref().metadata()?.len().saturating_sub(68);
    let mut f_out = BufWriter::with_capacity(2 * 1024 * 1024, File::create(out_fl)?);
    let mut buf = vec![0u8; 2 * 1024 * 1024];
    let step64 = step_v as u64;
    let len64 = len_v as u64;
    let mut cur_off: u64 = 0;
    while cur_off < rem_tot {
        let want = ((rem_tot - cur_off) as usize).min(buf.len());
        let n_rd = f_in.read(&mut buf[..want])?;
        if n_rd == 0 {
            break;
        }
        let slice = &mut buf[..n_rd];
        let mut p_idx = 0usize;
        while p_idx < n_rd {
            let f_pos = cur_off + p_idx as u64;
            let pos_in_step = f_pos % step64;
            if pos_in_step < len64 {
                let sp = ((len64 - pos_in_step) as usize).min(n_rd - p_idx);
                for b in &mut slice[p_idx..p_idx + sp] {
                    *b ^= key_v;
                }
                p_idx += sp;
            } else {
                p_idx += ((step64 - pos_in_step) as usize).min(n_rd - p_idx);
            }
        }
        f_out.write_all(slice)?;
        cur_off += n_rd as u64;
    }
    f_out.flush()?;
    Ok(())
}

fn parse_ver_nums(s: &str) -> Vec<u32> {
    let mut nums = Vec::new();
    let mut cur = 0u32;
    let mut in_n = false;
    for b in s.bytes() {
        if b.is_ascii_digit() {
            cur = cur.saturating_mul(10).saturating_add((b - b'0') as u32);
            in_n = true;
        } else if in_n {
            nums.push(cur);
            cur = 0;
            in_n = false;
        }
    }
    if in_n {
        nums.push(cur);
    }
    nums
}

fn find_capcut_ff_exe() -> Option<PathBuf> {
    let mut cands: Vec<(Vec<u32>, PathBuf)> = Vec::new();
    let mut roots = Vec::new();
    if let Some(p) = get_env_path("LOCALAPPDATA", r"CapCut\Apps") {
        roots.push(p);
    }
    if let Some(p) = get_env_path("PROGRAMFILES", "CapCut") {
        roots.push(p);
    }
    for root in roots {
        if let Ok(rd) = fs::read_dir(&root) {
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_dir() {
                    let ff = p.join("ffmpeg.exe");
                    if ff.is_file() {
                        let nm = ent.file_name().to_string_lossy().into_owned();
                        cands.push((parse_ver_nums(&nm), ff));
                    }
                }
            }
        }
        let top = root.join("ffmpeg.exe");
        if top.is_file() {
            cands.push((vec![0], top));
        }
    }
    cands.sort_by(|a, b| b.0.cmp(&a.0));
    cands.into_iter().next().map(|x| x.1)
}

fn walk_find_exes(dir: &Path, max_depth: usize, out: &mut Vec<PathBuf>) {
    if max_depth == 0 || !dir.is_dir() {
        return;
    }
    if let Ok(rd) = fs::read_dir(dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.is_file() {
                if p.file_name().and_then(|n| n.to_str()).map(|n| n.eq_ignore_ascii_case("ffmpeg.exe")).unwrap_or(false) {
                    out.push(p);
                }
            } else if p.is_dir() {
                walk_find_exes(&p, max_depth - 1, out);
            }
        }
    }
}

fn find_all_std_ffs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut add_ff = |p: PathBuf| {
        if p.is_file() {
            let k = p.to_string_lossy().to_lowercase();
            if seen.insert(k) {
                out.push(p);
            }
        }
    };
    if let Some(py_root) = get_env_path("LOCALAPPDATA", r"Programs\Python") {
        if let Ok(rd) = fs::read_dir(&py_root) {
            for ent in rd.flatten() {
                let bin_d = ent.path().join(r"Lib\site-packages\imageio_ffmpeg\binaries");
                if bin_d.is_dir() {
                    if let Ok(brd) = fs::read_dir(&bin_d) {
                        for bent in brd.flatten() {
                            let bp = bent.path();
                            if bp.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("exe")).unwrap_or(false) {
                                add_ff(bp);
                            }
                        }
                    }
                }
            }
        }
    }
    if let Some(cap_ff) = find_capcut_ff_exe() {
        add_ff(cap_ff);
    }
    if let Some(path_v) = env::var_os("PATH") {
        for dir in env::split_paths(&path_v) {
            add_ff(dir.join("ffmpeg.exe"));
        }
    }
    let mut c_ffs = Vec::new();
    walk_find_exes(Path::new(r"C:\ffmpeg"), 4, &mut c_ffs);
    for p in c_ffs {
        add_ff(p);
    }
    add_ff(PathBuf::from(r"C:\Program Files\ffmpeg\bin\ffmpeg.exe"));
    out
}

fn dec_raw_file(in_fl: &Path, out_fl: &Path) -> Result<bool, String> {
    let mode = resolve_clip_crypt_params(in_fl)
        .map_err(|e| format!("Read error on {}: {}", in_fl.display(), e))?;
    match mode {
        None => Err(format!("Could not find matching key in crypto_key_store.dat for {}", in_fl.display())),
        Some(CryptMode::Plain) => {
            fs::copy(in_fl, out_fl).map_err(|e| format!("Copy failed: {}", e))?;
            Ok(false)
        }
        Some(CryptMode::Periodic(s_v, l_v, k_v)) => {
            if xor_decrypt_native(in_fl, out_fl, s_v, l_v, k_v).is_ok()
                && out_fl.metadata().map(|m| m.len() > 1000).unwrap_or(false)
            {
                return Ok(true);
            }
            if let Some(ff_cap) = find_capcut_ff_exe() {
                let st = Command::new(&ff_cap)
                    .args([
                        "-decryptor_step",
                        &s_v.to_string(),
                        "-decryptor_length",
                        &l_v.to_string(),
                        "-decryptor_key",
                        &k_v.to_string(),
                        "-i",
                    ])
                    .arg(in_fl)
                    .args(["-c", "copy"])
                    .arg(out_fl)
                    .arg("-y")
                    .creation_flags(CREATE_NO_WINDOW)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
                if let Ok(s) = st {
                    if s.success() && out_fl.metadata().map(|m| m.len() > 1000).unwrap_or(false) {
                        return Ok(true);
                    }
                }
            }
            Err("Decryption failed".into())
        }
    }
}

struct ClipInfo {
    path: PathBuf,
    name: String,
    size: u64,
    mtime: u64,
}

fn file_mtime_secs(p: &Path) -> u64 {
    p.metadata()
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn scan_clips(p_dir: &Path) -> (Vec<ClipInfo>, Vec<ClipInfo>) {
    let mut vids = Vec::new();
    let mut auds = Vec::new();
    for sub in ["combination", "videoAlg"] {
        if let Ok(rd) = fs::read_dir(p_dir.join("Resources").join(sub)) {
            for ent in rd.flatten() {
                let fp = ent.path();
                if !fp.is_file() {
                    continue;
                }
                let sz = fp.metadata().map(|m| m.len()).unwrap_or(0);
                if sz <= 1000 {
                    continue;
                }
                let nm = ent.file_name().to_string_lossy().into_owned();
                let nl = nm.to_lowercase();
                let mt = file_mtime_secs(&fp);
                if nl.ends_with(".mp4") && !nl.ends_with(".alpha.mp4") {
                    vids.push(ClipInfo { path: fp, name: nm, size: sz, mtime: mt });
                } else if nl.ends_with(".aac") || nl.ends_with(".m4a") || nl.ends_with(".mp3") {
                    auds.push(ClipInfo { path: fp, name: nm, size: sz, mtime: mt });
                }
            }
        }
    }
    vids.sort_by(|a, b| (b.mtime, b.size).cmp(&(a.mtime, a.size)));
    auds.sort_by(|a, b| (b.mtime, b.size).cmp(&(a.mtime, a.size)));
    (vids, auds)
}

struct VideoMeta {
    w: u32,
    h: u32,
    fps: f64,
    br: u64,
    has_aud: bool,
}

fn parse_wxh(tok: &str) -> Option<(u32, u32)> {
    let t = tok.trim().trim_end_matches(',');
    let (a, b) = t.split_once('x')?;
    let w: u32 = a.parse().ok()?;
    let h: u32 = b.parse().ok()?;
    if (100..=16384).contains(&w) && (100..=16384).contains(&h) {
        Some((w, h))
    } else {
        None
    }
}

fn probe_video_meta(ff_bin: &Path, fl_pth: &Path) -> VideoMeta {
    let mut meta = VideoMeta { w: 1920, h: 1080, fps: 30.0, br: 10_000_000, has_aud: false };
    let Ok(out) = Command::new(ff_bin)
        .arg("-i")
        .arg(fl_pth)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return meta;
    };
    let txt = String::from_utf8_lossy(&out.stderr);
    let mut got_v_br = false;
    let mut fallback_br: Option<u64> = None;
    for ln in txt.lines() {
        if ln.contains("Stream ") && ln.contains("Audio:") {
            meta.has_aud = true;
        }
        if ln.contains("bitrate:") && ln.contains("kb/s") {
            let parts: Vec<&str> = ln.split_whitespace().collect();
            for i in 1..parts.len() {
                if parts[i].starts_with("kb/s") {
                    if let Ok(v) = parts[i - 1].parse::<u64>() {
                        fallback_br = Some(v * 1000);
                    }
                }
            }
        }
        if ln.contains("Stream ") && ln.contains("Video:") {
            for seg in ln.split(',') {
                let s = seg.trim();
                let first_tok = s.split_whitespace().next().unwrap_or("");
                if let Some((w, h)) = parse_wxh(first_tok) {
                    meta.w = w;
                    meta.h = h;
                }
                if let Some(num_s) = s.strip_suffix("fps") {
                    if let Ok(f) = num_s.trim().parse::<f64>() {
                        if f > 0.0 {
                            meta.fps = f;
                        }
                    }
                }
                if let Some(num_s) = s.strip_suffix("kb/s") {
                    if let Ok(kb) = num_s.trim().parse::<u64>() {
                        if kb > 0 {
                            meta.br = kb * 1000;
                            got_v_br = true;
                        }
                    }
                }
            }
        }
    }
    if !got_v_br {
        if let Some(fb) = fallback_br {
            meta.br = fb;
        }
    }
    meta
}

fn pick_matching_audio<'a>(video_name: &str, audios: &'a [ClipInfo]) -> Option<&'a ClipInfo> {
    if audios.is_empty() {
        return None;
    }
    let v_low = video_name.to_lowercase();
    if let Some((pref, _)) = v_low.split_once("_video") {
        for a in audios {
            if a.name.to_lowercase().starts_with(pref) {
                return Some(a);
            }
        }
    }
    Some(&audios[0])
}

fn build_scale_filter(target_res: &str, w_in: u32, h_in: u32) -> Option<String> {
    let t = target_res.trim().to_lowercase();
    if t.is_empty() || t == "original" || t == "orig" || t == "same" {
        return None;
    }
    let dims = match t.as_str() {
        "480p" => Some((854u32, 480u32)),
        "720p" => Some((1280u32, 720u32)),
        "1080p" => Some((1920, 1080)),
        "1440p" | "2k" => Some((2560, 1440)),
        "2160p" | "4k" => Some((3840, 2160)),
        "4320p" | "8k" => Some((7680, 4320)),
        _ => {
            if let Some((a, b)) = t.split_once('x') {
                if let (Ok(w), Ok(h)) = (a.parse::<u32>(), b.parse::<u32>()) {
                    return Some(format!(
                        "scale={}:{}:flags=lanczos:force_original_aspect_ratio=decrease,scale=trunc(iw/2)*2:trunc(ih/2)*2",
                        w, h
                    ));
                }
            }
            None
        }
    };
    dims.map(|(mut tw, mut th)| {
        if h_in > w_in {
            std::mem::swap(&mut tw, &mut th);
        }
        format!(
            "scale={}:{}:flags=lanczos:force_original_aspect_ratio=decrease,scale=trunc(iw/2)*2:trunc(ih/2)*2",
            tw, th
        )
    })
}

fn normalize_codec(codec_mode: &str) -> &'static str {
    let c = codec_mode.trim().to_lowercase();
    if c.contains("4444") {
        "prores_4444"
    } else if c.contains("hq") {
        "prores_hq"
    } else if c.contains("lt") {
        "prores_lt"
    } else if c.contains("prores") || c.contains("422") {
        "prores_422"
    } else if c.contains("av1") {
        "av1"
    } else if c.contains("vp9") {
        "vp9"
    } else if c.contains("hevc") || c.contains("265") {
        "hevc"
    } else {
        "h264"
    }
}

fn normalize_container(format_mode: &str, norm_codec: &str) -> &'static str {
    if norm_codec.starts_with("prores") {
        return "mov";
    }
    match format_mode.trim().to_lowercase().as_str() {
        "mov" => "mov",
        "mkv" => "mkv",
        "webm" => "webm",
        _ => "mp4",
    }
}

fn coerce_codec_for_container(norm_codec: &'static str, ext: &'static str) -> &'static str {
    if ext == "webm" && norm_codec != "vp9" && norm_codec != "av1" {
        "vp9"
    } else {
        norm_codec
    }
}

fn colorspace_args(cs: &str) -> Vec<String> {
    match cs.trim().to_lowercase().as_str() {
        "hlg" => vec![
            "-color_primaries".into(), "bt2020".into(),
            "-color_trc".into(), "arib-std-b67".into(),
            "-colorspace".into(), "bt2020nc".into(),
        ],
        "pq" => vec![
            "-color_primaries".into(), "bt2020".into(),
            "-color_trc".into(), "smpte2084".into(),
            "-colorspace".into(), "bt2020nc".into(),
        ],
        _ => vec![
            "-color_primaries".into(), "bt709".into(),
            "-color_trc".into(), "bt709".into(),
            "-colorspace".into(), "bt709".into(),
        ],
    }
}

fn calc_target_bitrate(bitrate_mode: &str, br_in: u64, target_res: &str, target_fps: u32, codec_mode: &str) -> (u64, bool) {
    let b = bitrate_mode.trim().to_lowercase();
    let r = target_res.trim().to_lowercase();
    let norm_c = normalize_codec(codec_mode);
    if b == "same" {
        return (br_in.max(2_000_000), true);
    }
    if let Some(s) = b.strip_suffix('m') {
        if let Ok(v) = s.parse::<f64>() {
            return ((v * 1_000_000.0) as u64, true);
        }
    }
    if let Some(s) = b.strip_suffix('k') {
        if let Ok(v) = s.parse::<f64>() {
            return ((v * 1_000.0) as u64, true);
        }
    }
    if let Ok(v) = b.parse::<u64>() {
        return (v * 1000, true);
    }
    let base_mbps = match r.as_str() {
        "480p" => 2.2,
        "720p" => 5.0,
        "1080p" => 10.0,
        "2k" | "1440p" => 18.0,
        "4k" | "2160p" => 32.0,
        "8k" | "4320p" => 64.0,
        _ => ((br_in as f64) / 1_000_000.0).clamp(4.0, 40.0),
    };
    let fps_m = if target_fps <= 24 {
        0.88
    } else if target_fps <= 25 {
        0.92
    } else if target_fps <= 30 {
        1.0
    } else if target_fps <= 50 {
        1.28
    } else if target_fps <= 60 {
        1.40
    } else {
        1.95
    };
    let codec_m = match norm_c {
        "hevc" => 0.72,
        "av1" => 0.58,
        "vp9" => 0.75,
        _ => 1.0,
    };
    let qual_m = match b.as_str() {
        "low" | "lower" => 0.55,
        "high" | "higher" => 1.65,
        _ => 1.0,
    };
    ((base_mbps * qual_m * fps_m * codec_m * 1_000_000.0) as u64, false)
}

fn run_ff_cmd(ff_exe: &Path, args: &[String]) -> bool {
    Command::new(ff_exe)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn encode_video(
    all_ffs: &[PathBuf],
    src_mp4: &Path,
    dst_mp4: &Path,
    target_fps: u32,
    vf: Option<&str>,
    calc_br: u64,
    strict_br: bool,
    bitrate_mode: &str,
    codec_mode: &str,
    format_mode: &str,
    colorspace_mode: &str,
) -> bool {
    let raw_c = normalize_codec(codec_mode);
    let ext = normalize_container(format_mode, raw_c);
    let norm_c = coerce_codec_for_container(raw_c, ext);
    let is_mp4_mov = ext == "mp4" || ext == "mov";
    let cs_low = colorspace_mode.trim().to_lowercase();
    let is_hdr = cs_low == "hlg" || cs_low == "pq";
    let cs_args = colorspace_args(&cs_low);
    let b_low = bitrate_mode.trim().to_lowercase();
    let nv_cq = if b_low == "low" || b_low == "lower" {
        "23"
    } else if b_low == "high" || b_low == "higher" {
        "16"
    } else {
        "19"
    };

    let br_s = format!("{}k", (calc_br / 1000).max(800));
    let max_s = if strict_br {
        format!("{}k", (calc_br * 5 / 4 / 1000).max(1000))
    } else {
        format!("{}k", (calc_br * 3 / 2 / 1000).max(1200))
    };
    let buf_s = format!("{}k", (calc_br * 2 / 1000).max(1600));
    let src_s = src_mp4.to_string_lossy().into_owned();
    let dst_s = dst_mp4.to_string_lossy().into_owned();
    let fps_s = target_fps.to_string();

    let append_audio_tail = |args: &mut Vec<String>| {
        if norm_c.starts_with("prores") {
            args.extend(["-c:a".into(), "pcm_s16le".into()]);
        } else if ext == "webm" {
            args.extend(["-c:a".into(), "libopus".into(), "-b:a".into(), "192k".into()]);
        } else {
            args.extend(["-c:a".into(), "copy".into()]);
        }
        if is_mp4_mov {
            args.extend(["-movflags".into(), "+faststart".into()]);
        }
        args.push(dst_s.clone());
    };

    if norm_c.starts_with("prores") {
        let (prof, pix) = match norm_c {
            "prores_lt" => ("1", "yuv422p10le"),
            "prores_hq" => ("3", "yuv422p10le"),
            "prores_4444" => ("4", "yuva444p10le"),
            _ => ("2", "yuv422p10le"),
        };
        for ff_exe in all_ffs {
            let mut args = vec!["-y".into(), "-i".into(), src_s.clone(), "-r".into(), fps_s.clone()];
            if let Some(vf_str) = vf {
                args.extend(["-vf".into(), vf_str.to_string()]);
            }
            args.extend([
                "-c:v".into(), "prores_ks".into(),
                "-profile:v".into(), prof.into(),
                "-pix_fmt".into(), pix.into(),
                "-vendor".into(), "apl0".into(),
            ]);
            args.extend(cs_args.clone());
            append_audio_tail(&mut args);
            if run_ff_cmd(ff_exe, &args) && dst_mp4.metadata().map(|m| m.len() > 1000).unwrap_or(false) {
                return true;
            }
        }
        return false;
    }

    if norm_c == "av1" {
        let sw_pix = if is_hdr { "yuv420p10le" } else { "yuv420p" };
        let attempts: Vec<(&str, Vec<String>)> = vec![
            ("av1_nvenc", vec!["-preset".into(), "p4".into(), "-rc".into(), "vbr".into(), "-b:v".into(), br_s.clone(), "-maxrate".into(), max_s.clone(), "-bufsize".into(), buf_s.clone()]),
            ("libsvtav1", vec!["-preset".into(), "8".into(), "-b:v".into(), br_s.clone()]),
            ("libaom-av1", vec!["-cpu-used".into(), "6".into(), "-row-mt".into(), "1".into(), "-strict".into(), "experimental".into(), "-b:v".into(), br_s.clone()]),
        ];
        for (enc, extra) in attempts {
            for ff_exe in all_ffs {
                let mut args = vec!["-y".into(), "-i".into(), src_s.clone(), "-r".into(), fps_s.clone()];
                if let Some(vf_str) = vf {
                    args.extend(["-vf".into(), vf_str.to_string()]);
                }
                args.extend(["-pix_fmt".into(), sw_pix.into(), "-c:v".into(), enc.into()]);
                args.extend(extra.clone());
                args.extend(cs_args.clone());
                append_audio_tail(&mut args);
                if run_ff_cmd(ff_exe, &args) && dst_mp4.metadata().map(|m| m.len() > 1000).unwrap_or(false) {
                    return true;
                }
            }
        }
        return false;
    }

    if norm_c == "vp9" {
        let attempts: Vec<(&str, Vec<String>)> = vec![
            ("vp9_qsv", vec!["-b:v".into(), br_s.clone(), "-maxrate".into(), max_s.clone(), "-bufsize".into(), buf_s.clone()]),
            ("libvpx-vp9", vec!["-deadline".into(), "realtime".into(), "-cpu-used".into(), "6".into(), "-row-mt".into(), "1".into(), "-threads".into(), "0".into(), "-b:v".into(), br_s.clone(), "-maxrate".into(), max_s.clone(), "-bufsize".into(), buf_s.clone()]),
        ];
        for (enc, extra) in attempts {
            for ff_exe in all_ffs {
                let mut args = vec!["-y".into(), "-i".into(), src_s.clone(), "-r".into(), fps_s.clone()];
                if let Some(vf_str) = vf {
                    args.extend(["-vf".into(), vf_str.to_string()]);
                }
                args.extend(["-pix_fmt".into(), "yuv420p".into(), "-c:v".into(), enc.into()]);
                args.extend(extra.clone());
                args.extend(cs_args.clone());
                append_audio_tail(&mut args);
                if run_ff_cmd(ff_exe, &args) && dst_mp4.metadata().map(|m| m.len() > 1000).unwrap_or(false) {
                    return true;
                }
            }
        }
        return false;
    }

    let use_hevc = norm_c == "hevc";
    let hw_enc = if use_hevc { "hevc_nvenc" } else { "h264_nvenc" };
    let sw_enc = if use_hevc { "libx265" } else { "libx264" };
    let hw_pix = if use_hevc && is_hdr { "p010le" } else { "yuv420p" };
    let sw_pix = if use_hevc && is_hdr { "yuv420p10le" } else { "yuv420p" };

    for ff_exe in all_ffs {
        let mut args: Vec<String> = vec!["-y".into()];
        if vf.is_none() && !is_hdr {
            args.extend(["-hwaccel".into(), "cuda".into()]);
        }
        args.extend(["-i".into(), src_s.clone(), "-r".into(), fps_s.clone()]);
        if let Some(vf_str) = vf {
            args.extend(["-vf".into(), vf_str.to_string()]);
        }
        args.extend([
            "-pix_fmt".into(), hw_pix.into(),
            "-c:v".into(), hw_enc.into(),
            "-preset".into(), "p4".into(),
        ]);
        if use_hevc && is_mp4_mov {
            args.extend(["-tag:v".into(), "hvc1".into()]);
        }
        if !strict_br {
            args.extend(["-rc".into(), "vbr".into(), "-cq".into(), nv_cq.into()]);
        }
        args.extend([
            "-b:v".into(), br_s.clone(),
            "-maxrate".into(), max_s.clone(),
            "-bufsize".into(), buf_s.clone(),
        ]);
        args.extend(cs_args.clone());
        append_audio_tail(&mut args);
        if run_ff_cmd(ff_exe, &args) && dst_mp4.metadata().map(|m| m.len() > 1000).unwrap_or(false) {
            return true;
        }
        if vf.is_none() && !is_hdr {
            let mut args_no_hw = vec!["-y".into(), "-i".into(), src_s.clone(), "-r".into(), fps_s.clone()];
            args_no_hw.extend_from_slice(&args[7..]);
            if run_ff_cmd(ff_exe, &args_no_hw) && dst_mp4.metadata().map(|m| m.len() > 1000).unwrap_or(false) {
                return true;
            }
        }
    }

    let sw_crf = if b_low == "low" || b_low == "lower" {
        "24"
    } else if b_low == "high" || b_low == "higher" {
        "17"
    } else {
        "20"
    };
    for ff_exe in all_ffs {
        let mut args: Vec<String> = vec!["-y".into(), "-i".into(), src_s.clone(), "-r".into(), fps_s.clone()];
        if let Some(vf_str) = vf {
            args.extend(["-vf".into(), vf_str.to_string()]);
        }
        args.extend([
            "-pix_fmt".into(), sw_pix.into(),
            "-c:v".into(), sw_enc.into(),
            "-preset".into(), "fast".into(),
        ]);
        if use_hevc && is_mp4_mov {
            args.extend(["-tag:v".into(), "hvc1".into()]);
        }
        if !strict_br {
            args.extend(["-crf".into(), sw_crf.into()]);
        }
        args.extend([
            "-b:v".into(), br_s.clone(),
            "-maxrate".into(), max_s.clone(),
            "-bufsize".into(), buf_s.clone(),
        ]);
        args.extend(cs_args.clone());
        append_audio_tail(&mut args);
        if run_ff_cmd(ff_exe, &args) && dst_mp4.metadata().map(|m| m.len() > 1000).unwrap_or(false) {
            return true;
        }
    }
    false
}

fn export_audio_file(all_ffs: &[PathBuf], src_mp4: &Path, dst_file: &Path, audio_fmt: &str) -> bool {
    let enc_args: Vec<&str> = match audio_fmt.trim().to_lowercase().as_str() {
        "wav" => vec!["-vn", "-c:a", "pcm_s16le"],
        "flac" => vec!["-vn", "-c:a", "flac"],
        "aac" => vec!["-vn", "-c:a", "aac", "-b:a", "192k", "-f", "adts"],
        _ => vec!["-vn", "-c:a", "libmp3lame", "-b:a", "256k"],
    };
    for ff_exe in all_ffs {
        let mut args = vec!["-y".to_string(), "-i".to_string(), src_mp4.to_string_lossy().into_owned()];
        for a in &enc_args {
            args.push((*a).to_string());
        }
        args.push(dst_file.to_string_lossy().into_owned());
        if run_ff_cmd(ff_exe, &args) && dst_file.metadata().map(|m| m.len() > 100).unwrap_or(false) {
            return true;
        }
    }
    false
}

fn export_gif_file(all_ffs: &[PathBuf], src_mp4: &Path, dst_gif: &Path, gif_res: &str) -> bool {
    let dim = match gif_res.trim().to_lowercase().as_str() {
        "640p" => 640,
        "480p" => 480,
        "320p" => 320,
        _ => 240,
    };
    let vf = format!(
        "fps=15,scale={}:{}:flags=lanczos:force_original_aspect_ratio=decrease,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse",
        dim, dim
    );
    for ff_exe in all_ffs {
        let args = vec![
            "-y".to_string(),
            "-i".to_string(),
            src_mp4.to_string_lossy().into_owned(),
            "-vf".to_string(),
            vf.clone(),
            dst_gif.to_string_lossy().into_owned(),
        ];
        if run_ff_cmd(ff_exe, &args) && dst_gif.metadata().map(|m| m.len() > 1000).unwrap_or(false) {
            return true;
        }
    }
    false
}

fn sanitize_name(nm: &str) -> String {
    let mut s = String::with_capacity(nm.len());
    for ch in nm.chars() {
        if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
            s.push('_');
        } else {
            s.push(ch);
        }
    }
    let tr = s.trim();
    if tr.is_empty() { "capcut_clip".to_string() } else { tr.to_string() }
}

fn make_temp_dir() -> io::Result<PathBuf> {
    let ns = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let d = env::temp_dir().join(format!("captify_cce_{}_{}", std::process::id(), ns));
    fs::create_dir_all(&d)?;
    Ok(d)
}

pub fn run_export(args: CceExportArgs) -> Result<String, String> {
    let t_total = Instant::now();
    let all_ffs = find_all_std_ffs();
    if all_ffs.is_empty() {
        return Err("FFmpeg not found".into());
    }
    let ff_std = &all_ffs[0];
    fs::create_dir_all(&args.out_dir)
        .map_err(|e| format!("Could not create output dir {}: {}", args.out_dir.display(), e))?;

    let (vids, auds) = scan_clips(&args.project_dir);
    let target_v_path = if let Some(ref cp) = args.clip_path {
        if cp.is_file() {
            cp.clone()
        } else if let Some(v) = vids.first() {
            v.path.clone()
        } else {
            return Err("No pre-processed compound clip found".into());
        }
    } else if let Some(v) = vids.first() {
        v.path.clone()
    } else {
        return Err("No pre-processed compound clip found".into());
    };
    let target_v_name = target_v_path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();

    let tmp_dir = make_temp_dir().map_err(|e| format!("Temp dir error: {}", e))?;
    let res = (|| -> Result<String, String> {
        let raw_dec = tmp_dir.join("raw_dec.mp4");
        let t_dec = Instant::now();
        dec_raw_file(&target_v_path, &raw_dec)?;
        let dec_ms = t_dec.elapsed().as_millis();

        let meta = probe_video_meta(ff_std, &raw_dec);
        let mut muxed_input = raw_dec.clone();
        if !meta.has_aud && !auds.is_empty() {
            if let Some(trg_a) = pick_matching_audio(&target_v_name, &auds) {
                let raw_aud = tmp_dir.join("raw_aud.aac");
                if dec_raw_file(&trg_a.path, &raw_aud).is_ok() {
                    let muxed_tmp = tmp_dir.join("with_audio.mp4");
                    let ok_mx = Command::new(ff_std)
                        .args(["-y", "-i"])
                        .arg(&raw_dec)
                        .arg("-i")
                        .arg(&raw_aud)
                        .args(["-c", "copy"])
                        .arg(&muxed_tmp)
                        .creation_flags(CREATE_NO_WINDOW)
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .status()
                        .map(|s| s.success())
                        .unwrap_or(false);
                    if ok_mx && muxed_tmp.metadata().map(|m| m.len() > 1000).unwrap_or(false) {
                        muxed_input = muxed_tmp;
                    }
                }
            }
        }

        let mut sfx = if args.fps > 0 { format!("{}fps", args.fps) } else { "native".to_string() };
        let r_low = args.res.trim().to_lowercase();
        if !r_low.is_empty() && r_low != "original" && r_low != "orig" && r_low != "same" {
            sfx.push('_');
            sfx.push_str(args.res.trim());
        }
        if args.bitrate.trim().eq_ignore_ascii_case("same") && args.fps > 0 {
            sfx.push_str("_samebr");
        }
        let raw_c = normalize_codec(&args.codec);
        let ext = normalize_container(&args.format, raw_c);
        let norm_c = coerce_codec_for_container(raw_c, ext);
        let base_stem = if !args.custom_title.trim().is_empty() {
            let cn = args.custom_title.trim();
            let low_cn = cn.to_lowercase();
            let stripped = if low_cn.ends_with(".mp4") || low_cn.ends_with(".mov") || low_cn.ends_with(".mkv") {
                &cn[..cn.len() - 4]
            } else if low_cn.ends_with(".webm") {
                &cn[..cn.len() - 5]
            } else {
                cn
            };
            sanitize_name(stripped)
        } else {
            format!("{}_compound_{}", sanitize_name(&args.project_name), sfx)
        };
        let final_out = args.out_dir.join(format!("{}.{}", base_stem, ext));
        let vf = build_scale_filter(&args.res, meta.w, meta.h);
        let mut last_saved: Option<PathBuf> = None;
        let mut summary = String::new();

        if args.export_video {
            if args.fps == 0 && vf.is_none() && norm_c == "h264" && (ext == "mp4" || ext == "mov") {
                let _ = Command::new(ff_std)
                    .args(["-y", "-i"])
                    .arg(&muxed_input)
                    .args(["-c", "copy", "-movflags", "+faststart"])
                    .arg(&final_out)
                    .creation_flags(CREATE_NO_WINDOW)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            } else {
                let use_fps = if args.fps > 0 { args.fps } else { (meta.fps.round() as u32).max(30) };
                let (calc_br, strict_br) = calc_target_bitrate(&args.bitrate, meta.br, &args.res, use_fps, norm_c);
                let ok_enc = encode_video(
                    &all_ffs,
                    &muxed_input,
                    &final_out,
                    use_fps,
                    vf.as_deref(),
                    calc_br,
                    strict_br,
                    &args.bitrate,
                    norm_c,
                    ext,
                    &args.colorspace,
                );
                if !ok_enc {
                    return Err(format!("Encode failed for {} / {}", norm_c, ext));
                }
            }
            if final_out.metadata().map(|m| m.len()).unwrap_or(0) == 0 {
                let _ = fs::copy(&muxed_input, &final_out);
            }
            let out_meta = probe_video_meta(ff_std, &final_out);
            let out_sz = final_out.metadata().map(|m| m.len()).unwrap_or(0);
            summary = format!(
                "Saved {} ({}x{} | {:.2} FPS | {:.2} MB | dec {}ms | total {:.2}s)",
                final_out.display(),
                out_meta.w,
                out_meta.h,
                out_meta.fps,
                out_sz as f64 / (1024.0 * 1024.0),
                dec_ms,
                t_total.elapsed().as_secs_f64()
            );
            last_saved = Some(final_out);
        }

        if args.export_audio && !args.audio_format.trim().is_empty() {
            let afmt = args.audio_format.trim().to_lowercase();
            let aext = match afmt.as_str() {
                "wav" => "wav",
                "flac" => "flac",
                "aac" => "aac",
                _ => "mp3",
            };
            let aud_out = args.out_dir.join(format!("{}.{}", base_stem, aext));
            if !export_audio_file(&all_ffs, &muxed_input, &aud_out, &afmt) {
                return Err(format!("Audio export failed for {}", afmt));
            }
            if summary.is_empty() {
                summary = format!("Saved audio {}", aud_out.display());
            }
            last_saved = Some(aud_out);
        }

        if args.export_gif && !args.gif_res.trim().is_empty() {
            let gres = args.gif_res.trim().to_lowercase();
            let gif_out = args.out_dir.join(format!("{}.gif", base_stem));
            if !export_gif_file(&all_ffs, &muxed_input, &gif_out, &gres) {
                return Err(format!("GIF export failed for {}", gres));
            }
            if summary.is_empty() {
                summary = format!("Saved GIF {}", gif_out.display());
            }
            last_saved = Some(gif_out);
        }

        if args.open_explorer {
            if let Some(ref lp) = last_saved {
                let _ = Command::new("explorer.exe")
                    .arg(format!("/select,{}", lp.display()))
                    .spawn();
            }
        }
        if summary.is_empty() {
            summary = "Done".into();
        }
        Ok(summary)
    })();

    let _ = fs::remove_dir_all(&tmp_dir);
    res
}
