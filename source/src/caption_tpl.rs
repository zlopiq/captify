use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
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
}

pub fn templates_dir(base_dir: &Path) -> PathBuf {
    base_dir.join("caption_templates")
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

pub fn list_templates_json(base_dir: &Path) -> String {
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
            let name = v.get("name").and_then(|x| x.as_str()).filter(|s| !s.is_empty()).unwrap_or(&id).to_string();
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
            let bold = tp.and_then(|o| o.get("bold_width")).and_then(|x| x.as_f64()).unwrap_or(0.0) > 0.0
                || font_path.to_lowercase().contains("b.ttf")
                || font_path.to_lowercase().contains("bi.ttf")
                || font_path.to_lowercase().contains("bold");
            let italic = tp.and_then(|o| o.get("italic_degree")).and_then(|x| x.as_i64()).unwrap_or(0) > 0
                || font_path.to_lowercase().contains("i.ttf")
                || font_path.to_lowercase().contains("bi.ttf")
                || font_path.to_lowercase().contains("italic");
            let anim_id = v
                .get("animation")
                .and_then(|a| a.get("resource_id"))
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let has_anim = !anim_id.is_empty();
            let source_project = v.get("source_project").and_then(|x| x.as_str()).unwrap_or("").to_string();
            rows.push(CaptionTemplateRow {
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
            });
        }
    }
    rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into())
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
        "background_color",
        "background_alpha",
        "background_style",
        "background_round_radius",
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
        "clip_transform": clip_opt.and_then(|c| c.get("transform")).cloned().unwrap_or_else(|| json!({"x": 0.0, "y": -0.73})),
    });

    let serialized = serde_json::to_string_pretty(&tpl).map_err(|e| format!("Serialize error: {}", e))?;
    fs::write(&out_path, serialized).map_err(|e| format!("Write failed: {}", e))?;
    Ok((id, display_name))
}

pub fn delete_template(base_dir: &Path, id: &str) -> Result<(), String> {
    let safe_id = id.trim();
    if safe_id.is_empty() || safe_id.contains('\\') || safe_id.contains('/') || safe_id.contains("..") {
        return Err("Invalid template id".into());
    }
    let p = templates_dir(base_dir).join(format!("{}.json", safe_id));
    if p.is_file() {
        fs::remove_file(&p).map_err(|e| format!("Delete failed: {}", e))?;
    }
    Ok(())
}

pub fn apply_template_to_file(
    base_dir: &Path,
    tpl_id: &str,
    project_dir: &Path,
    out_path_override: Option<&Path>,
    include_anim: bool,
) -> Result<usize, String> {
    let safe_id = tpl_id.trim();
    if safe_id.is_empty() || safe_id.contains('\\') || safe_id.contains('/') || safe_id.contains("..") {
        return Err("Invalid template id".into());
    }
    let tpl_path = templates_dir(base_dir).join(format!("{}.json", safe_id));
    let tpl_txt = fs::read_to_string(&tpl_path)
        .map_err(|e| format!("Template not found: {}", e))?;
    let tpl: Value = serde_json::from_str(&tpl_txt)
        .map_err(|e| format!("Invalid template JSON: {}", e))?;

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
    let tpl_anim = if include_anim {
        tpl.get("animation").filter(|v| v.is_object()).cloned()
    } else {
        None
    };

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

    if !new_refs.is_empty() {
        if let Some(tracks) = draft.get_mut("tracks").and_then(|v| v.as_array_mut()) {
            for tr in tracks {
                if tr.get("type").and_then(|v| v.as_str()) != Some("text") {
                    continue;
                }
                if let Some(segs) = tr.get_mut("segments").and_then(|v| v.as_array_mut()) {
                    for seg in segs {
                        let sid = seg.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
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
