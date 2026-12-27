use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Clone)]
pub struct CaptionTemplateRow {
    pub id: String,
    pub name: String,
    pub text_color: String,
    pub stroke_color: String,
    pub stroke_width: f64,
    pub font_size: f64,
    pub font_path: String,
    pub bold: bool,
    pub italic: bool,
    pub has_anim: bool,
    pub anim_id: String,
    pub source_project: String,
    #[serde(default)]
    pub is_capcut_preset: bool,
}

pub fn templates_dir(base_dir: &Path) -> PathBuf {
    base_dir.join("caption_templates")
}

pub fn capcut_online_presets_dir() -> Option<PathBuf> {
    let la = env::var_os("LOCALAPPDATA")?;
    let p = PathBuf::from(la).join(r"CapCut\User Data\Cache\onlineMaterial");
    if p.is_dir() { Some(p) } else { None }
}

fn hash_mix(h: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *h ^= b as u64;
        *h = h.wrapping_mul(1099511628211);
    }
}

fn hash_dir_ext(dir: &Path, ext: &str, h: &mut u64) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<(String, u64, u128)> = Vec::new();
    for ent in rd.flatten() {
        let p = ent.path();
        if p.extension().and_then(|e| e.to_str()) != Some(ext) {
            continue;
        }
        let nm = p
            .file_name()
            .map(|s| s.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let (len, mt) = fs::metadata(&p)
            .ok()
            .map(|m| {
                let t = m
                    .modified()
                    .ok()
                    .and_then(|x| x.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                (m.len(), t)
            })
            .unwrap_or((0, 0));
        entries.push((nm, len, mt));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    for (nm, len, mt) in entries {
        hash_mix(h, nm.as_bytes());
        hash_mix(h, &len.to_le_bytes());
        hash_mix(h, &mt.to_le_bytes());
    }
}

pub fn templates_dir_sig(base_dir: &Path) -> u64 {
    let mut h = 14695981039346656037u64;
    hash_dir_ext(&templates_dir(base_dir), "json", &mut h);
    if let Some(pdir) = capcut_online_presets_dir() {
        hash_dir_ext(&pdir, "textpreset", &mut h);
    }
    h
}

fn normalize_hex6(raw: &str, fallback: &str) -> String {
    let s = raw.trim();
    if s.starts_with('#') {
        if s.len() == 7 && s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
            return s.to_lowercase();
        }
        if s.len() == 9 && s[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
            return format!("#{}", s[3..9].to_lowercase());
        }
    }
    fallback.to_string()
}

fn hex_to_rgb01(hex: &str) -> [f64; 3] {
    let norm = normalize_hex6(hex, "#ffffff");
    let h = &norm[1..];
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(255) as f64 / 255.0;
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(255) as f64 / 255.0;
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(255) as f64 / 255.0;
    [r, g, b]
}

fn preset_font_info(v: &Value) -> (String, String) {
    let Some(arr) = v.get("resources").and_then(|x| x.as_array()) else {
        return (String::new(), String::new());
    };
    let mut first_non_empty: Option<(String, String)> = None;
    for r in arr {
        let fp = r.get("file_path").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let rid = r.get("resource_id").and_then(|x| x.as_str()).unwrap_or("").to_string();
        if r.get("panel").and_then(|x| x.as_str()) == Some("fonts") && !fp.is_empty() {
            return (fp, rid);
        }
        if first_non_empty.is_none() && !fp.is_empty() {
            first_non_empty = Some((fp, rid));
        }
    }
    first_non_empty.unwrap_or_default()
}

fn convert_textpreset_to_tpl(stem: &str, v: &Value) -> Option<Value> {
    let st = v.get("style")?.as_object()?;
    let name = v
        .get("name")
        .and_then(|x| x.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(stem)
        .to_string();
    let text_color = normalize_hex6(st.get("color").and_then(|x| x.as_str()).unwrap_or(""), "#ffffff");
    let text_alpha = st.get("text_alpha").and_then(|x| x.as_f64()).unwrap_or(1.0);
    let global_alpha = st.get("global_alpha").and_then(|x| x.as_f64()).unwrap_or(1.0);
    let font_size = st.get("font_size").and_then(|x| x.as_f64()).unwrap_or(8.0);
    let font_name = st.get("font_name").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let (font_path, res_font_id) = preset_font_info(v);
    let font_res_id = st
        .get("font_resource_id")
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or(res_font_id);
    let bold_width = if st.get("has_bold_width").and_then(|x| x.as_bool()).unwrap_or(false) {
        0.008
    } else {
        0.0
    };
    let italic_degree = st.get("italic_degree").and_then(|x| x.as_i64()).unwrap_or(0);
    let underline = st.get("has_underline").and_then(|x| x.as_bool()).unwrap_or(false);

    let border_checked = st.get("border_item_checked").and_then(|x| x.as_bool()).unwrap_or(false);
    let border_width = if border_checked {
        st.get("border_width").and_then(|x| x.as_f64()).unwrap_or(0.0)
    } else {
        0.0
    };
    let border_color = normalize_hex6(st.get("border_color").and_then(|x| x.as_str()).unwrap_or(""), "#000000");
    let border_active = border_checked && border_width > 0.0;
    let border_alpha = if border_active { 1.0 } else { 0.0 };

    let shadow_checked = st.get("shadow_checked").and_then(|x| x.as_bool()).unwrap_or(false);
    let shadow_color = normalize_hex6(st.get("shadow_color").and_then(|x| x.as_str()).unwrap_or(""), "#000000");
    let shadow_alpha = if shadow_checked {
        st.get("shadow_alpha").and_then(|x| x.as_f64()).unwrap_or(0.0)
    } else {
        0.0
    };
    let shadow_angle = st.get("shadow_angle").and_then(|x| x.as_f64()).unwrap_or(-45.0);
    let shadow_distance = if shadow_checked {
        st.get("shadow_distance").and_then(|x| x.as_f64()).unwrap_or(0.0)
    } else {
        0.0
    };
    let shadow_smoothing = if shadow_checked {
        st.get("shadow_smoothing").and_then(|x| x.as_f64()).unwrap_or(0.0)
    } else {
        0.0
    };
    let shadow_diffuse = if shadow_checked {
        st.get("shadow_diffuse").and_then(|x| x.as_f64()).unwrap_or(0.0)
    } else {
        0.0
    };
    let rad = shadow_angle.to_radians();
    let shadow_point = json!({ "x": rad.cos(), "y": rad.sin() });

    let frame_checked = st.get("frame_item_checked").and_then(|x| x.as_bool()).unwrap_or(false);
    let bg_color = if frame_checked {
        normalize_hex6(st.get("frame_color").and_then(|x| x.as_str()).unwrap_or(""), "#000000")
    } else {
        String::new()
    };
    let bg_alpha = if frame_checked {
        st.get("frame_alpha").and_then(|x| x.as_f64()).unwrap_or(0.0)
    } else {
        0.0
    };
    let bg_style = if frame_checked {
        st.get("frame_style").and_then(|x| x.as_i64()).unwrap_or(0)
    } else {
        0
    };
    let bg_round_radius = if frame_checked {
        st.get("frame_angle").and_then(|x| x.as_f64()).unwrap_or(0.0)
    } else {
        0.0
    };
    let bg_width = if frame_checked {
        st.get("frame_width").and_then(|x| x.as_f64()).unwrap_or(0.0)
    } else {
        0.0
    };
    let bg_height = if frame_checked {
        st.get("frame_height").and_then(|x| x.as_f64()).unwrap_or(0.0)
    } else {
        0.0
    };
    let bg_h_off = if frame_checked {
        st.get("frame_horizontal_offset").and_then(|x| x.as_f64()).unwrap_or(0.5)
    } else {
        0.5
    };
    let bg_v_off = if frame_checked {
        st.get("frame_vertical_offset").and_then(|x| x.as_f64()).unwrap_or(0.5)
    } else {
        0.5
    };

    let alignment = st.get("alignment").and_then(|x| x.as_i64()).unwrap_or(1);
    let line_spacing = st.get("line_spacing").and_then(|x| x.as_f64()).unwrap_or(0.02);
    let letter_spacing = st.get("letter_spacing").and_then(|x| x.as_f64()).unwrap_or(0.0);

    let check_flag = 7i64
        | if border_active { 8 } else { 0 }
        | if frame_checked { 16 } else { 0 }
        | if shadow_checked { 32 } else { 0 };

    let pos_checked = st.get("position_size_checked").and_then(|x| x.as_bool()).unwrap_or(true);
    let scale_x = st.get("scale_x").and_then(|x| x.as_f64()).unwrap_or(1.0);
    let scale_y = st.get("scale_y").and_then(|x| x.as_f64()).unwrap_or(1.0);
    let transform_x = st.get("transform_x").and_then(|x| x.as_f64()).unwrap_or(0.0);
    let transform_y = st.get("transform_y").and_then(|x| x.as_f64()).unwrap_or(-0.73);
    let clip_scale = if pos_checked {
        json!({ "x": scale_x, "y": scale_y })
    } else {
        Value::Null
    };
    let clip_transform = if pos_checked {
        json!({ "x": transform_x, "y": transform_y })
    } else {
        Value::Null
    };

    let rgb = hex_to_rgb01(&text_color);
    let mut style_map = serde_json::Map::new();
    style_map.insert(
        "fill".into(),
        json!({
            "alpha": text_alpha,
            "content": {
                "render_type": "solid",
                "solid": {
                    "alpha": 1.0,
                    "color": rgb
                }
            }
        }),
    );
    style_map.insert("size".into(), json!(font_size));
    style_map.insert("useLetterColor".into(), Value::Bool(true));
    if !font_path.is_empty() {
        style_map.insert(
            "font".into(),
            json!({
                "id": font_res_id,
                "path": font_path
            }),
        );
    }
    if underline {
        style_map.insert("underline".into(), Value::Bool(true));
    }
    if border_active {
        let brgb = hex_to_rgb01(&border_color);
        style_map.insert(
            "strokes".into(),
            json!([{
                "content": {
                    "render_type": "solid",
                    "solid": {
                        "alpha": 1.0,
                        "color": brgb
                    }
                },
                "mode": 0,
                "width": border_width
            }]),
        );
    }
    if shadow_checked {
        let srgb = hex_to_rgb01(&shadow_color);
        style_map.insert(
            "shadows".into(),
            json!([{
                "alpha": shadow_alpha,
                "angle": shadow_angle,
                "content": {
                    "solid": {
                        "color": srgb
                    }
                },
                "diffuse": shadow_diffuse,
                "distance": shadow_distance,
                "feather": shadow_smoothing
            }]),
        );
    }

    let text_props = json!({
        "text_color": text_color,
        "text_alpha": text_alpha,
        "global_alpha": global_alpha,
        "font_size": font_size,
        "font_path": font_path,
        "font_title": font_name,
        "font_name": font_name,
        "font_id": font_res_id,
        "font_resource_id": font_res_id,
        "fonts": [],
        "border_alpha": border_alpha,
        "border_color": border_color,
        "border_width": border_width,
        "border_mode": 0,
        "bold_width": bold_width,
        "italic_degree": italic_degree,
        "line_spacing": line_spacing,
        "letter_spacing": letter_spacing,
        "use_effect_default_color": false,
        "check_flag": check_flag,
        "alignment": alignment,
        "has_shadow": shadow_checked,
        "shadow_color": shadow_color,
        "shadow_alpha": shadow_alpha,
        "shadow_smoothing": shadow_smoothing,
        "shadow_distance": shadow_distance,
        "shadow_angle": shadow_angle,
        "shadow_point": shadow_point,
        "background_color": bg_color,
        "background_alpha": bg_alpha,
        "background_style": bg_style,
        "background_round_radius": bg_round_radius,
        "background_width": bg_width,
        "background_height": bg_height,
        "background_horizontal_offset": bg_h_off,
        "background_vertical_offset": bg_v_off
    });

    Some(json!({
        "id": format!("ccpreset:{}", stem),
        "name": name,
        "source_project": "CapCut Preset",
        "is_capcut_preset": true,
        "style": Value::Object(style_map),
        "text_props": text_props,
        "animation": Value::Null,
        "clip_scale": clip_scale,
        "clip_transform": clip_transform
    }))
}

fn slugify(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut prev_us = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_us = false;
        } else if !prev_us && !out.is_empty() {
            out.push('_');
            prev_us = true;
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        format!("template_{}", ts)
    } else {
        trimmed.to_string()
    }
}

pub fn seed_default_template_if_empty(base_dir: &Path) {
    let dir = templates_dir(base_dir);
    let _ = fs::create_dir_all(&dir);
    let has_any = fs::read_dir(&dir)
        .ok()
        .map(|rd| rd.flatten().any(|e| e.path().extension().and_then(|x| x.to_str()) == Some("json")))
        .unwrap_or(false);
    if has_any {
        return;
    }
    let legacy = base_dir.join("plugins").join("caption_template.json");
    if legacy.is_file() {
        if let Ok(txt) = fs::read_to_string(&legacy) {
            if let Ok(mut v) = serde_json::from_str::<Value>(&txt) {
                if let Some(obj) = v.as_object_mut() {
                    obj.entry("name").or_insert_with(|| json!("1003 Red Animated"));
                    obj.entry("id").or_insert_with(|| json!("1003_red_animated"));
                }
                let dst = dir.join("1003_red_animated.json");
                if let Ok(s) = serde_json::to_string_pretty(&v) {
                    let _ = fs::write(dst, s);
                }
            }
        }
    }
}

fn color_arr_to_hex(arr: &[Value]) -> Option<String> {
    if arr.len() < 3 {
        return None;
    }
    let r = (arr[0].as_f64()? * 255.0).round().clamp(0.0, 255.0) as u8;
    let g = (arr[1].as_f64()? * 255.0).round().clamp(0.0, 255.0) as u8;
    let b = (arr[2].as_f64()? * 255.0).round().clamp(0.0, 255.0) as u8;
    Some(format!("#{:02x}{:02x}{:02x}", r, g, b))
}

fn tpl_value_to_row(v: &Value, id_fallback: &str, is_capcut_preset: bool) -> CaptionTemplateRow {
    let id = v
        .get("id")
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(id_fallback)
        .to_string();
    let name = v
        .get("name")
        .and_then(|x| x.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(&id)
        .to_string();
    let tp = v.get("text_props");
    let st = v.get("style");
    let text_color = tp
        .and_then(|o| o.get("text_color"))
        .and_then(|x| x.as_str())
        .filter(|s| s.starts_with('#'))
        .map(|s| s.to_string())
        .or_else(|| {
            st.and_then(|s| s.pointer("/fill/content/solid/color"))
                .and_then(|c| c.as_array())
                .and_then(|a| color_arr_to_hex(a))
        })
        .unwrap_or_else(|| "#ffffff".into());
    let stroke_color = st
        .and_then(|s| s.pointer("/strokes/0/content/solid/color"))
        .and_then(|c| c.as_array())
        .and_then(|a| color_arr_to_hex(a))
        .or_else(|| {
            tp.and_then(|o| o.get("border_color"))
                .and_then(|x| x.as_str())
                .filter(|s| s.starts_with('#'))
                .map(|s| {
                    if s.len() >= 7 { s[..7].to_string() } else { s.to_string() }
                })
        })
        .unwrap_or_else(|| "#000000".into());
    let stroke_width = st
        .and_then(|s| s.pointer("/strokes/0/width"))
        .and_then(|x| x.as_f64())
        .or_else(|| tp.and_then(|o| o.get("border_width")).and_then(|x| x.as_f64()))
        .unwrap_or(0.0);
    let font_size = tp
        .and_then(|o| o.get("font_size"))
        .and_then(|x| x.as_f64())
        .or_else(|| st.and_then(|s| s.get("size")).and_then(|x| x.as_f64()))
        .unwrap_or(8.0);
    let font_path = tp
        .and_then(|o| o.get("font_path"))
        .and_then(|x| x.as_str())
        .or_else(|| st.and_then(|s| s.pointer("/font/path")).and_then(|x| x.as_str()))
        .unwrap_or("")
        .to_string();
    let font_name_low = tp
        .and_then(|o| o.get("font_name"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_lowercase();
    let fp_low = font_path.to_lowercase();
    let bold = tp.and_then(|o| o.get("bold_width")).and_then(|x| x.as_f64()).unwrap_or(0.0) > 0.0
        || fp_low.contains("b.ttf")
        || fp_low.contains("bi.ttf")
        || fp_low.contains("bold")
        || font_name_low.contains("bold");
    let italic = tp.and_then(|o| o.get("italic_degree")).and_then(|x| x.as_i64()).unwrap_or(0) > 0
        || fp_low.contains("i.ttf")
        || fp_low.contains("bi.ttf")
        || fp_low.contains("italic")
        || font_name_low.contains("italic");
    let anim_id = if is_capcut_preset {
        String::new()
    } else {
        v.get("animation")
            .and_then(|a| a.get("resource_id"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string()
    };
    let has_anim = !anim_id.is_empty();
    let source_project = if is_capcut_preset {
        "CapCut Preset".into()
    } else {
        v.get("source_project").and_then(|x| x.as_str()).unwrap_or("").to_string()
    };
    CaptionTemplateRow {
        id,
        name,
        text_color,
        stroke_color,
        stroke_width,
        font_size,
        font_path,
        bold,
        italic,
        has_anim,
        anim_id,
        source_project,
        is_capcut_preset,
    }
}

pub fn list_templates_json_with_presets(base_dir: &Path, presets_dir: Option<&Path>) -> String {
    seed_default_template_if_empty(base_dir);
    let dir = templates_dir(base_dir);
    let mut rows: Vec<CaptionTemplateRow> = Vec::new();
    if let Ok(rd) = fs::read_dir(&dir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let id = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let Ok(txt) = fs::read_to_string(&p) else {
                continue;
            };
            let Ok(v) = serde_json::from_str::<Value>(&txt) else {
                continue;
            };
            let mut row = tpl_value_to_row(&v, &id, false);
            row.id = id;
            rows.push(row);
        }
    }
    if let Some(pdir) = presets_dir {
        if pdir.is_dir() {
            if let Ok(rd) = fs::read_dir(pdir) {
                for ent in rd.flatten() {
                    let p = ent.path();
                    if p.extension().and_then(|e| e.to_str()) != Some("textpreset") {
                        continue;
                    }
                    let stem = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    if stem.is_empty() {
                        continue;
                    }
                    let Ok(txt) = fs::read_to_string(&p) else {
                        continue;
                    };
                    let Ok(v) = serde_json::from_str::<Value>(&txt) else {
                        continue;
                    };
                    if let Some(tpl) = convert_textpreset_to_tpl(&stem, &v) {
                        rows.push(tpl_value_to_row(&tpl, &format!("ccpreset:{}", stem), true));
                    }
                }
            }
        }
    }
    rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into())
}

pub fn list_templates_json(base_dir: &Path) -> String {
    list_templates_json_with_presets(base_dir, capcut_online_presets_dir().as_deref())
}

fn resolve_text_id(draft: &Value, seg_mid: &str) -> String {
    if let Some(tts) = draft.pointer("/materials/text_templates").and_then(|v| v.as_array()) {
        for tt in tts {
            if tt.get("id").and_then(|x| x.as_str()) == Some(seg_mid) {
                if let Some(tid) = tt.pointer("/text_info_resources/0/text_material_id").and_then(|x| x.as_str()) {
                    return tid.to_string();
                }
            }
        }
    }
    seg_mid.to_string()
}

fn freshest_draft_path(project_dir: &Path) -> PathBuf {
    let mut best = project_dir.join("draft_content.json");
    let mut best_t = fs::metadata(&best).and_then(|m| m.modified()).ok();
    let tl_root = project_dir.join("Timelines");
    if let Ok(rd) = fs::read_dir(&tl_root) {
        for ent in rd.flatten() {
            let cand = ent.path().join("draft_content.json");
            if !cand.is_file() {
                continue;
            }
            let mt = fs::metadata(&cand).and_then(|m| m.modified()).ok();
            let newer = match (best_t, mt) {
                (None, Some(_)) => true,
                (Some(a), Some(b)) => b > a,
                _ => false,
            };
            if newer {
                best = cand;
                best_t = mt;
            }
        }
    }
    best
}

pub fn sync_timeline_copies(project_dir: &Path, data: &[u8]) -> usize {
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

pub fn save_template_from_project(
    base_dir: &Path,
    name: &str,
    project_name: &str,
    project_dir: &Path,
    include_anim: bool,
) -> Result<(String, String), String> {
    let dc_path = freshest_draft_path(project_dir);
    let raw = fs::read_to_string(&dc_path)
        .map_err(|e| format!("Could not read draft_content.json: {}", e))?;
    let draft: Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid draft JSON: {}", e))?;

    let texts = draft
        .pointer("/materials/texts")
        .and_then(|v| v.as_array())
        .ok_or("No captions or text clips found in project")?;
    if texts.is_empty() {
        return Err("No captions or text clips found in project".into());
    }

    let anims = draft
        .pointer("/materials/material_animations")
        .and_then(|v| v.as_array());

    let mut chosen: Option<(&Value, Option<&Value>, Option<&Value>)> = None;
    let mut fallback: Option<(&Value, Option<&Value>, Option<&Value>)> = None;

    if let Some(tracks) = draft.get("tracks").and_then(|v| v.as_array()) {
        for tr in tracks {
            if tr.get("type").and_then(|v| v.as_str()) != Some("text") {
                continue;
            }
            let Some(segs) = tr.get("segments").and_then(|v| v.as_array()) else {
                continue;
            };
            for seg in segs {
                let Some(seg_mid) = seg.get("material_id").and_then(|v| v.as_str()) else {
                    continue;
                };
                let mid = resolve_text_id(&draft, seg_mid);
                let Some(t_obj) = texts.iter().find(|t| t.get("id").and_then(|x| x.as_str()) == Some(mid.as_str())) else {
                    continue;
                };
                let mut found_anim: Option<&Value> = None;
                if let (Some(a_arr), Some(refs)) = (anims, seg.get("extra_material_refs").and_then(|v| v.as_array())) {
                    for r in refs {
                        let Some(rid) = r.as_str() else { continue };
                        if let Some(ma) = a_arr.iter().find(|a| a.get("id").and_then(|x| x.as_str()) == Some(rid)) {
                            if let Some(al) = ma.get("animations").and_then(|v| v.as_array()) {
                                if let Some(first_a) = al.first() {
                                    found_anim = Some(first_a);
                                    break;
                                }
                            }
                        }
                    }
                }
                let tc_low = t_obj.get("text_color").and_then(|x| x.as_str()).unwrap_or("").to_lowercase();
                let is_styled = (!tc_low.is_empty() && tc_low != "#ffffff" && tc_low != "#ffffffff")
                    || t_obj.get("border_width").and_then(|x| x.as_f64()).unwrap_or(0.0) > 0.0;
                let is_caption_anim = found_anim
                    .and_then(|a| a.get("type"))
                    .and_then(|x| x.as_str())
                    .map(|s| s == "caption")
                    .unwrap_or(false);
                if is_caption_anim && is_styled {
                    chosen = Some((t_obj, found_anim, seg.get("clip")));
                    break;
                }
                if is_caption_anim && chosen.is_none() {
                    chosen = Some((t_obj, found_anim, seg.get("clip")));
                } else if found_anim.is_some() && chosen.is_none() {
                    chosen = Some((t_obj, found_anim, seg.get("clip")));
                } else if is_styled && fallback.is_none() {
                    fallback = Some((t_obj, found_anim, seg.get("clip")));
                }
                if fallback.is_none() {
                    fallback = Some((t_obj, found_anim, seg.get("clip")));
                }
            }
            if let Some((co, Some(ca), _)) = chosen {
                let tc_low = co.get("text_color").and_then(|x| x.as_str()).unwrap_or("").to_lowercase();
                let styled = !tc_low.is_empty() && tc_low != "#ffffff" && tc_low != "#ffffffff";
                if ca.get("type").and_then(|x| x.as_str()) == Some("caption") && styled {
                    break;
                }
            }
        }
    }

    let (t_obj, anim_opt, clip_opt) = chosen
        .or(fallback)
        .unwrap_or((&texts[0], None, None));

    let content_raw = t_obj.get("content").and_then(|v| v.as_str()).unwrap_or("{}");
    let content_json: Value = serde_json::from_str(content_raw).unwrap_or_else(|_| json!({}));
    let style0 = content_json
        .get("styles")
        .and_then(|v| v.as_array())
        .and_then(|a| a.first())
        .cloned()
        .unwrap_or_else(|| json!({}));

    let keep_keys = [
        "text_color",
        "text_alpha",
        "global_alpha",
        "font_size",
        "font_path",
        "font_title",
        "font_name",
        "font_id",
        "font_resource_id",
        "fonts",
        "border_alpha",
        "border_color",
        "border_width",
        "border_mode",
        "bold_width",
        "italic_degree",
        "line_spacing",
        "letter_spacing",
        "use_effect_default_color",
        "check_flag",
        "alignment",
        "force_apply_line_max_width",
        "line_max_width",
        "has_shadow",
        "shadow_color",
        "shadow_alpha",
        "shadow_smoothing",
        "shadow_distance",
        "shadow_angle",
        "shadow_point",
        "background_color",
        "background_alpha",
        "background_style",
        "background_round_radius",
        "background_width",
        "background_height",
        "background_horizontal_offset",
        "background_vertical_offset",
    ];
    let mut text_props = serde_json::Map::new();
    for k in keep_keys {
        if let Some(val) = t_obj.get(k) {
            text_props.insert(k.to_string(), val.clone());
        }
    }

    let clean_name = name.trim();
    let display_name = if clean_name.is_empty() {
        format!("{} Caption", project_name)
    } else {
        clean_name.to_string()
    };
    let mut id = slugify(&display_name);
    let dir = templates_dir(base_dir);
    let _ = fs::create_dir_all(&dir);
    let mut out_path = dir.join(format!("{}.json", id));
    if out_path.exists() {
        let mut n = 2u32;
        while dir.join(format!("{}_{}.json", id, n)).exists() {
            n += 1;
        }
        id = format!("{}_{}", id, n);
        out_path = dir.join(format!("{}.json", id));
    }

    let tpl = json!({
        "id": id,
        "name": display_name,
        "source_project": project_name,
        "style": style0,
        "text_props": text_props,
        "animation": if include_anim { anim_opt.cloned().unwrap_or(Value::Null) } else { Value::Null },
        "clip_scale": clip_opt.and_then(|c| c.get("scale")).cloned().unwrap_or(Value::Null),
        "clip_transform": clip_opt.and_then(|c| c.get("transform")).cloned().unwrap_or_else(|| json!({"x": 0.0, "y": -0.73})),
    });

    let serialized = serde_json::to_string_pretty(&tpl).map_err(|e| format!("Serialize error: {}", e))?;
    fs::write(&out_path, serialized).map_err(|e| format!("Write failed: {}", e))?;
    Ok((id, display_name))
}

pub fn delete_template(base_dir: &Path, id: &str) -> Result<(), String> {
    let safe_id = id.trim();
    if safe_id.starts_with("ccpreset:") {
        return Err("Delete CapCut presets in Text -> Yours -> Presets".into());
    }
    if safe_id.is_empty() || safe_id.contains('\\') || safe_id.contains('/') || safe_id.contains("..") {
        return Err("Invalid template id".into());
    }
    let p = templates_dir(base_dir).join(format!("{}.json", safe_id));
    if p.is_file() {
        fs::remove_file(&p).map_err(|e| format!("Delete failed: {}", e))?;
    }
    Ok(())
}

pub fn apply_template_to_file_with_presets(
    base_dir: &Path,
    presets_dir: Option<&Path>,
    tpl_id: &str,
    project_dir: &Path,
    out_path_override: Option<&Path>,
    include_anim: bool,
) -> Result<usize, String> {
    let safe_id = tpl_id.trim();
    if safe_id.is_empty() {
        return Err("Invalid template id".into());
    }
    let tpl: Value = if let Some(stem) = safe_id.strip_prefix("ccpreset:") {
        if stem.is_empty() || stem.contains('\\') || stem.contains('/') || stem.contains("..") {
            return Err("Invalid template id".into());
        }
        let pdir = presets_dir.ok_or("CapCut presets folder not found")?;
        let ppath = pdir.join(format!("{}.textpreset", stem));
        let ptxt = fs::read_to_string(&ppath)
            .map_err(|e| format!("Preset not found: {}", e))?;
        let pval: Value = serde_json::from_str(&ptxt)
            .map_err(|e| format!("Invalid preset JSON: {}", e))?;
        convert_textpreset_to_tpl(stem, &pval).ok_or("Invalid CapCut preset")?
    } else {
        if safe_id.contains('\\') || safe_id.contains('/') || safe_id.contains("..") {
            return Err("Invalid template id".into());
        }
        let tpl_path = templates_dir(base_dir).join(format!("{}.json", safe_id));
        let tpl_txt = fs::read_to_string(&tpl_path)
            .map_err(|e| format!("Template not found: {}", e))?;
        serde_json::from_str(&tpl_txt)
            .map_err(|e| format!("Invalid template JSON: {}", e))?
    };

    let dc_path = freshest_draft_path(project_dir);
    let root_dc_path = project_dir.join("draft_content.json");
    let raw = fs::read_to_string(&dc_path)
        .map_err(|e| format!("Could not read draft_content.json: {}", e))?;
    let mut draft: Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid draft JSON: {}", e))?;

    let bak_path = project_dir.join("draft_content.json.captify_bak");
    let _ = fs::copy(&dc_path, &bak_path);

    let tpl_style = tpl.get("style").cloned().unwrap_or_else(|| json!({}));
    let tpl_props = tpl.get("text_props").and_then(|v| v.as_object()).cloned();
    let tpl_scale = tpl.get("clip_scale").filter(|v| v.is_object()).cloned();
    let tpl_transform = tpl.get("clip_transform").filter(|v| v.is_object()).cloned();
    let tpl_anim = if include_anim {
        tpl.get("animation").filter(|v| v.is_object()).cloned()
    } else {
        None
    };

    let subtitle_ids: std::collections::HashSet<String> = draft
        .pointer("/materials/texts")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter(|t| t.get("type").and_then(|x| x.as_str()) == Some("subtitle"))
                .filter_map(|t| t.get("id").and_then(|x| x.as_str()).map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let filter_subtitles = !subtitle_ids.is_empty();

    let mut targets: Vec<(String, String, Vec<String>, i64)> = Vec::new();
    if let Some(tracks) = draft.get("tracks").and_then(|v| v.as_array()) {
        for tr in tracks {
            if tr.get("type").and_then(|v| v.as_str()) != Some("text") {
                continue;
            }
            if let Some(segs) = tr.get("segments").and_then(|v| v.as_array()) {
                for seg in segs {
                    let Some(seg_mid) = seg.get("material_id").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let mid = resolve_text_id(&draft, seg_mid);
                    if filter_subtitles && !subtitle_ids.contains(&mid) {
                        continue;
                    }
                    let sid = seg.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let refs = seg
                        .get("extra_material_refs")
                        .and_then(|v| v.as_array())
                        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                        .unwrap_or_default();
                    let dur = seg
                        .pointer("/target_timerange/duration")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(1_500_000);
                    targets.push((sid, mid, refs, dur));
                }
            }
        }
    }

    if targets.is_empty() {
        return Err("No captions found in this project".into());
    }

    let mut applied = 0usize;
    let mut anim_updates: Vec<(String, Vec<String>, i64)> = Vec::new();

    if let Some(texts) = draft.pointer_mut("/materials/texts").and_then(|v| v.as_array_mut()) {
        for (sid, mid, refs, dur) in &targets {
            if let Some(t_obj) = texts.iter_mut().find(|t| t.get("id").and_then(|x| x.as_str()) == Some(mid.as_str())) {
                if let Some(map) = t_obj.as_object_mut() {
                    let c_raw = map.get("content").and_then(|v| v.as_str()).unwrap_or("{}");
                    let mut c_val: Value = serde_json::from_str(c_raw).unwrap_or_else(|_| json!({}));
                    let text_len = c_val
                        .get("text")
                        .and_then(|v| v.as_str())
                        .map(|s| s.chars().count())
                        .unwrap_or(0);
                    let mut new_st = tpl_style.clone();
                    if let Some(st_map) = new_st.as_object_mut() {
                        st_map.insert("range".into(), json!([0, text_len]));
                    }
                    if let Some(cm) = c_val.as_object_mut() {
                        cm.insert("styles".into(), json!([new_st]));
                    }
                    if let Ok(cs) = serde_json::to_string(&c_val) {
                        map.insert("content".into(), Value::String(cs));
                    }
                    if let Some(ref props) = tpl_props {
                        for (k, v) in props {
                            map.insert(k.clone(), v.clone());
                        }
                        if props.contains_key("text_color") {
                            map.insert("use_effect_default_color".into(), Value::Bool(false));
                        }
                        if props.get("font_path").and_then(|v| v.as_str()).map(|s| !s.is_empty()).unwrap_or(false)
                            && !props.contains_key("fonts")
                        {
                            map.insert("fonts".into(), json!([]));
                        }
                    } else if tpl_style.pointer("/fill/content/solid/color").is_some() {
                        map.insert("use_effect_default_color".into(), Value::Bool(false));
                    }
                    anim_updates.push((sid.clone(), refs.clone(), *dur));
                    applied += 1;
                }
            }
        }
    }

    let mut new_refs: Vec<(String, String)> = Vec::new();
    if let Some(anims) = draft.pointer_mut("/materials/material_animations").and_then(|v| v.as_array_mut()) {
        if let Some(base_anim) = tpl_anim {
            for (idx, (sid, refs, dur)) in anim_updates.into_iter().enumerate() {
                let mut na = base_anim.clone();
                if let Some(am) = na.as_object_mut() {
                    am.insert("start".into(), json!(0));
                    am.insert("duration".into(), json!(dur));
                }
                let mut matched = false;
                for rid in &refs {
                    if let Some(ma) = anims.iter_mut().find(|a| a.get("id").and_then(|x| x.as_str()) == Some(rid.as_str())) {
                        if let Some(mm) = ma.as_object_mut() {
                            mm.insert("animations".into(), json!([na.clone()]));
                            matched = true;
                            break;
                        }
                    }
                }
                if !matched {
                    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
                    let nid = format!("CAPTIFY-ANIM-{:X}-{}", ts, idx);
                    anims.push(json!({
                        "id": nid.clone(),
                        "type": "sticker_animation",
                        "animations": [na],
                        "multi_language_current": "none"
                    }));
                    if !sid.is_empty() {
                        new_refs.push((sid, nid));
                    }
                }
            }
        } else {
            for (_sid, refs, _dur) in anim_updates {
                for rid in &refs {
                    if let Some(ma) = anims.iter_mut().find(|a| a.get("id").and_then(|x| x.as_str()) == Some(rid.as_str())) {
                        if let Some(mm) = ma.as_object_mut() {
                            mm.insert("animations".into(), json!([]));
                        }
                    }
                }
            }
        }
    }

    let target_sids: std::collections::HashSet<String> = targets.iter().map(|t| t.0.clone()).collect();
    if !new_refs.is_empty() || tpl_scale.is_some() || tpl_transform.is_some() {
        if let Some(tracks) = draft.get_mut("tracks").and_then(|v| v.as_array_mut()) {
            for tr in tracks {
                if tr.get("type").and_then(|v| v.as_str()) != Some("text") {
                    continue;
                }
                if let Some(segs) = tr.get_mut("segments").and_then(|v| v.as_array_mut()) {
                    for seg in segs {
                        let sid = seg.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        if !target_sids.contains(&sid) {
                            continue;
                        }
                        if tpl_scale.is_some() || tpl_transform.is_some() {
                            if let Some(seg_obj) = seg.as_object_mut() {
                                if !seg_obj.get("clip").map(|c| c.is_object()).unwrap_or(false) {
                                    seg_obj.insert("clip".into(), json!({}));
                                }
                                if let Some(clip_obj) = seg_obj.get_mut("clip").and_then(|c| c.as_object_mut()) {
                                    if let Some(ref sc) = tpl_scale {
                                        clip_obj.insert("scale".into(), sc.clone());
                                    }
                                    if let Some(ref tf) = tpl_transform {
                                        clip_obj.insert("transform".into(), tf.clone());
                                    }
                                }
                            }
                        }
                        for (want_sid, nid) in &new_refs {
                            if sid == *want_sid {
                                if let Some(arr) = seg.get_mut("extra_material_refs").and_then(|v| v.as_array_mut()) {
                                    arr.push(Value::String(nid.clone()));
                                } else if let Some(obj) = seg.as_object_mut() {
                                    obj.insert("extra_material_refs".into(), json!([nid]));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    upgrade_local_subtitles_in_draft(&mut draft);

    let out_str = serde_json::to_string(&draft).map_err(|e| format!("Serialize error: {}", e))?;
    let out_bytes = out_str.as_bytes();
    if let Some(dst) = out_path_override {
        fs::write(dst, out_bytes).map_err(|e| format!("Write failed: {}", e))?;
    } else {
        fs::write(&root_dc_path, out_bytes).map_err(|e| format!("Write failed: {}", e))?;
        sync_timeline_copies(project_dir, out_bytes);
    }
    Ok(applied)
}

fn build_word_timings(text: &str, dur_ms: i64) -> (Vec<i64>, Vec<i64>, Vec<String>) {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return (Vec::new(), Vec::new(), Vec::new());
    }
    let total_ms = dur_ms.max(100);
    let weights: Vec<usize> = words.iter().map(|w| w.chars().count().max(1)).collect();
    let total_w: usize = weights.iter().sum::<usize>().max(1);

    let mut starts: Vec<i64> = Vec::with_capacity(words.len() * 2);
    let mut ends: Vec<i64> = Vec::with_capacity(words.len() * 2);
    let mut tokens: Vec<String> = Vec::with_capacity(words.len() * 2);

    let mut cursor = 0i64;
    let mut w_acc = 0usize;
    for (idx, word) in words.iter().enumerate() {
        if idx > 0 {
            starts.push(cursor);
            ends.push(cursor);
            tokens.push(" ".to_string());
        }
        w_acc += weights[idx];
        let next_end = if idx + 1 == words.len() {
            total_ms
        } else {
            let prop = (total_ms * w_acc as i64) / total_w as i64;
            prop.max(cursor).min(total_ms)
        };
        starts.push(cursor);
        ends.push(next_end);
        tokens.push((*word).to_string());
        cursor = next_end;
    }

    (starts, ends, tokens)
}

fn upgrade_local_subtitles_in_draft(draft: &mut Value) -> usize {
    let mut seg_times: std::collections::HashMap<String, (i64, i64)> = std::collections::HashMap::new();
    if let Some(tracks) = draft.get("tracks").and_then(|v| v.as_array()) {
        for tr in tracks {
            if tr.get("type").and_then(|v| v.as_str()) != Some("text") {
                continue;
            }
            if let Some(segs) = tr.get("segments").and_then(|v| v.as_array()) {
                for seg in segs {
                    let Some(seg_mid) = seg.get("material_id").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let mid = resolve_text_id(draft, seg_mid);
                    let start_ms = seg
                        .pointer("/target_timerange/start")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0)
                        / 1000;
                    let dur_ms = seg
                        .pointer("/target_timerange/duration")
                        .and_then(|v| v.as_i64())
                        .unwrap_or(1_500_000)
                        / 1000;
                    seg_times.insert(mid, (start_ms, dur_ms.max(100)));
                }
            }
        }
    }

    let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let task_id = format!("captify_srt_{:x}_8_0", ts.as_secs());
    let fallback_group = format!("en-US_{}", ts.as_millis());
    let mut utterances: Vec<Value> = Vec::new();
    let mut upgraded = 0usize;

    if let Some(texts) = draft.pointer_mut("/materials/texts").and_then(|v| v.as_array_mut()) {
        for t_obj in texts.iter_mut() {
            let Some(map) = t_obj.as_object_mut() else {
                continue;
            };
            if map.get("type").and_then(|v| v.as_str()) != Some("subtitle") {
                continue;
            }
            let add_type = map.get("add_type").and_then(|v| v.as_i64()).unwrap_or(0);
            let words_empty = map
                .get("words")
                .and_then(|w| w.get("text"))
                .and_then(|a| a.as_array())
                .map(|a| a.is_empty())
                .unwrap_or(true);
            let rec_task_empty = map
                .get("recognize_task_id")
                .and_then(|v| v.as_str())
                .map(|s| s.is_empty())
                .unwrap_or(true);
            let group_id = map.get("group_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let is_import_group = group_id.starts_with("import_");
            if add_type == 1 && !words_empty && !rec_task_empty && !is_import_group {
                continue;
            }

            let tid = map.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let (seg_start_ms, seg_dur_ms) = seg_times.get(&tid).copied().unwrap_or((0, 1500));
            let c_raw = map.get("content").and_then(|v| v.as_str()).unwrap_or("{}");
            let c_val: Value = serde_json::from_str(c_raw).unwrap_or_else(|_| json!({}));
            let plain_text = c_val
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();

            let (starts, ends, tokens) = if words_empty && !plain_text.trim().is_empty() {
                let built = build_word_timings(&plain_text, seg_dur_ms);
                map.insert(
                    "words".into(),
                    json!({
                        "start_time": built.0,
                        "end_time": built.1,
                        "text": built.2
                    }),
                );
                map.insert(
                    "current_words".into(),
                    json!({
                        "start_time": [],
                        "end_time": [],
                        "text": []
                    }),
                );
                map.insert("is_words_linear".into(), Value::Bool(false));
                built
            } else {
                let s = map
                    .get("words")
                    .and_then(|w| w.get("start_time"))
                    .and_then(|a| a.as_array())
                    .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
                    .unwrap_or_default();
                let e = map
                    .get("words")
                    .and_then(|w| w.get("end_time"))
                    .and_then(|a| a.as_array())
                    .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
                    .unwrap_or_default();
                let tk = map
                    .get("words")
                    .and_then(|w| w.get("text"))
                    .and_then(|a| a.as_array())
                    .map(|a| a.iter().filter_map(|x| x.as_str().map(|z| z.to_string())).collect())
                    .unwrap_or_default();
                (s, e, tk)
            };

            map.insert("add_type".into(), json!(1));
            let lang_empty = map
                .get("language")
                .and_then(|v| v.as_str())
                .map(|s| s.is_empty())
                .unwrap_or(true);
            if lang_empty {
                map.insert("language".into(), json!("en-US"));
            }
            if rec_task_empty {
                map.insert("recognize_task_id".into(), json!(task_id.clone()));
            }
            let rec_txt_empty = map
                .get("recognize_text")
                .and_then(|v| v.as_str())
                .map(|s| s.is_empty())
                .unwrap_or(true);
            if rec_txt_empty {
                map.insert("recognize_text".into(), json!(plain_text.clone()));
            }
            if group_id.is_empty() {
                map.insert("group_id".into(), json!(fallback_group.clone()));
            } else if let Some(rest) = group_id.strip_prefix("import_") {
                map.insert("group_id".into(), json!(format!("en-US_{}", rest)));
            }

            if !plain_text.trim().is_empty() {
                let mut u_words: Vec<Value> = Vec::with_capacity(tokens.len());
                for i in 0..tokens.len() {
                    let ws = starts.get(i).copied().unwrap_or(0) + seg_start_ms;
                    let we = ends.get(i).copied().unwrap_or(0) + seg_start_ms;
                    u_words.push(json!({
                        "start_time": ws,
                        "end_time": we,
                        "text": tokens[i]
                    }));
                }
                utterances.push(json!({
                    "start_time": seg_start_ms,
                    "end_time": seg_start_ms + seg_dur_ms,
                    "text": plain_text,
                    "words": u_words
                }));
            }
            upgraded += 1;
        }
    }

    if upgraded > 0 && !utterances.is_empty() {
        utterances.sort_by_key(|u| u.get("start_time").and_then(|v| v.as_i64()).unwrap_or(0));
        let content_str = serde_json::to_string(&json!({
            "attribute": {
                "extra": {
                    "language": "en-US"
                }
            },
            "utterances": utterances
        }))
        .unwrap_or_else(|_| "{}".into());

        if let Some(root_obj) = draft.as_object_mut() {
            if !root_obj.get("config").map(|c| c.is_object()).unwrap_or(false) {
                root_obj.insert("config".into(), json!({}));
            }
            if let Some(cfg_obj) = root_obj.get_mut("config").and_then(|c| c.as_object_mut()) {
                if !cfg_obj
                    .get("subtitle_taskinfo")
                    .map(|a| a.is_array())
                    .unwrap_or(false)
                {
                    cfg_obj.insert("subtitle_taskinfo".into(), json!([]));
                }
                if let Some(arr) = cfg_obj
                    .get_mut("subtitle_taskinfo")
                    .and_then(|a| a.as_array_mut())
                {
                    arr.push(json!({
                        "id": task_id,
                        "type": 10,
                        "language": "en-US",
                        "content": content_str,
                        "remove_invalid_task_id": "",
                        "ai_accurate_recognize_enable": false,
                        "supplies_commit_id": "",
                        "is_local_asr": false
                    }));
                }
            }
        }
    }

    upgraded
}

pub fn unlock_local_captions_in_file(
    project_dir: &Path,
    out_path_override: Option<&Path>,
) -> Result<usize, String> {
    let dc_path = freshest_draft_path(project_dir);
    let root_dc_path = project_dir.join("draft_content.json");
    let raw = fs::read_to_string(&dc_path)
        .map_err(|e| format!("Could not read draft_content.json: {}", e))?;
    let mut draft: Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid draft JSON: {}", e))?;

    let bak_path = project_dir.join("draft_content.json.captify_bak");
    let _ = fs::copy(&dc_path, &bak_path);

    let upgraded = upgrade_local_subtitles_in_draft(&mut draft);
    if upgraded == 0 {
        return Err("No local captions to unlock (already unlocked or no captions)".into());
    }

    let out_str = serde_json::to_string(&draft).map_err(|e| format!("Serialize error: {}", e))?;
    let out_bytes = out_str.as_bytes();
    if let Some(dst) = out_path_override {
        fs::write(dst, out_bytes).map_err(|e| format!("Write failed: {}", e))?;
    } else {
        fs::write(&root_dc_path, out_bytes).map_err(|e| format!("Write failed: {}", e))?;
        sync_timeline_copies(project_dir, out_bytes);
    }
    Ok(upgraded)
}

pub fn apply_template_to_file(
    base_dir: &Path,
    tpl_id: &str,
    project_dir: &Path,
    out_path_override: Option<&Path>,
    include_anim: bool,
) -> Result<usize, String> {
    apply_template_to_file_with_presets(
        base_dir,
        capcut_online_presets_dir().as_deref(),
        tpl_id,
        project_dir,
        out_path_override,
        include_anim,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_and_applies_capcut_textpreset() {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp = env::temp_dir().join(format!("captify_tpl_test_{}", ts));
        let base_dir = tmp.join("base");
        let presets_dir = tmp.join("presets");
        let proj_dir = tmp.join("proj");
        let tl_dir = proj_dir.join("Timelines").join("TL1");
        let patch_dir = tl_dir.join("attachment").join("patch");
        fs::create_dir_all(&base_dir).unwrap();
        fs::create_dir_all(&presets_dir).unwrap();
        fs::create_dir_all(&patch_dir).unwrap();

        let preset_json = json!({
            "content": "example exactly",
            "name": "Text presets1",
            "resources": [{
                "file_path": "C:/WINDOWS/Fonts/trebucbi.ttf",
                "panel": "fonts",
                "resource_id": ""
            }],
            "style": {
                "alignment": 1,
                "border_color": "#000000",
                "border_item_checked": true,
                "border_width": 0.05999999865889549,
                "color": "#e10000",
                "font_name": "Trebuchet MS Bold Italic",
                "font_resource_id": "",
                "font_size": 9.5,
                "frame_item_checked": false,
                "global_alpha": 0.8787185354691076,
                "has_bold_width": false,
                "has_underline": false,
                "italic_degree": 0,
                "letter_spacing": 0.0,
                "line_spacing": 0.02,
                "position_size_checked": true,
                "scale_x": 1.0,
                "scale_y": 1.0,
                "shadow_alpha": 0.8855835199356079,
                "shadow_angle": -29.0,
                "shadow_checked": true,
                "shadow_color": "#000000",
                "shadow_diffuse": 0.0,
                "shadow_distance": 5.542042255401611,
                "shadow_smoothing": 0.4381919838488102,
                "text_alpha": 1.0,
                "transform_x": 0.0,
                "transform_y": -0.73
            },
            "type": 1,
            "version": 6
        });
        let stem = "7691769228130549761Text presets1";
        fs::write(
            presets_dir.join(format!("{}.textpreset", stem)),
            serde_json::to_string(&preset_json).unwrap(),
        )
        .unwrap();

        let listed_str = list_templates_json_with_presets(&base_dir, Some(&presets_dir));
        let listed: Vec<CaptionTemplateRow> = serde_json::from_str(&listed_str).unwrap();
        let row = listed
            .iter()
            .find(|r| r.id == format!("ccpreset:{}", stem))
            .expect("preset row missing");
        assert!(row.is_capcut_preset);
        assert_eq!(row.text_color, "#e10000");
        assert!(row.bold);
        assert!(row.italic);
        assert!(!row.has_anim);

        let content_obj = json!({
            "text": "hello world",
            "styles": [{ "range": [0, 11], "size": 5.0 }]
        });
        let draft_obj = json!({
            "materials": {
                "texts": [{
                    "id": "T1",
                    "text_color": "#ffffff",
                    "use_effect_default_color": true,
                    "content": serde_json::to_string(&content_obj).unwrap()
                }],
                "material_animations": [{
                    "id": "A1",
                    "type": "sticker_animation",
                    "animations": [{
                        "type": "caption",
                        "resource_id": "7366616094850683409"
                    }]
                }]
            },
            "tracks": [{
                "type": "text",
                "segments": [{
                    "id": "S1",
                    "material_id": "T1",
                    "extra_material_refs": ["A1"],
                    "target_timerange": { "duration": 2000000 },
                    "clip": {
                        "scale": { "x": 1.0, "y": 1.0 },
                        "transform": { "x": 0.0, "y": 0.0 }
                    }
                }]
            }]
        });
        let draft_str = serde_json::to_string(&draft_obj).unwrap();
        fs::write(proj_dir.join("draft_content.json"), &draft_str).unwrap();
        fs::write(tl_dir.join("draft_content.json"), &draft_str).unwrap();
        let mini_patch = patch_dir.join("mini_draft.json");
        fs::write(&mini_patch, "{}").unwrap();

        let applied = apply_template_to_file_with_presets(
            &base_dir,
            Some(&presets_dir),
            &format!("ccpreset:{}", stem),
            &proj_dir,
            None,
            false,
        )
        .unwrap();
        assert_eq!(applied, 1);
        assert!(!mini_patch.exists());

        for path in [
            proj_dir.join("draft_content.json"),
            tl_dir.join("draft_content.json"),
        ] {
            let out: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            let t0 = &out["materials"]["texts"][0];
            assert_eq!(t0["text_color"], "#e10000");
            assert_eq!(t0["font_path"], "C:/WINDOWS/Fonts/trebucbi.ttf");
            assert_eq!(t0["border_alpha"], 1.0);
            assert!((t0["border_width"].as_f64().unwrap() - 0.06).abs() < 0.001);
            assert_eq!(t0["has_shadow"], true);
            assert!((t0["global_alpha"].as_f64().unwrap() - 0.8787185354691076).abs() < 0.001);
            assert_eq!(t0["use_effect_default_color"], false);
            assert_eq!(t0["check_flag"], 47);

            let c: Value = serde_json::from_str(t0["content"].as_str().unwrap()).unwrap();
            let s0 = &c["styles"][0];
            assert_eq!(s0["range"], json!([0, 11]));
            assert!(s0["strokes"].as_array().map(|a| !a.is_empty()).unwrap_or(false));
            assert!(s0["shadows"].as_array().map(|a| !a.is_empty()).unwrap_or(false));

            let seg = &out["tracks"][0]["segments"][0];
            assert_eq!(seg["clip"]["transform"]["y"], -0.73);
            assert_eq!(seg["clip"]["scale"]["x"], 1.0);

            let anims = out["materials"]["material_animations"][0]["animations"]
                .as_array()
                .unwrap();
            assert!(anims.is_empty());
        }

        assert!(delete_template(&base_dir, &format!("ccpreset:{}", stem)).is_err());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn unlocks_local_srt_captions() {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let tmp = env::temp_dir().join(format!("captify_srt_unlock_{}", ts));
        let base_dir = tmp.join("base");
        let presets_dir = tmp.join("presets");
        let proj_dir = tmp.join("proj");
        let tl_dir = proj_dir.join("Timelines").join("TL1");
        fs::create_dir_all(&base_dir).unwrap();
        fs::create_dir_all(&presets_dir).unwrap();
        fs::create_dir_all(&tl_dir).unwrap();

        let preset_json = json!({
            "content": "example",
            "name": "Text presets1",
            "resources": [{
                "file_path": "C:/WINDOWS/Fonts/trebucbi.ttf",
                "panel": "fonts",
                "resource_id": ""
            }],
            "style": {
                "alignment": 1,
                "border_color": "#000000",
                "border_item_checked": true,
                "border_width": 0.06,
                "color": "#e10000",
                "font_name": "Trebuchet MS Bold Italic",
                "font_size": 9.5,
                "position_size_checked": true,
                "scale_x": 1.0,
                "scale_y": 1.0,
                "transform_x": 0.0,
                "transform_y": -0.73
            },
            "type": 1,
            "version": 6
        });
        let stem = "7691769228130549761Text presets1";
        fs::write(
            presets_dir.join(format!("{}.textpreset", stem)),
            serde_json::to_string(&preset_json).unwrap(),
        )
        .unwrap();

        let draft_obj = json!({
            "config": {
                "subtitle_taskinfo": []
            },
            "materials": {
                "texts": [
                    {
                        "id": "SUB1",
                        "type": "subtitle",
                        "add_type": 2,
                        "group_id": "import_1798405780448",
                        "language": "",
                        "recognize_task_id": "",
                        "recognize_text": "",
                        "words": { "start_time": [], "end_time": [], "text": [] },
                        "current_words": { "start_time": [], "end_time": [], "text": [] },
                        "is_words_linear": false,
                        "text_color": "#ffffff",
                        "content": serde_json::to_string(&json!({
                            "text": "Pidget got feathers",
                            "styles": [{ "range": [0, 19], "size": 5.0 }]
                        })).unwrap()
                    },
                    {
                        "id": "SUB2",
                        "type": "subtitle",
                        "add_type": 2,
                        "group_id": "import_1798405780448",
                        "language": "",
                        "recognize_task_id": "",
                        "recognize_text": "",
                        "words": { "start_time": [], "end_time": [], "text": [] },
                        "current_words": { "start_time": [], "end_time": [], "text": [] },
                        "is_words_linear": false,
                        "text_color": "#ffffff",
                        "content": serde_json::to_string(&json!({
                            "text": "King of sky",
                            "styles": [{ "range": [0, 11], "size": 5.0 }]
                        })).unwrap()
                    },
                    {
                        "id": "TXT1",
                        "type": "text",
                        "add_type": 0,
                        "group_id": "",
                        "language": "",
                        "recognize_task_id": "",
                        "recognize_text": "",
                        "words": { "start_time": [], "end_time": [], "text": [] },
                        "text_color": "#ffffff",
                        "content": serde_json::to_string(&json!({
                            "text": "Made",
                            "styles": [{ "range": [0, 4], "size": 5.0 }]
                        })).unwrap()
                    }
                ],
                "material_animations": []
            },
            "tracks": [
                {
                    "type": "text",
                    "segments": [
                        {
                            "id": "S1",
                            "material_id": "SUB1",
                            "extra_material_refs": [],
                            "target_timerange": { "start": 200000, "duration": 1800000 },
                            "clip": { "scale": { "x": 1.0, "y": 1.0 }, "transform": { "x": 0.0, "y": 0.0 } }
                        },
                        {
                            "id": "S2",
                            "material_id": "SUB2",
                            "extra_material_refs": [],
                            "target_timerange": { "start": 2500000, "duration": 1200000 },
                            "clip": { "scale": { "x": 1.0, "y": 1.0 }, "transform": { "x": 0.0, "y": 0.0 } }
                        }
                    ]
                },
                {
                    "type": "text",
                    "segments": [
                        {
                            "id": "S3",
                            "material_id": "TXT1",
                            "extra_material_refs": [],
                            "target_timerange": { "start": 3000000, "duration": 700000 },
                            "clip": { "scale": { "x": 0.8, "y": 0.8 }, "transform": { "x": 0.1, "y": -0.5 } }
                        }
                    ]
                }
            ]
        });
        let draft_str = serde_json::to_string(&draft_obj).unwrap();
        fs::write(proj_dir.join("draft_content.json"), &draft_str).unwrap();
        fs::write(tl_dir.join("draft_content.json"), &draft_str).unwrap();

        let upgraded = unlock_local_captions_in_file(&proj_dir, None).unwrap();
        assert_eq!(upgraded, 2);

        let out: Value = serde_json::from_str(&fs::read_to_string(proj_dir.join("draft_content.json")).unwrap()).unwrap();
        let texts = out["materials"]["texts"].as_array().unwrap();

        let sub1 = texts.iter().find(|t| t["id"] == "SUB1").unwrap();
        assert_eq!(sub1["add_type"], 1);
        assert_eq!(sub1["group_id"], "en-US_1798405780448");
        assert_eq!(sub1["language"], "en-US");
        assert!(!sub1["recognize_task_id"].as_str().unwrap().is_empty());
        assert_eq!(sub1["recognize_text"], "Pidget got feathers");
        let w_toks: Vec<&str> = sub1["words"]["text"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        assert_eq!(w_toks, vec!["Pidget", " ", "got", " ", "feathers"]);
        let w_st: Vec<i64> = sub1["words"]["start_time"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect();
        let w_en: Vec<i64> = sub1["words"]["end_time"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect();
        assert_eq!(w_st.first().copied().unwrap(), 0);
        assert_eq!(w_en.last().copied().unwrap(), 1800);
        for i in 0..w_st.len() {
            assert!(w_st[i] <= w_en[i]);
            if i > 0 {
                assert!(w_st[i] >= w_en[i - 1]);
            }
        }

        let sub2 = texts.iter().find(|t| t["id"] == "SUB2").unwrap();
        assert_eq!(sub2["add_type"], 1);
        assert_eq!(sub2["group_id"], "en-US_1798405780448");
        assert_eq!(sub2["words"]["end_time"].as_array().unwrap().last().unwrap().as_i64().unwrap(), 1200);

        let txt1 = texts.iter().find(|t| t["id"] == "TXT1").unwrap();
        assert_eq!(txt1["type"], "text");
        assert_eq!(txt1["add_type"], 0);
        assert!(txt1["words"]["text"].as_array().unwrap().is_empty());

        let ti = out["config"]["subtitle_taskinfo"].as_array().unwrap();
        assert_eq!(ti.len(), 1);
        assert_eq!(ti[0]["id"], sub1["recognize_task_id"]);
        let ti_c: Value = serde_json::from_str(ti[0]["content"].as_str().unwrap()).unwrap();
        assert_eq!(ti_c["utterances"].as_array().unwrap().len(), 2);

        let applied = apply_template_to_file_with_presets(
            &base_dir,
            Some(&presets_dir),
            &format!("ccpreset:{}", stem),
            &proj_dir,
            None,
            false,
        )
        .unwrap();
        assert_eq!(applied, 2);

        let out2: Value = serde_json::from_str(&fs::read_to_string(proj_dir.join("draft_content.json")).unwrap()).unwrap();
        let t2 = out2["materials"]["texts"].as_array().unwrap();
        assert_eq!(t2.iter().find(|t| t["id"] == "SUB1").unwrap()["text_color"], "#e10000");
        assert_eq!(t2.iter().find(|t| t["id"] == "SUB2").unwrap()["text_color"], "#e10000");
        assert_eq!(t2.iter().find(|t| t["id"] == "TXT1").unwrap()["text_color"], "#ffffff");
        assert_eq!(out2["tracks"][1]["segments"][0]["clip"]["transform"]["y"], -0.5);

        let _ = fs::remove_dir_all(&tmp);
    }
}
