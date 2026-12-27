use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

fn collect_dir_ext(dir: &Path, rel_prefix: &str, ext_want: &str, out: &mut Vec<(String, PathBuf, u8)>) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut files = Vec::new();
    if let Ok(rd) = fs::read_dir(dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.is_file() {
                if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                    if ext.eq_ignore_ascii_case(ext_want) {
                        if let Some(nm) = p.file_name().and_then(|n| n.to_str()) {
                            files.push((nm.to_string(), p));
                        }
                    }
                }
            }
        }
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    for (nm, p) in files {
        out.push((format!(r"{}\{}", rel_prefix, nm), p, 0));
    }
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Some(path_var) = env::var_os("PATH") {
        for dir in env::split_paths(&path_var) {
            let cand = dir.join("rc.exe");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    for base in [
        r"C:\Program Files (x86)\Windows Kits\10\bin",
        r"C:\Program Files\Windows Kits\10\bin",
    ] {
        let bp = Path::new(base);
        if !bp.is_dir() {
            continue;
        }
        let mut vers: Vec<PathBuf> = fs::read_dir(bp)
            .ok()
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        vers.sort();
        vers.reverse();
        for v in vers {
            let cand = v.join("x64").join("rc.exe");
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

fn compile_rc(rc_exe: &Path, assets_dir: &Path, rc_name: &str, res_out: &Path) -> bool {
    let rc_path = assets_dir.join(rc_name);
    if !rc_path.is_file() {
        return false;
    }
    println!("cargo:rerun-if-changed={}", rc_path.display());
    let status = Command::new(rc_exe)
        .current_dir(assets_dir)
        .args(["/nologo", "/fo"])
        .arg(res_out)
        .arg(&rc_path)
        .status();
    matches!(status, Ok(s) if s.success()) && res_out.is_file()
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let assets_dir = manifest_dir.join("assets");

    for f in ["captify.ico", "Captify.manifest", "captify_exe.rc", "captify_dll.rc"] {
        let p = assets_dir.join(f);
        if p.is_file() {
            println!("cargo:rerun-if-changed={}", p.display());
        }
    }

    if let Some(rc_exe) = find_rc_exe() {
        let exe_res = out_dir.join("captify_exe.res");
        if compile_rc(&rc_exe, &assets_dir, "captify_exe.rc", &exe_res) {
            println!("cargo:rustc-link-arg-bin=Captify={}", exe_res.display());
        } else {
            println!("cargo:warning=Failed to compile captify_exe.rc");
        }
        let dll_res = out_dir.join("captify_dll.res");
        if compile_rc(&rc_exe, &assets_dir, "captify_dll.rc", &dll_res) {
            println!("cargo:rustc-link-arg-cdylib={}", dll_res.display());
        } else {
            println!("cargo:warning=Failed to compile captify_dll.rc");
        }
    } else {
        println!("cargo:warning=rc.exe not found; PE version info skipped");
    }

    let cap_root = manifest_dir.parent().unwrap();
    for watch_dir in [
        cap_root.join("runtime"),
        cap_root.join(r"runtime\qt_plugins\generic"),
    ] {
        println!("cargo:rerun-if-changed={}", watch_dir.display());
    }

    let mut items: Vec<(String, PathBuf, u8)> = vec![
        (
            r"runtime\qt_plugins\generic\captify.dll".into(),
            cap_root.join(r"runtime\qt_plugins\generic\captify.dll"),
            1,
        ),
        (
            r"overrides\GeneralBiz\global_setting_dialog\global_setting_dialog\GlobalSettingDialog.qml".into(),
            cap_root.join(r"overrides\GeneralBiz\global_setting_dialog\global_setting_dialog\GlobalSettingDialog.qml"),
            1,
        ),
        (
            r"overrides\SceneManager\main_window\MainWindowStyleTitleBar.qml".into(),
            cap_root.join(r"overrides\SceneManager\main_window\MainWindowStyleTitleBar.qml"),
            1,
        ),
        (
            r"overrides\Export\business\panel\bottom_panel\ExportHomeBottom.qml".into(),
            cap_root.join(r"overrides\Export\business\panel\bottom_panel\ExportHomeBottom.qml"),
            1,
        ),
        (
            r"overrides\FunctionPanel\text\Edit\EditSettingView.qml".into(),
            cap_root.join(r"overrides\FunctionPanel\text\Edit\EditSettingView.qml"),
            1,
        ),
        (
            r"overrides\FunctionPanel\text\Edit\TemplateThirdTabSubView.qml".into(),
            cap_root.join(r"overrides\FunctionPanel\text\Edit\TemplateThirdTabSubView.qml"),
            1,
        ),
        (
            r"overrides\GeneralBizUI\controls\menu\LVPopupMenu.qml".into(),
            cap_root.join(r"overrides\GeneralBizUI\controls\menu\LVPopupMenu.qml"),
            1,
        ),
        (
            r"overrides\GeneralBiz\personal_page\userinfo\PersonalUserInfo.qml".into(),
            cap_root.join(r"overrides\GeneralBiz\personal_page\userinfo\PersonalUserInfo.qml"),
            1,
        ),
    ];

    collect_dir_ext(&cap_root.join("themes"), "themes", "css", &mut items);
    collect_dir_ext(&cap_root.join("plugins"), "plugins", "js", &mut items);

    for (_, abs_p, _) in &items {
        println!("cargo:rerun-if-changed={}", abs_p.display());
    }

    let mut raw = Vec::new();
    let valid: Vec<(String, PathBuf, u8)> = items
        .into_iter()
        .filter(|(_, p, _)| p.metadata().map(|m| m.is_file() && m.len() > 0).unwrap_or(false))
        .collect();
    if !valid.iter().any(|(rel, _, _)| rel.ends_with("captify.dll")) {
        println!("cargo:warning=captify.dll not staged yet; build --lib and stage before building Captify.exe");
    }
    raw.extend_from_slice(&(valid.len() as u32).to_le_bytes());

    for (rel, abs_p, overwrite) in &valid {
        let data = fs::read(abs_p).unwrap_or_default();
        let rb = rel.as_bytes();
        raw.push(*overwrite);
        raw.extend_from_slice(&(rb.len() as u16).to_le_bytes());
        raw.extend_from_slice(rb);
        raw.extend_from_slice(&(data.len() as u32).to_le_bytes());
        raw.extend_from_slice(&data);
    }

    let mut enc = ZlibEncoder::new(Vec::new(), Compression::best());
    enc.write_all(&raw).unwrap();
    let comp = enc.finish().unwrap();

    let out_path = out_dir.join("captify_bundle.bin");
    fs::write(out_path, comp).unwrap();
}
