use super::*;
use crate::store;
#[derive(Default)]
pub(super) struct Tools {
    pub open: bool,
    pub marked: HashSet<String>,
    anchor: String,
    tab: usize,
    source: String,
    start: String,
    end: String,
    min: String,
    max: String,
    pattern: String,
    active: Option<Filter>,
    message: String,
    confirm: Vec<String>,
    buffer: String,
    title: String,
    phrase: String,
    restore: bool,
    ocr: Option<mpsc::Receiver<Result<String, String>>>,
}
struct Filter {
    source: String,
    start: i64,
    end: i64,
    min: usize,
    max: usize,
    pattern: regex::Regex,
}
fn date(s: &str, default: i64) -> Result<i64, String> {
    if s.is_empty() {
        return Ok(default);
    }
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .ok()
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .and_then(|d| d.and_local_timezone(chrono::Local).earliest())
        .map(|d| d.timestamp_millis())
        .ok_or("日期格式应为 YYYY-MM-DD".into())
}
fn size(s: &str, default: usize) -> Result<usize, String> {
    if s.is_empty() {
        return Ok(default);
    }
    s.parse::<usize>()
        .ok()
        .and_then(|v| v.checked_mul(1024))
        .ok_or("大小请填写整数 KiB".into())
}
impl Tools {
    pub fn initial() -> Self {
        Self {
            open: std::env::var_os("CLIBO_DATA_DIR").is_some()
                && std::env::args().any(|s| s == "--smoke")
                && std::env::args().any(|s| s == "--tools"),
            ..Self::default()
        }
    }
    pub fn label(&self) -> String {
        if !self.marked.is_empty() {
            format!("已选 {}", self.marked.len())
        } else if self.active.is_some() {
            "筛选中".into()
        } else {
            "更多".into()
        }
    }
    pub fn select(&mut self, items: &[ClipView], index: usize, m: egui::Modifiers, previous: &str) {
        let id = &items[index].id;
        if m.shift {
            let a = items
                .iter()
                .position(|e| e.id == self.anchor)
                .or_else(|| items.iter().position(|e| e.id == previous))
                .unwrap_or(index);
            self.anchor = items[a].id.clone();
            if !m.command {
                self.marked.clear()
            }
            self.marked.extend(
                items[a.min(index)..=a.max(index)]
                    .iter()
                    .map(|e| e.id.clone()),
            );
        } else {
            self.anchor = id.clone();
            if m.command {
                if !self.marked.insert(id.clone()) {
                    self.marked.remove(id);
                }
            } else {
                self.marked.clear()
            }
        }
        self.confirm.clear();
    }
    fn compile(&self) -> Result<Filter, String> {
        let f = Filter {
            source: self.source.to_lowercase(),
            start: date(&self.start, i64::MIN)?,
            end: date(&self.end, i64::MAX)?,
            min: size(&self.min, 0)?,
            max: size(&self.max, usize::MAX)?,
            pattern: regex::RegexBuilder::new(&self.pattern)
                .case_insensitive(true)
                .size_limit(1024 * 1024)
                .build()
                .map_err(|e| e.to_string())?,
        };
        if f.start >= f.end || f.min > f.max {
            return Err("筛选范围无效".into());
        }
        Ok(f)
    }
    pub fn filter(&self, s: &Store, mut ids: Vec<String>) -> Vec<String> {
        if let Some(f) = &self.active {
            let valid: HashSet<_> = s
                .entries
                .iter()
                .filter(|e| {
                    let v = &e.view;
                    (f.start..f.end).contains(&v.copied_at)
                        && (f.min..=f.max).contains(&v.bytes)
                        && e.search[1].contains(&f.source)
                        && e.search.iter().any(|t| f.pattern.is_match(t))
                })
                .map(|e| &e.view.id)
                .collect();
            ids.retain(|id| valid.contains(id));
        }
        ids
    }
}
fn diff(mut a: String, mut b: String, json: bool) -> Result<String, String> {
    if json {
        for s in [&mut a, &mut b] {
            *s = serde_json::to_string_pretty(
                &serde_json::from_str::<serde_json::Value>(s).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
        }
    }
    let d = similar::TextDiff::configure()
        .timeout(std::time::Duration::from_millis(250))
        .diff_lines(&a, &b);
    let out = d.unified_diff().header("A", "B").to_string();
    Ok(if out.is_empty() {
        "内容一致".into()
    } else {
        out
    })
}
#[cfg(windows)]
fn recognize(bytes: &[u8]) -> Result<String, String> {
    use windows::{
        Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
        Media::Ocr::OcrEngine,
        Storage::Streams::DataWriter,
    };
    let img = image::load_from_memory(bytes)
        .map_err(|e| e.to_string())?
        .to_luma8();
    let run = || -> windows::core::Result<String> {
        let writer = DataWriter::new()?;
        writer.WriteBytes(img.as_raw())?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
            &writer.DetachBuffer()?,
            BitmapPixelFormat::Gray8,
            img.width() as i32,
            img.height() as i32,
        )?;
        let result = OcrEngine::TryCreateFromUserProfileLanguages()?
            .RecognizeAsync(&bitmap)?
            .get()?;
        Ok(result.Text()?.to_string())
    };
    run().map_err(|e| format!("Windows OCR 失败，请检查系统识别语言包及图片尺寸。{e}"))
}
impl App {
    pub(super) fn tools_page(&mut self, ctx: &egui::Context) {
        let mut t = std::mem::take(&mut self.tools);
        if t.ocr.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        let backend = self.backend.clone();
        let ids: Vec<_> = self
            .items
            .iter()
            .filter(|v| {
                if t.marked.is_empty() {
                    v.id == self.selected
                } else {
                    t.marked.contains(&v.id)
                }
            })
            .map(|v| v.id.clone())
            .collect();
        let settings = backend.store.lock().unwrap().settings.clone();
        let save = |s: Settings| {
            backend.store.lock().unwrap().save_settings(s)?;
            backend.changed();
            Ok::<(), String>(())
        };
        let owner = self.owner;
        let copy = |text: &str| platform::write(Some(text), None, owner);
        let read = |id: &str| {
            backend
                .store
                .lock()
                .unwrap()
                .secret(id)?
                .text
                .ok_or_else(|| "记录没有文字".to_string())
        };
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            t.open = false;
        }
        if let Some(rx) = &t.ocr {
            if let Ok(res) = rx.try_recv() {
                match res {
                    Ok(_) => t.message = "识别完成，文字已加入图片搜索".into(),
                    Err(e) => t.message = e,
                }
                t.ocr = None;
            }
        }
        let p = palette(self.dark, self.theme);
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(p.panel).inner_margin(16))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 8.;
                ui.horizontal(|ui| {
                    if action_button(ui, &p, "‹ 返回历史", false).clicked() {
                        t.open = false;
                    }
                    ui.label(RichText::new("剪贴板工具").size(15.).strong().color(p.text));
                    ui.colored_label(p.text_dim, format!("已选 {} 条", ids.len()));
                });
                ui.horizontal_wrapped(|ui| {
                    for (i, name) in ["批量", "筛选", "图片", "对比 / SQL", "短语", "记录 / 备份"]
                        .iter()
                        .enumerate()
                    {
                        if tab(ui, &p, name, t.tab == i).clicked() {
                            t.tab = i;
                            t.confirm.clear();
                            t.restore = false;
                            t.message.clear();
                        }
                    }
                });
                egui::Frame::default()
                    .fill(p.card)
                    .stroke(egui::Stroke::new(1., p.hairline))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(14)
                    .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    ui.visuals_mut().override_text_color = Some(p.text);
                    ui.visuals_mut().extreme_bg_color = p.input;
                    ui.spacing_mut().button_padding = Vec2::new(10., 5.);
                    let widgets = &mut ui.visuals_mut().widgets;
                    for (style, fill) in [
                        (&mut widgets.inactive, p.panel),
                        (&mut widgets.hovered, p.card_hover),
                        (&mut widgets.active, p.accent_soft),
                    ] {
                        style.weak_bg_fill = fill;
                        style.bg_fill = fill;
                        style.bg_stroke = egui::Stroke::new(1., p.border);
                        style.corner_radius = CornerRadius::same(7);
                    }
                    if !t.message.is_empty() {
                        ui.label(&t.message);
                    }
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let result = (|| -> Result<(), String> {
                            match t.tab {
                                0 => {
                                    ui.label(
                                    "在历史列表中按 Ctrl 点选，按 Shift 连选。批量操作按显示顺序执行。",
                                );
                                    if !t.marked.is_empty() && ui.button("取消多选").clicked() {
                                        t.marked.clear();
                                        t.open = false;
                                    }
                                    if ids.is_empty() {
                                        return Ok(());
                                    }
                                    let groups = backend.store.lock().unwrap().organizer.groups.clone();
                                    let mut action = None;
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.button("全部收藏").clicked() {
                                            action = Some("pin")
                                        }
                                        if ui.button("加入队列").clicked() {
                                            action = Some("queue")
                                        }
                                        if ui.button("删除…").clicked() {
                                            t.confirm = ids.clone()
                                        }
                                    });
                                    if !ids.is_empty() && t.confirm == ids {
                                        ui.label(format!("永久删除这 {} 条记录？", ids.len()));
                                        if ui.button("确认删除").clicked() {
                                            action = Some("delete")
                                        }
                                    }
                                    ui.separator();
                                    ui.label("加入已有分组");
                                    for g in &groups {
                                        if ui.button(&g.name).clicked() {
                                            action = Some(g.id.as_str())
                                        }
                                    }
                                    if let Some(op) = action {
                                        backend.store.lock().unwrap().batch(&ids, op)?;
                                        backend.changed();
                                        t.open = false;
                                        t.marked.clear();
                                    }
                                }
                                1 => {
                                    for (label, v) in [
                                        ("来源应用", &mut t.source),
                                        ("开始日期 YYYY-MM-DD", &mut t.start),
                                        ("结束日期（不含当天）", &mut t.end),
                                        ("最小 KiB", &mut t.min),
                                        ("最大 KiB", &mut t.max),
                                        ("正则表达式（忽略大小写）", &mut t.pattern),
                                    ] {
                                        ui.label(label);
                                        ui.text_edit_singleline(v);
                                    }
                                    if primary(ui, &p, "应用筛选").clicked() {
                                        t.active = Some(t.compile()?);
                                        t.open = false;
                                    }
                                    if ui.button("清除筛选").clicked() {
                                        t.active = None;
                                        for v in [
                                            &mut t.source,
                                            &mut t.start,
                                            &mut t.end,
                                            &mut t.min,
                                            &mut t.max,
                                            &mut t.pattern,
                                        ] {
                                            v.clear()
                                        }
                                        t.open = false;
                                    }
                                }
                                2 => {
                                    #[cfg(windows)]
                                    {
                                        let id =
                                            ids.first()
                                                .filter(|_| {
                                                    ids.len() == 1
                                                        && self.items.iter().any(|v| {
                                                            v.id == ids[0] && v.kind == "image"
                                                        })
                                                })
                                                .ok_or("请先选中一张图片")?;
                                        if primary(ui, &p, "另存为 PNG…").clicked() {
                                            if let Some(path) = rfd::FileDialog::new()
                                                .add_filter("PNG", &["png"])
                                                .set_file_name("Clibo.png")
                                                .save_file()
                                            {
                                                std::fs::write(
                                                    &path,
                                                    backend.store.lock().unwrap().image(id)?,
                                                )
                                                .map_err(|e| e.to_string())?;
                                                t.message = path.display().to_string();
                                            }
                                        }
                                        ui.label("打开和复制路径会在本地图片目录保留一份未加密 PNG。");
                                        let path_button = ui.button("导出并复制路径").clicked();
                                        if ui.button("导出并打开").clicked() || path_button {
                                            let dir = backend::data_dir()?.join("Pictures");
                                            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                                            let path = dir.join(format!(
                                                "{}.png",
                                                uuid::Uuid::parse_str(id)
                                                    .map_err(|_| "图片编号无效")?
                                            ));
                                            std::fs::write(
                                                &path,
                                                backend.store.lock().unwrap().image(id)?,
                                            )
                                            .map_err(|e| e.to_string())?;
                                            if path_button {
                                                copy(&path.to_string_lossy())?
                                            } else {
                                                crate::launcher::launch_as(
                                                    &crate::launcher::Entry {
                                                        name: "图片".into(),
                                                        target: path.display().to_string(),
                                                    },
                                                    false,
                                                )?;
                                            }
                                            t.message = path.display().to_string();
                                        }
                                        if ui
                                            .add_enabled(
                                                t.ocr.is_none(),
                                                egui::Button::new("本机 OCR 并保存识别文字"),
                                            )
                                            .clicked()
                                        {
                                            let bytes = backend.store.lock().unwrap().image(id)?;
                                            let id = id.clone();
                                            let b = backend.clone();
                                            let (tx, rx) = mpsc::channel();
                                            t.ocr = Some(rx);
                                            t.message = "识别中…".into();
                                            std::thread::spawn(move || {
                                                let res = recognize(&bytes).and_then(|text| {
                                                    b.store.lock().unwrap().save_ocr(&id, &text)?;
                                                    Ok(text)
                                                });
                                                let _ = tx.send(res);
                                                b.changed();
                                            });
                                        }
                                        if let Ok(text) = read(id) {
                                            if primary(ui, &p, "复制识别文字").clicked() {
                                                copy(&text)?;
                                            }
                                            ui.label(text);
                                        }
                                    }
                                    #[cfg(not(windows))]
                                    ui.label("图片工具目前仅支持 Windows");
                                }
                                3 => {
                                    ui.label(
                                        "选两条记录对比，或载入一条 SQL。也可以直接编辑下方内容。",
                                    );
                                    if ids.len() == 2 {
                                        let plain = ui.button("文本差异").clicked();
                                        if ui.button("JSON 差异").clicked() || plain {
                                            t.buffer = diff(read(&ids[0])?, read(&ids[1])?, !plain)?;
                                        }
                                    }
                                    if ids.len() == 1 && ui.button("载入选中文字").clicked() {
                                        t.buffer = read(&ids[0])?;
                                    }
                                    if ui.button("格式化 SQL").clicked() {
                                        t.buffer = sqlformat::format(
                                            &t.buffer,
                                            &sqlformat::QueryParams::None,
                                            &Default::default(),
                                        );
                                    }
                                    ui.add(
                                        egui::TextEdit::multiline(&mut t.buffer)
                                            .code_editor()
                                            .desired_rows(12)
                                            .desired_width(f32::INFINITY),
                                    );
                                    if primary(ui, &p, "复制结果").clicked() {
                                        copy(&t.buffer)?;
                                    }
                                }
                                4 => {
                                    ui.label("名称");
                                    ui.text_edit_singleline(&mut t.title);
                                    ui.label("短语 / SQL 模板");
                                    ui.text_edit_multiline(&mut t.phrase);
                                    if primary(ui, &p, "保存（同名更新）").clicked() {
                                        if t.title.trim().is_empty()
                                            || t.phrase.is_empty()
                                            || t.phrase.len() > MAX_TEXT
                                        {
                                            return Err("请填写名称和正文，正文不超过 1 MiB".into());
                                        }
                                        let mut s = settings.clone();
                                        s.phrases.retain(|(n, _)| n != &t.title);
                                        s.phrases.push((t.title.clone(), t.phrase.clone()));
                                        save(s)?;
                                        t.message = "已保存".into();
                                    }
                                    for (name, value) in &settings.phrases {
                                        ui.label(name);
                                        if ui.button("复制").clicked() {
                                            copy(value)?
                                        }
                                        if ui.button("编辑").clicked() {
                                            t.title = name.clone();
                                            t.phrase = value.clone();
                                        }
                                        if ui.button("删除短语").clicked() {
                                            let mut s = settings.clone();
                                            s.phrases.retain(|(n, _)| n != name);
                                            save(s)?;
                                            break;
                                        }
                                    }
                                }
                                _ => {
                                    if settings.resume_at > 0 {
                                        ui.label(format!(
                                            "约 {} 分钟后恢复",
                                            ((settings.resume_at - now()).max(0) + 59999) / 60000
                                        ));
                                        ctx.request_repaint_after(std::time::Duration::from_secs(5));
                                    }
                                    for minutes in [5, 30, 60] {
                                        if ui.button(format!("暂停 {} 分钟", minutes)).clicked() {
                                            let mut s = settings.clone();
                                            s.enabled = false;
                                            s.resume_at = now() + minutes * 60000;
                                            save(s)?;
                                            t.message = "已定时暂停".into();
                                        }
                                    }
                                    if ui.button("立即恢复记录").clicked() {
                                        let mut s = settings.clone();
                                        s.enabled = true;
                                        save(s)?;
                                    }
                                    ui.separator();
                                    ui.label("自动备份 · 仅在程序运行时执行");
                                    let mut s = settings.clone();
                                    ui.horizontal(|ui| {
                                        for (days, name) in [(0, "关闭"), (1, "每天"), (7, "每周")]
                                        {
                                            ui.selectable_value(&mut s.backup_days, days, name);
                                        }
                                    });
                                    ui.add(
                                        egui::Slider::new(&mut s.backup_keep, 1..=30).text("保留份数"),
                                    );
                                    if s.backup_days != settings.backup_days
                                        || s.backup_keep != settings.backup_keep
                                    {
                                        save(s)?;
                                    }
                                    let path = backend.store.lock().unwrap().backup_path();
                                    let files = store::backup_files(&path)?;
                                    let bytes: u64 = files
                                        .iter()
                                        .filter_map(|(_, p)| p.metadata().ok())
                                        .map(|m| m.len())
                                        .sum();
                                    ui.label(format!(
                                        "自动备份 {} 份 · {:.1} MiB",
                                        files.len(),
                                        bytes as f64 / 1048576.
                                    ));
                                    if !files.is_empty() && ui.button("恢复最近自动备份…").clicked()
                                    {
                                        t.restore = true;
                                    }
                                    if t.restore {
                                        ui.label("替换当前历史及分组，恢复前会创建安全备份。");
                                        if ui.button("确认替换").clicked() {
                                            backend.store.lock().unwrap().restore_backup(true)?;
                                            t.restore = false;
                                            t.open = false;
                                            self.reset_image_jobs();
                                            self.preview_id.clear();
                                        }
                                    }
                                }
                            }
                            Ok(())
                        })();
                        if let Err(e) = result {
                            if t.message != e {
                                t.message = e;
                                ctx.request_repaint();
                            }
                        }
                    });
                });
            });
        if !t.open {
            t.confirm.clear();
            t.restore = false;
            t.message.clear();
            self.dirty = true;
            self.focus_search = true;
            ctx.request_repaint();
        }
        self.tools = t;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_range_regex_and_size() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(&dir.path().join("test.db")).unwrap();
        for v in ["first", "second", "third"] {
            s.insert(Captured {
                files: false,
                text: Some(v.into()),
                png: None,
                source: "Demo.exe".into(),
            })
            .unwrap();
        }
        let items: Vec<_> = s.entries.iter().map(|e| e.view.clone()).collect();
        let mut t = Tools::default();
        t.select(&items, 0, egui::Modifiers::COMMAND, "");
        t.select(&items, 2, egui::Modifiers::SHIFT, "");
        assert_eq!(t.marked.len(), 3);
        t.select(&items, 1, egui::Modifiers::COMMAND, "");
        assert_eq!(t.marked.len(), 2);
        t.source = "DEMO".into();
        t.pattern = "^sec.*d$".into();
        t.max = "1".into();
        t.start = "2020-01-01".into();
        t.active = Some(t.compile().unwrap());
        assert_eq!(
            t.filter(&s, items.iter().map(|v| v.id.clone()).collect()),
            vec![items[1].id.clone()]
        );
        t.pattern = "[".into();
        assert!(t.compile().is_err());
        assert!(date("2026-02-30", 0).is_err());
    }
    #[test]
    fn json_diff_and_sql() {
        assert_eq!(
            diff(r#"{"a":1,"b":2}"#.into(), r#"{"b":2, "a":1}"#.into(), true).unwrap(),
            "内容一致"
        );
        assert!(diff("red".into(), "blue".into(), false)
            .unwrap()
            .contains("+blue"));
        assert!(diff("bad".into(), "{}".into(), true).is_err());
        let sql = sqlformat::format(
            "select 'a b' from demo where x=1",
            &sqlformat::QueryParams::None,
            &Default::default(),
        );
        assert!(sql.contains("'a b'") && sql.contains('\n'));
    }
    #[cfg(windows)]
    #[test]
    #[ignore = "requires an installed Windows OCR language pack"]
    fn windows_ocr_sample() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/images/clipboard.png");
        let text = recognize(&std::fs::read(path).unwrap()).unwrap();
        assert!(!text.trim().is_empty());
    }
}
