use egui::{self, Color32 as Color, RichText, Vec2};
use mae::*;
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult};
use std::path::{Path, PathBuf};
const MINT: Color = Color::from_rgb(99, 205, 170);
const GOLD: Color = Color::from_rgb(235, 190, 101);
#[derive(PartialEq, Clone, Copy)]
enum Browser {
    Events,
    Assets,
    Banks,
}
#[derive(PartialEq, Clone, Copy)]
enum Page {
    Sandbox,
    Profiler,
    Timeline,
    Mixer,
}
struct Audio {
    _stream: rodio::OutputStream,
    sink: rodio::Sink,
    controls: Controls,
}
#[derive(Default)]
struct Folder<'a> {
    folders: std::collections::BTreeMap<&'a str, Folder<'a>>,
    events: Vec<(usize, &'a str)>,
}
impl<'a> Folder<'a> {
    fn insert(&mut self, path: &'a str, i: usize) {
        let mut node = self;
        let mut parts = path.split('/').peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_none() {
                node.events.push((i, part));
                break;
            }
            node = node.folders.entry(part).or_default();
        }
    }
    fn show(&self, ui: &mut egui::Ui, current: usize, chosen: &mut Option<usize>) {
        for (name, folder) in &self.folders {
            ui.push_id(name, |ui| {
                egui::CollapsingHeader::new(*name)
                    .default_open(true)
                    .show(ui, |ui| folder.show(ui, current, chosen));
            });
        }
        for &(i, name) in &self.events {
            if ui.selectable_label(current == i, name).clicked() {
                *chosen = Some(i)
            }
        }
    }
}
pub struct Studio {
    sheet_axis: usize,
    sheet: Sheet,
    live: Option<live::LiveClient>,
    live_port: u16,
    live_status: String,
    last_probe: std::time::Instant,
    project: Project,
    saved: Project,
    path: Option<PathBuf>,
    event: usize,
    track: usize,
    clip: Option<usize>,
    asset: usize,
    browser: Browser,
    page: Page,
    status: String,
    audio: Option<Audio>,
    parameter: f32,
    seed: u64,
    search: String,
    cursor: f32,
    source: [f32; 3],
    recording: bool,
    session: std::collections::VecDeque<[f32; 4]>,
    epoch: std::time::Instant,
    peaks: Vec<Vec<f32>>,
    undo: Vec<Project>,
    redo: Vec<Project>,
    checkpoint: Project,
}
impl Default for Studio {
    fn default() -> Self {
        Self::from_project(Project::demo(), None)
    }
}
impl Studio {
    fn from_project(p: Project, path: Option<PathBuf>) -> Self {
        let mut s = Self {
            sheet_axis: 0,
            sheet: Sheet::Timeline,
            live: None,
            live_port: live::LIVE_PORT,
            live_status: String::new(),
            last_probe: std::time::Instant::now(),
            saved: p.clone(),
            checkpoint: p.clone(),
            project: p,
            path,
            event: 0,
            track: 0,
            clip: None,
            asset: 0,
            browser: Browser::Events,
            page: Page::Timeline,
            status: "Ready".into(),
            audio: None,
            parameter: 0.,
            seed: 0,
            search: String::new(),
            cursor: 0.,
            source: [0.; 3],
            recording: false,
            session: Default::default(),
            epoch: std::time::Instant::now(),
            peaks: vec![],
            undo: vec![],
            redo: vec![],
        };
        s.refresh_peaks();
        s
    }
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self::from_project(
            Project::load(path)?,
            Some(path.to_owned()),
        ))
    }
    pub fn can_discard(&self) -> bool {
        self.project == self.saved
            || MessageDialog::new()
                .set_title("MAE Studio")
                .set_description("Discard unsaved project changes?")
                .set_buttons(MessageButtons::YesNo)
                .show()
                == MessageDialogResult::Yes
    }
    pub fn playing(&self) -> bool {
        self.live.is_some() || self.audio.as_ref().is_some_and(|a| !a.sink.empty())
    }
    fn peak_data(s: &Sample) -> Vec<f32> {
        s.frames
            .chunks(s.frames.len().div_ceil(96).max(1))
            .map(|chunk| {
                chunk
                    .iter()
                    .flat_map(|x| x.iter())
                    .fold(0f32, |a, &v| a.max(v.abs()))
            })
            .collect()
    }
    fn refresh_peaks(&mut self) {
        self.peaks = self
            .project
            .assets
            .iter()
            .map(|a| {
                Sample::from_asset(a)
                    .map(|s| Self::peak_data(&s))
                    .unwrap_or_default()
            })
            .collect()
    }
    fn result(&mut self, r: Result<()>, ok: &str) {
        self.status = match r {
            Ok(()) => ok.to_owned(),
            Err(e) => format!("Error: {e}"),
        }
    }
    fn audition(&mut self) -> Result<()> {
        self.audio = None;
        let bank = Bank::compile(&self.project)?;
        self.seed = self.seed.wrapping_add(1);
        let (mut source, controls) = Instance::start(&bank, self.event, self.seed)?;
        source.seek(self.cursor);
        controls.set_parameter(self.parameter);
        controls.set_position(self.source[0], self.source[1], self.source[2]);
        let (stream, handle) = rodio::OutputStream::try_default()?;
        let sink = rodio::Sink::try_new(&handle)?;
        sink.append(source);
        self.audio = Some(Audio {
            _stream: stream,
            sink,
            controls,
        });
        Ok(())
    }
    fn save(&mut self, choose: bool) {
        let path = self.path.clone().filter(|_| !choose).or_else(|| {
            FileDialog::new()
                .add_filter("MAE project", &["mae"])
                .set_file_name("Project.mae")
                .save_file()
        });
        if let Some(p) = path {
            let r = self.project.save(&p);
            if r.is_ok() {
                self.path = Some(p.clone());
                self.saved = self.project.clone()
            }
            self.result(r, &format!("Saved {}", p.display()))
        }
    }
    fn build(&mut self) {
        let mut root = self.event;
        while let Some(owner) = self.project.events[root].owner {
            root = owner
        }
        let group = self.project.events[root].bank.clone();
        if let Some(p) = FileDialog::new()
            .add_filter("MAE bank", &["maebank"])
            .set_file_name(format!("{}.maebank", group.replace(['/', '\\'], "_")))
            .save_file()
        {
            let r = Bank::compile_group(&self.project, &group).and_then(|b| b.save(&p));
            self.result(r, &format!("Built {}", p.display()))
        }
    }
    fn import(&mut self) {
        if let Some(paths) = FileDialog::new()
            .add_filter("Audio", &["wav", "ogg", "mp3"])
            .pick_files()
        {
            for p in paths {
                let a = Asset::Wave(p);
                match Sample::from_asset(&a) {
                    Ok(s) => {
                        self.peaks.push(Self::peak_data(&s));
                        self.project.assets.push(a);
                        self.asset = self.project.assets.len() - 1;
                        self.browser = Browser::Assets;
                        self.status = "Imported audio".into()
                    }
                    Err(e) => {
                        self.status = e.to_string();
                        break;
                    }
                }
            }
        }
    }
    fn add_clip(&mut self) {
        if self.project.assets.is_empty() {
            self.status = "Import an audio file first".into();
            return;
        }
        let e = &mut self.project.events[self.event];
        let t = &mut e.tracks[self.track];
        let start = self.cursor.min((e.length - 0.01).max(0.));
        let duration = Sample::from_asset(&self.project.assets[self.asset])
            .map(|s| s.frames.len() as f32 / s.rate as f32)
            .unwrap_or(1.);
        t.clips
            .push(Clip::new(self.asset, start, duration.clamp(0.01, 3600.)));
        let clip = t.clips.last_mut().unwrap();
        clip.sheet = self.sheet;
        if self.sheet == Sheet::Parameter {
            clip.start = 0.;
            clip.condition_axis = self.sheet_axis.min(e.parameters.len());
            let value = if clip.condition_axis == 0 {
                self.parameter
            } else {
                let p = &e.parameters[clip.condition_axis - 1];
                self.audio
                    .as_ref()
                    .and_then(|a| a.controls.named(&p.name).ok())
                    .unwrap_or(p.initial)
            };
            clip.min_parameter = value;
            clip.max_parameter = (value + 0.25).min(1.);
        }
        e.length = e.length.max(start + duration).min(3600.);
        self.clip = Some(t.clips.len() - 1);
        self.page = Page::Timeline
    }
    fn restore(&mut self, undo: bool) {
        let next = if undo {
            self.undo.pop()
        } else {
            self.redo.pop()
        };
        if let Some(p) = next {
            let old = std::mem::replace(&mut self.project, p);
            if undo {
                self.redo.push(old)
            } else {
                self.undo.push(old)
            }
            self.checkpoint = self.project.clone();
            self.event = self.event.min(self.project.events.len() - 1);
            self.track = 0;
            self.clip = None;
            self.asset = self.asset.min(self.project.assets.len().saturating_sub(1));
            self.audio = None;
            self.refresh_peaks()
        }
    }
    pub fn ui(&mut self, ctx: &egui::Context) {
        if let Some(client) = &self.live {
            if self.last_probe.elapsed().as_millis() > 500 {
                let _ = client.send(&live::LiveCommand::Probe);
                self.last_probe = std::time::Instant::now();
            }
            match client.poll() {
                Ok(Some(reply)) => {
                    self.live_status = reply.error.unwrap_or_else(|| {
                        format!(
                            "Connected | {} voices | peak {:.3}",
                            reply.voices, reply.peak
                        )
                    })
                }
                Err(e) => self.live_status = e.to_string(),
                _ => {}
            }
        }
        if self.audio.as_ref().is_some_and(|a| a.sink.empty()) {
            self.audio = None;
            self.status = "Playback complete".into()
        }
        let shortcut = |key| ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, key));
        if shortcut(egui::Key::S) {
            self.save(false)
        }
        if shortcut(egui::Key::Z) {
            self.restore(true)
        }
        if shortcut(egui::Key::Y) {
            self.restore(false)
        }
        egui::TopBottomPanel::top("commands").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("MAE").strong().size(21.).color(MINT));
                ui.separator();
                ui.menu_button("File", |ui| {
                    if ui.button("New project").clicked() && self.can_discard() {
                        *self = Self::from_project(Project::empty(), None);
                        ui.close_menu()
                    }
                    if ui.button("Open project…").clicked()
                        && let Some(p) = FileDialog::new().add_filter("MAE", &["mae"]).pick_file()
                        && self.can_discard()
                    {
                        match Self::open(&p) {
                            Ok(s) => *self = s,
                            Err(e) => self.status = e.to_string(),
                        }
                        ui.close_menu()
                    }
                    if ui.button("Save   Ctrl+S").clicked() {
                        self.save(false);
                        ui.close_menu()
                    }
                    if ui.button("Save as…").clicked() {
                        self.save(true);
                        ui.close_menu()
                    }
                    if ui.button("Import audio…").clicked() {
                        self.import();
                        ui.close_menu()
                    }
                    if ui.button("Export event WAV…").clicked() {
                        if let Some(p) = FileDialog::new()
                            .add_filter("WAV", &["wav"])
                            .set_file_name("Event.wav")
                            .save_file()
                        {
                            let r = Bank::compile(&self.project).and_then(|b| {
                                render(
                                    &b,
                                    self.event,
                                    &p,
                                    Some(self.project.events[self.event].length),
                                )
                            });
                            self.result(r, "Exported one timeline pass")
                        }
                        ui.close_menu()
                    }
                });
                ui.menu_button("Edit", |ui| {
                    if ui
                        .add_enabled(!self.undo.is_empty(), egui::Button::new("Undo"))
                        .clicked()
                    {
                        self.restore(true);
                        ui.close_menu()
                    }
                    if ui
                        .add_enabled(!self.redo.is_empty(), egui::Button::new("Redo"))
                        .clicked()
                    {
                        self.restore(false);
                        ui.close_menu()
                    }
                });
                ui.separator();
                ui.selectable_value(&mut self.page, Page::Timeline, "Event Editor");
                ui.selectable_value(&mut self.page, Page::Mixer, "Mixer");
                ui.selectable_value(&mut self.page, Page::Sandbox, "Sandbox");
                ui.selectable_value(&mut self.page, Page::Profiler, "Profiler");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Build bank…").clicked() {
                        self.build()
                    }
                    ui.label(
                        self.path
                            .as_ref()
                            .and_then(|p| p.file_stem())
                            .and_then(|p| p.to_str())
                            .unwrap_or("Untitled"),
                    );
                    if self.project != self.saved {
                        ui.label("•");
                    }
                });
            });
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(&self.status);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.monospace("48 kHz   Stereo");
                });
            });
        });
        egui::SidePanel::left("browser")
            .default_width(212.)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.browser, Browser::Events, "Events");
                    ui.selectable_value(&mut self.browser, Browser::Assets, "Assets");
                    ui.selectable_value(&mut self.browser, Browser::Banks, "Banks");
                });
                ui.separator();
                match self.browser {
                    Browser::Events => {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.search).hint_text("Find event…"),
                        );
                        ui.add_space(6.);
                        let mut tree = Folder::default();
                        let query = self.search.to_lowercase();
                        for (i, e) in self.project.events.iter().enumerate() {
                            if e.name.to_lowercase().contains(&query) {
                                tree.insert(&e.name, i)
                            }
                        }
                        let mut selected = None;
                        egui::ScrollArea::vertical()
                            .id_salt("event-tree")
                            .max_height((ui.available_height() - 44.).max(40.))
                            .show(ui, |ui| tree.show(ui, self.event, &mut selected));
                        if let Some(i) = selected {
                            self.event = i;
                            self.track = 0;
                            self.clip = None;
                            self.cursor = 0.;
                            self.audio = None;
                        }
                        if ui.button("+ Event").clicked() {
                            let mut n = self.project.events.len() + 1;
                            while self
                                .project
                                .events
                                .iter()
                                .any(|e| e.name == format!("Event {n}"))
                            {
                                n += 1
                            }
                            self.project.events.push(Event::new(format!("Event {n}")));
                            self.event = self.project.events.len() - 1;
                            self.track = 0;
                            self.clip = None;
                            self.cursor = 0.;
                            self.audio = None
                        }
                    }
                    Browser::Assets => {
                        ui.collapsing("Dialogue table", |ui| {
                            ui.label("Audition / build locale");
                            ui.text_edit_singleline(&mut self.project.locale);
                            if !self.project.assets.is_empty()
                                && ui.button("+ Key for selected asset").clicked()
                            {
                                let locale = if self.project.locale.is_empty() {
                                    self.project.locale = "en".into();
                                    "en".to_string()
                                } else {
                                    self.project.locale.clone()
                                };
                                self.project.translations.push(Translation {
                                    locale,
                                    key: format!("line_{}", self.project.translations.len() + 1),
                                    asset: self.asset,
                                });
                            }
                            let mut remove = None;
                            for (i, t) in self.project.translations.iter_mut().enumerate() {
                                ui.push_id(i, |ui| {
                                    ui.text_edit_singleline(&mut t.key);
                                    ui.text_edit_singleline(&mut t.locale);
                                    egui::ComboBox::from_id_salt("asset")
                                        .selected_text(self.project.assets[t.asset].name())
                                        .show_ui(ui, |ui| {
                                            for (j, a) in self.project.assets.iter().enumerate() {
                                                ui.selectable_value(&mut t.asset, j, a.name());
                                            }
                                        });
                                    if ui.small_button("Remove key").clicked() {
                                        remove = Some(i)
                                    }
                                });
                            }
                            if let Some(i) = remove {
                                self.project.translations.remove(i);
                            }
                        });
                        for (i, a) in self.project.assets.iter().enumerate() {
                            if ui.selectable_label(i == self.asset, a.name()).clicked() {
                                self.asset = i
                            }
                        }
                        if ui.button("Import audio…").clicked() {
                            self.import()
                        }
                        if ui.button("Place on selected track").clicked() {
                            self.add_clip()
                        }
                    }
                    Browser::Banks => {
                        ui.checkbox(&mut self.project.stream_bank, "Stream PCM from disk");
                        let groups = self
                            .project
                            .events
                            .iter()
                            .filter(|e| e.owner.is_none())
                            .map(|e| e.bank.clone())
                            .collect::<std::collections::BTreeSet<_>>();
                        for group in groups {
                            ui.strong(&group);
                            for (i, e) in self
                                .project
                                .events
                                .iter()
                                .enumerate()
                                .filter(|(_, e)| e.owner.is_none() && e.bank == group)
                            {
                                if ui.selectable_label(i == self.event, &e.name).clicked() {
                                    self.event = i;
                                    self.track = 0;
                                    self.clip = None;
                                    self.audio = None;
                                    self.cursor = 0.
                                }
                            }
                        }
                        if ui.button("Build selected bank…").clicked() {
                            self.build()
                        }
                    }
                }
            });
        egui::TopBottomPanel::top("transport").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button(RichText::new("▶  Play").color(MINT)).clicked() {
                    let r = self.audition();
                    self.result(r, "Auditioning event")
                }
                if let Some(a) = &self.audio
                    && ui
                        .button(if a.sink.is_paused() {
                            "Resume"
                        } else {
                            "Pause"
                        })
                        .clicked()
                {
                    if a.sink.is_paused() {
                        a.sink.play()
                    } else {
                        a.sink.pause()
                    }
                }
                if ui.button("Release").clicked()
                    && let Some(a) = &self.audio
                {
                    a.controls.release()
                }
                if ui.button("■  Stop").clicked() {
                    self.audio = None;
                    self.status = "Stopped".into()
                }
                let pos = self
                    .audio
                    .as_ref()
                    .map(|a| a.controls.position())
                    .unwrap_or(self.cursor);
                ui.monospace(format!("{pos:06.2} s"));
                ui.separator();
                let ev = &self.project.events[self.event];
                let old = self.parameter;
                match &ev.parameter_kind {
                    ParameterKind::Labeled(labels) if labels.len() >= 2 => {
                        let mut index =
                            (self.parameter * (labels.len() - 1) as f32).round() as usize;
                        egui::ComboBox::from_id_salt("play-label")
                            .selected_text(&labels[index])
                            .show_ui(ui, |ui| {
                                for (i, label) in labels.iter().enumerate() {
                                    ui.selectable_value(&mut index, i, label);
                                }
                            });
                        self.parameter = index as f32 / (labels.len() - 1) as f32;
                    }
                    ParameterKind::Discrete(n) if *n > 1 => {
                        let max = n - 1;
                        let mut value = (self.parameter * max as f32).round() as u16;
                        ui.add(egui::Slider::new(&mut value, 0..=max).text(&ev.parameter));
                        self.parameter = value as f32 / max as f32;
                    }
                    _ => {
                        ui.add(
                            egui::Slider::new(&mut self.parameter, 0.0..=1.0).text(&ev.parameter),
                        );
                    }
                }
                if old != self.parameter
                    && let Some(a) = &self.audio
                {
                    a.controls.set_parameter(self.parameter)
                }
                let peak = self.audio.as_ref().map(|a| a.controls.peak()).unwrap_or(0.);
                ui.add(
                    egui::ProgressBar::new(peak.min(1.))
                        .desired_width(64.)
                        .fill(MINT),
                );
            });
        });
        match self.page {
            Page::Timeline => {
                egui::TopBottomPanel::bottom("instrument-deck")
                    .resizable(true)
                    .default_height(187.)
                    .min_height(72.)
                    .show(ctx, |ui| {
                        egui::ScrollArea::both()
                            .id_salt("deck-scroll")
                            .show(ui, |ui| self.deck(ui));
                    });
                egui::SidePanel::right("overview")
                    .default_width(235.)
                    .show(ctx, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| self.inspector(ui));
                    });
                egui::CentralPanel::default().show(ctx, |ui| self.timeline(ui));
            }
            Page::Sandbox => {
                egui::CentralPanel::default().show(ctx, |ui| self.sandbox(ui));
            }
            Page::Profiler => {
                egui::CentralPanel::default().show(ctx, |ui| self.profiler(ui));
            }
            Page::Mixer => {
                egui::CentralPanel::default().show(ctx, |ui| self.mixer(ui));
            }
        }
        if self.recording
            && let Some(a) = &self.audio
        {
            let t = self.epoch.elapsed().as_secs_f32();
            if self.session.back().is_none_or(|s| t - s[0] >= 0.02) {
                if self.session.len() >= 4096 {
                    self.session.pop_front();
                }
                self.session.push_back([
                    t,
                    a.controls.position(),
                    a.controls.peak(),
                    self.parameter,
                ]);
            }
        }
        if !ctx.input(|i| i.pointer.any_down()) && self.project != self.checkpoint {
            if self.undo.len() >= 64 {
                self.undo.remove(0);
            }
            self.undo.push(std::mem::replace(
                &mut self.checkpoint,
                self.project.clone(),
            ));
            self.redo.clear()
        }
    }
    fn sandbox(&mut self, ui: &mut egui::Ui) {
        ui.heading("Sandbox");
        ui.label("Drag the source relative to the listener · top view · metres");
        let size = ui
            .available_width()
            .min(ui.available_height() - 32.)
            .clamp(64., 650.);
        let (rect, res) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click_and_drag());
        let origin = rect.center();
        let scale = size / 20.;
        if (res.clicked() || res.dragged())
            && let Some(p) = res.interact_pointer_pos()
        {
            self.source[0] = ((p.x - origin.x) / scale).clamp(-10., 10.);
            self.source[2] = ((origin.y - p.y) / scale).clamp(-10., 10.);
        }
        let painter = ui.painter();
        painter.rect_filled(rect, 4., Color::from_rgb(32, 40, 44));
        for i in -5..=5 {
            let off = i as f32 * 2. * scale;
            let color = if i == 0 {
                Color::GRAY
            } else {
                Color::from_gray(57)
            };
            painter.line_segment(
                [
                    egui::pos2(origin.x + off, rect.top()),
                    egui::pos2(origin.x + off, rect.bottom()),
                ],
                (1., color),
            );
            painter.line_segment(
                [
                    egui::pos2(rect.left(), origin.y + off),
                    egui::pos2(rect.right(), origin.y + off),
                ],
                (1., color),
            );
        }
        let src = origin + Vec2::new(self.source[0], -self.source[2]) * scale;
        painter.line_segment([origin, src], (1., MINT));
        painter.circle_filled(origin, 6., GOLD);
        painter.circle_stroke(src, 10., (2., MINT));
        ui.monospace(format!(
            "X {:.2}    Y {:.2}    Z {:.2}",
            self.source[0], self.source[1], self.source[2]
        ));
        if let Some(a) = &self.audio {
            a.controls
                .set_position(self.source[0], self.source[1], self.source[2]);
        }
    }
    fn profiler(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("Live runtime", |ui| {
            ui.horizontal(|ui| {
                ui.label("Local UDP port");
                ui.add(egui::DragValue::new(&mut self.live_port).range(1..=65535));
                if ui.button("Connect").clicked() {
                    match live::LiveClient::connect(self.live_port) {
                        Ok(c) => {
                            self.live = Some(c);
                            self.live_status = "Waiting for runtime".into()
                        }
                        Err(e) => self.live_status = e.to_string(),
                    }
                }
                if ui.button("Disconnect").clicked() {
                    self.live = None;
                    self.live_status.clear();
                }
            });
            if let Some(client) = &self.live {
                let event = &self.project.events[self.event];
                let bus = &self.project.buses[event.bus];
                let mut cmd = None;
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Play in runtime").clicked() {
                        cmd = Some(live::LiveCommand::Play(event.name.clone()))
                    }
                    if ui.button("Stop all").clicked() {
                        cmd = Some(live::LiveCommand::StopAll)
                    }
                    if ui.button("Send bus").clicked() {
                        cmd = Some(live::LiveCommand::Bus {
                            name: bus.name.clone(),
                            gain: bus.gain,
                            cutoff: bus.lowpass_hz,
                            delay: bus.delay_mix,
                            mute: bus.mute,
                        })
                    }
                    if event.global_parameter && ui.button("Send parameter").clicked() {
                        cmd = Some(live::LiveCommand::Global(
                            event.parameter.clone(),
                            self.parameter,
                        ))
                    }
                });
                if let Some(c) = cmd
                    && let Err(e) = client.send(&c)
                {
                    self.live_status = e.to_string()
                }
            }
            ui.label(&self.live_status);
        });
        ui.heading("Profiler");
        ui.horizontal(|ui| {
            if ui
                .button(if self.recording {
                    "Stop recording"
                } else {
                    "Record session"
                })
                .clicked()
            {
                self.recording = !self.recording;
                if self.recording {
                    self.session.clear();
                    self.epoch = std::time::Instant::now()
                }
            }
            if ui
                .add_enabled(!self.session.is_empty(), egui::Button::new("Export CSV…"))
                .clicked()
                && let Some(path) = FileDialog::new().set_file_name("Session.csv").save_file()
            {
                use std::fmt::Write;
                let mut csv = String::from("time_s,position_s,peak,parameter\n");
                for row in &self.session {
                    let _ = writeln!(csv, "{},{},{},{}", row[0], row[1], row[2], row[3]);
                }
                let r = std::fs::write(path, csv).map_err(Into::into);
                self.result(r, "Exported session");
            }
            ui.label(format!("{} samples", self.session.len()));
        });
        ui.label(RichText::new("Output peak").color(MINT));
        ui.label(RichText::new("Event parameter").color(GOLD));
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 200.), egui::Sense::hover());
        ui.painter()
            .rect_filled(rect, 2., Color::from_rgb(32, 40, 44));
        if let (Some(first), Some(last)) = (self.session.front(), self.session.back()) {
            let span = (last[0] - first[0]).max(0.1);
            for (index, color) in [(2, MINT), (3, GOLD)] {
                let points = self
                    .session
                    .iter()
                    .map(|r| {
                        egui::pos2(
                            rect.left() + rect.width() * (r[0] - first[0]) / span,
                            rect.bottom() - rect.height() * r[index].clamp(0., 1.),
                        )
                    })
                    .collect();
                ui.painter().add(egui::Shape::line(points, (1.5, color)));
            }
            ui.monospace(format!("{:.2} – {:.2} s", first[0], last[0]));
        }
    }
    fn timeline(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.sheet, Sheet::Timeline, "Timeline");
            ui.selectable_value(&mut self.sheet, Sheet::Action, "Action");
            ui.selectable_value(&mut self.sheet, Sheet::Parameter, "Parameter");
            ui.separator();
            if ui.button("+ Track").clicked() {
                let e = &mut self.project.events[self.event];
                e.tracks.push(Track {
                    name: format!("Audio {}", e.tracks.len() + 1),
                    gain: 1.,
                    mute: false,
                    clips: vec![],
                });
                self.track = e.tracks.len() - 1;
                self.clip = None
            }
            if ui.button("+ Instrument").clicked() {
                self.add_clip()
            }
        });
        let e = &mut self.project.events[self.event];
        self.sheet_axis = self.sheet_axis.min(e.parameters.len());
        if self.sheet == Sheet::Parameter {
            let axes = e.axes().map(|(name, ..)| name).collect::<Vec<_>>();
            egui::ComboBox::from_id_salt("sheet-axis")
                .selected_text(axes[self.sheet_axis])
                .show_ui(ui, |ui| {
                    for (i, name) in axes.iter().enumerate() {
                        ui.selectable_value(&mut self.sheet_axis, i, *name);
                    }
                });
        }
        let (axis_name, axis_initial) = if self.sheet_axis == 0 {
            (e.parameter.clone(), self.parameter)
        } else {
            let p = &e.parameters[self.sheet_axis - 1];
            (p.name.clone(), p.initial)
        };
        let current = self
            .audio
            .as_ref()
            .and_then(|a| a.controls.named(&axis_name).ok())
            .unwrap_or(axis_initial);
        ui.label(RichText::new(format!("event:/{}", e.name)).color(MINT));
        ui.add_space(12.);
        egui::ScrollArea::vertical().show(ui, |ui| {
            let width = ui.available_width().max(80.);
            let parameter_sheet = self.sheet == Sheet::Parameter;
            let length = if parameter_sheet {
                1.
            } else {
                e.length.max(0.01)
            };
            let (r, res) =
                ui.allocate_exact_size(Vec2::new(width, 25.), egui::Sense::click_and_drag());
            let painter = ui.painter();
            for tick in 0..=8 {
                let x = egui::lerp(r.x_range(), tick as f32 / 8.);
                painter.line_segment(
                    [egui::pos2(x, r.bottom() - 4.), egui::pos2(x, r.bottom())],
                    (1., Color::GRAY),
                );
                if tick < 8 {
                    painter.text(
                        egui::pos2(x + 2., r.top()),
                        egui::Align2::LEFT_TOP,
                        format!("{:.2}", length * tick as f32 / 8.),
                        egui::FontId::monospace(11.),
                        Color::LIGHT_GRAY,
                    );
                }
            }
            if (res.clicked() || res.dragged())
                && let Some(p) = res.interact_pointer_pos()
            {
                let position = ((p.x - r.left()) / r.width()).clamp(0., 1.) * length;
                if parameter_sheet {
                    if self.sheet_axis == 0 {
                        self.parameter = position;
                    } else if self.audio.is_none() {
                        e.parameters[self.sheet_axis - 1].initial = position;
                    }
                    if let Some(a) = &self.audio {
                        let _ = a.controls.set_named(&axis_name, position);
                    }
                } else {
                    self.cursor = position
                }
            }
            for m in e
                .transitions
                .iter()
                .filter(|_| self.sheet == Sheet::Timeline)
            {
                let x = r.left() + m.at / length * width;
                ui.painter().line_segment(
                    [egui::pos2(x, r.top()), egui::pos2(x, r.bottom())],
                    (2., MINT),
                );
            }
            for (ti, t) in e.tracks.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    if ui.selectable_label(ti == self.track, &t.name).clicked() {
                        self.track = ti;
                        self.clip = None
                    }
                    ui.checkbox(&mut t.mute, "Mute");
                });
                let (r, response) =
                    ui.allocate_exact_size(Vec2::new(width, 58.), egui::Sense::click());
                ui.painter().rect_filled(r, 2., Color::from_rgb(35, 42, 45));
                for tick in 0..=8 {
                    let x = egui::lerp(r.x_range(), tick as f32 / 8.);
                    ui.painter().line_segment(
                        [egui::pos2(x, r.top()), egui::pos2(x, r.bottom())],
                        (1., Color::from_gray(57)),
                    );
                }
                if response.clicked() {
                    self.track = ti;
                    self.clip = None;
                    if let Some(p) = response.interact_pointer_pos() {
                        let value = ((p.x - r.left()) / width).clamp(0., 1.) * length;
                        if parameter_sheet {
                            if self.sheet_axis == 0 {
                                self.parameter = value;
                            } else if self.audio.is_none() {
                                e.parameters[self.sheet_axis - 1].initial = value;
                            }
                            if let Some(a) = &self.audio {
                                let _ = a.controls.set_named(&axis_name, value);
                            }
                        } else {
                            self.cursor = value
                        }
                    }
                }
                for (ci, c) in t.clips.iter_mut().enumerate() {
                    if c.sheet != self.sheet
                        || (parameter_sheet && c.condition_axis != self.sheet_axis)
                    {
                        continue;
                    }
                    let (start, span) = if parameter_sheet {
                        (c.min_parameter, c.max_parameter - c.min_parameter)
                    } else {
                        (c.start, c.length)
                    };
                    let x = r.left() + start / length * width;
                    if x >= r.right() {
                        continue;
                    }
                    let rect = egui::Rect::from_min_max(
                        egui::pos2(x, r.top() + 4.),
                        egui::pos2(
                            (x + span / length * width).max(x + 2.).min(r.right()),
                            r.bottom() - 4.,
                        ),
                    );
                    let hit = ui.interact(
                        rect,
                        ui.id().with(("region", ti, ci)),
                        egui::Sense::click_and_drag(),
                    );
                    if hit.clicked() || hit.dragged() {
                        self.track = ti;
                        self.clip = Some(ci)
                    }
                    if hit.dragged() && parameter_sheet {
                        c.min_parameter = (start + hit.drag_delta().x / width).clamp(0., 1. - span);
                        c.max_parameter = (c.min_parameter + span).min(1.);
                    } else if hit.dragged() {
                        c.start = (c.start + hit.drag_delta().x / width * length)
                            .clamp(0., (length - 0.01).max(0.))
                    }
                    let painter = ui.painter().with_clip_rect(rect);
                    let selected = self.track == ti && self.clip == Some(ci);
                    let accent = if selected { GOLD } else { MINT };
                    painter.rect_filled(
                        rect,
                        3.,
                        if selected {
                            Color::from_rgb(93, 78, 50)
                        } else {
                            Color::from_rgb(42, 82, 73)
                        },
                    );
                    painter.line_segment([rect.left_top(), rect.right_top()], (2., accent));
                    let a = c.choices[0];
                    if let Some(peaks) = self.peaks.get(a) {
                        let center = rect.center().y + 7.;
                        for (i, &p) in peaks.iter().enumerate() {
                            let x = rect.left() + i as f32 / peaks.len() as f32 * rect.width();
                            painter.line_segment(
                                [
                                    egui::pos2(x, center - p * 13.),
                                    egui::pos2(x, center + p * 13.),
                                ],
                                (1., accent),
                            );
                        }
                    }
                    painter.text(
                        rect.left_top() + Vec2::new(4., 4.),
                        egui::Align2::LEFT_TOP,
                        self.project.assets[a].name(),
                        egui::FontId::proportional(11.),
                        Color::WHITE,
                    );
                }
                let pos = self
                    .audio
                    .as_ref()
                    .map(|a| a.controls.position())
                    .unwrap_or(self.cursor);
                let x = r.left() + (if parameter_sheet { current } else { pos }) / length * width;
                if x <= r.right() {
                    ui.painter().line_segment(
                        [egui::pos2(x, r.top()), egui::pos2(x, r.bottom())],
                        (1.5, GOLD),
                    );
                }
                ui.add_space(8.);
            }
        });
    }
    fn event_instruments(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("Event instruments", |ui| {
            let current = self.event;
            let mut add = None;
            if ui.button("+ Nested event").clicked() {
                let mut n = self.project.events.len() + 1;
                let name = loop {
                    let name = format!("{}/Nested {n}", self.project.events[current].name);
                    if !self.project.events.iter().any(|e| e.name == name) {
                        break name;
                    }
                    n += 1
                };
                let mut child = Event::new(name);
                child.owner = Some(current);
                child.bank = self.project.events[current].bank.clone();
                add = Some(self.project.events.len());
                self.project.events.push(child);
            }
            ui.menu_button("+ Reference event", |ui| {
                for (i, e) in self.project.events.iter().enumerate() {
                    if i != current && e.owner.is_none() && ui.button(&e.name).clicked() {
                        add = Some(i);
                        ui.close_menu()
                    }
                }
            });
            if let Some(i) = add {
                let r = EventRegion::new(i, self.cursor, self.project.events[i].length);
                self.project.events[current].children.push(r);
                if let Err(e) = self.project.validate() {
                    self.project.events[current].children.pop();
                    if self.project.events[i].owner == Some(current) {
                        self.project.events.pop();
                    }
                    self.status = e.to_string()
                }
            }
            let mut edit = None;
            let mut remove = None;
            let names: Vec<_> = self.project.events[current]
                .axes()
                .map(|(name, ..)| name.to_owned())
                .collect();
            for i in 0..self.project.events[current].children.len() {
                let target = self.project.events[current].children[i].event;
                let name = self.project.events[target].name.clone();
                let region = &mut self.project.events[current].children[i];
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        if ui.button(name).clicked() {
                            edit = Some(target)
                        }
                        if ui.small_button("Detach").clicked() {
                            remove = Some(i)
                        }
                    });
                    for (label, value, min) in [
                        ("Start", &mut region.start, 0.),
                        ("Length", &mut region.length, 0.001),
                    ] {
                        ui.horizontal(|ui| {
                            ui.label(label);
                            ui.add(
                                egui::DragValue::new(value)
                                    .speed(0.02)
                                    .range(min..=3600.)
                                    .suffix(" s"),
                            );
                        });
                    }
                    Self::condition_axis(ui, &names, &mut region.condition_axis);
                    ui.add(egui::Slider::new(&mut region.gain, 0.0..=4.).text("Gain"));
                    ui.add(
                        egui::Slider::new(&mut region.min_parameter, 0.0..=region.max_parameter)
                            .text("Min"),
                    );
                    ui.add(
                        egui::Slider::new(&mut region.max_parameter, region.min_parameter..=1.)
                            .text("Max"),
                    );
                });
            }
            if let Some(i) = remove {
                let r = self.project.events[current].children.remove(i);
                if self.project.events[r.event].owner == Some(current)
                    && !self.project.events[current]
                        .children
                        .iter()
                        .any(|v| v.event == r.event)
                {
                    self.project.events[r.event].owner = None;
                }
            }
            if let Some(owner) = self.project.events[current].owner
                && ui.button("Open parent").clicked()
            {
                edit = Some(owner)
            }
            if let Some(i) = edit {
                self.event = i;
                self.track = 0;
                self.clip = None;
                self.cursor = 0.;
                self.audio = None;
            }
        });
    }
    fn condition_axis(ui: &mut egui::Ui, names: &[String], axis: &mut usize) {
        egui::ComboBox::from_label("Condition parameter")
            .selected_text(&names[*axis])
            .show_ui(ui, |ui| {
                for (i, name) in names.iter().enumerate() {
                    ui.selectable_value(axis, i, name);
                }
            });
    }
    fn edit_kind(ui: &mut egui::Ui, kind: &mut ParameterKind) {
        let mut typ = match *kind {
            ParameterKind::Continuous => 0,
            ParameterKind::Discrete(_) => 1,
            ParameterKind::Labeled(_) => 2,
        };
        let old = typ;
        egui::ComboBox::from_id_salt("kind")
            .selected_text(["Continuous", "Discrete", "Labeled"][typ])
            .show_ui(ui, |ui| {
                for (i, name) in ["Continuous", "Discrete", "Labeled"].iter().enumerate() {
                    ui.selectable_value(&mut typ, i, *name);
                }
            });
        if old != typ {
            *kind = match typ {
                1 => ParameterKind::Discrete(4),
                2 => ParameterKind::Labeled(vec!["Low".into(), "High".into()]),
                _ => ParameterKind::Continuous,
            };
        }
        match kind {
            ParameterKind::Continuous => {}
            ParameterKind::Discrete(n) => {
                ui.add(egui::DragValue::new(n).range(2..=65535).prefix("Values "));
            }
            ParameterKind::Labeled(labels) => {
                for label in labels.iter_mut() {
                    ui.text_edit_singleline(label);
                }
                if ui.button("+ Label").clicked() {
                    labels.push(format!("State {}", labels.len() + 1))
                }
                if labels.len() > 2 && ui.button("Remove last label").clicked() {
                    labels.pop();
                }
            }
        }
    }
    fn inspector(&mut self, ui: &mut egui::Ui) {
        ui.heading("Overview");
        self.event_instruments(ui);
        ui.separator();
        let e = &mut self.project.events[self.event];
        ui.strong("Event");
        ui.text_edit_singleline(&mut e.name);
        ui.horizontal(|ui| {
            ui.label("Duration");
            ui.add(
                egui::DragValue::new(&mut e.length)
                    .range(0.01..=3600.)
                    .speed(0.1)
                    .suffix(" s"),
            );
        });
        ui.checkbox(&mut e.looping, "Loop timeline");
        ui.checkbox(&mut e.persistent, "Persistent event");
        ui.horizontal(|ui| {
            ui.label("Tempo");
            ui.add(
                egui::DragValue::new(&mut e.bpm)
                    .range(20.0..=400.)
                    .suffix(" BPM"),
            );
        });
        ui.horizontal(|ui| {
            ui.label("Max instances · 0 = unlimited");
            ui.add(egui::DragValue::new(&mut e.max_instances));
        });
        ui.collapsing("Transition markers", |ui| {
            if ui.button("+ Marker at nearest beat").clicked() {
                let beat = 60. / e.bpm;
                let at = ((self.cursor / beat).round() * beat).clamp(0., e.length);
                e.transitions.push(Transition {
                    condition_axis: 0,
                    at,
                    target: 0.,
                    min_parameter: 0.5,
                    max_parameter: 1.,
                })
            }
            let mut remove = None;
            let names: Vec<_> = e.axes().map(|(name, ..)| name.to_owned()).collect();
            for (i, m) in e.transitions.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(format!("Marker {}", i + 1));
                        if ui.small_button("Remove").clicked() {
                            remove = Some(i)
                        }
                    });
                    Self::condition_axis(ui, &names, &mut m.condition_axis);
                    for (label, x) in [("At", &mut m.at), ("Jump to", &mut m.target)] {
                        ui.horizontal(|ui| {
                            ui.label(label);
                            ui.add(
                                egui::DragValue::new(x)
                                    .range(0.0..=e.length)
                                    .speed(0.02)
                                    .suffix(" s"),
                            );
                        });
                    }
                    ui.add(
                        egui::Slider::new(&mut m.min_parameter, 0.0..=m.max_parameter).text("Min"),
                    );
                    ui.add(
                        egui::Slider::new(&mut m.max_parameter, m.min_parameter..=1.).text("Max"),
                    );
                });
            }
            if let Some(i) = remove {
                e.transitions.remove(i);
            }
        });
        if e.owner.is_none() {
            ui.label("Bank assignment");
            ui.text_edit_singleline(&mut e.bank);
        }
        ui.collapsing("3D audition", |ui| {
            for (label, value) in ["X · right", "Y · up", "Z · forward"]
                .into_iter()
                .zip(&mut self.source)
            {
                ui.add(egui::Slider::new(value, -10.0..=10.).text(label));
            }
            if let Some(a) = &self.audio {
                a.controls
                    .set_position(self.source[0], self.source[1], self.source[2]);
            }
        });
        egui::ComboBox::from_id_salt("bus")
            .selected_text(&self.project.buses[e.bus].name)
            .show_ui(ui, |ui| {
                for (i, b) in self.project.buses.iter().enumerate() {
                    ui.selectable_value(&mut e.bus, i, &b.name);
                }
            });
        ui.label("Event parameter");
        ui.checkbox(&mut e.global_parameter, "Global scope");
        Self::edit_kind(ui, &mut e.parameter_kind);
        ui.text_edit_singleline(&mut e.parameter);
        ui.collapsing("Additional parameters", |ui| {
            let mut remove = None;
            for (i, p) in e.parameters.iter_mut().enumerate() {
                ui.push_id(i, |ui| {
                    ui.text_edit_singleline(&mut p.name);
                    ui.checkbox(&mut p.global, "Global scope");
                    Self::edit_kind(ui, &mut p.kind);
                    ui.add(egui::Slider::new(&mut p.initial, 0.0..=1.).text("Initial value"));
                    if let Some(a) = &self.audio
                        && let Ok(mut v) = a.controls.named(&p.name)
                        && ui
                            .add(egui::Slider::new(&mut v, 0.0..=1.).text("Audition"))
                            .changed()
                    {
                        let _ = a.controls.set_named(&p.name, v);
                    }
                    if ui.small_button("Remove parameter").clicked() {
                        remove = Some(i)
                    }
                    ui.separator();
                });
            }
            if let Some(i) = remove {
                e.parameters.remove(i);
                for axis in e
                    .tracks
                    .iter_mut()
                    .flat_map(|t| &mut t.clips)
                    .flat_map(|c| [&mut c.condition_axis, &mut c.gain_axis])
                    .chain(e.children.iter_mut().map(|r| &mut r.condition_axis))
                    .chain(e.transitions.iter_mut().map(|m| &mut m.condition_axis))
                {
                    if *axis == i + 1 {
                        *axis = 0
                    } else if *axis > i + 1 {
                        *axis -= 1
                    }
                }
                self.sheet_axis = 0;
            }
            if ui.button("+ Parameter").clicked() {
                let mut n = e.parameters.len() + 1;
                let name = loop {
                    let name = format!("Parameter {n}");
                    if !e.axes().any(|(s, ..)| s == name) {
                        break name;
                    }
                    n += 1
                };
                e.parameters.push(Parameter {
                    name,
                    kind: ParameterKind::Continuous,
                    global: false,
                    initial: 0.,
                });
            }
        });
        ui.separator();
    }
    fn deck(&mut self, ui: &mut egui::Ui) {
        ui.heading("Deck");
        let e = &mut self.project.events[self.event];
        let t = &mut e.tracks[self.track];
        ui.horizontal(|ui| {
            ui.strong("Track");
            ui.text_edit_singleline(&mut t.name);
            ui.add(egui::Slider::new(&mut t.gain, 0.0..=2.).text("Gain"));
        });
        ui.separator();
        let Some(i) = self.clip else {
            ui.weak("Select an instrument on the timeline.");
            return;
        };
        let c = &mut t.clips[i];
        let names: Vec<_> = std::iter::once(&e.parameter)
            .chain(e.parameters.iter().map(|p| &p.name))
            .collect();
        ui.horizontal(|ui| {
            for (label, axis) in [
                ("Condition", &mut c.condition_axis),
                ("Gain curve", &mut c.gain_axis),
            ] {
                ui.label(label);
                egui::ComboBox::from_id_salt(label)
                    .selected_text(names[*axis])
                    .show_ui(ui, |ui| {
                        for (i, name) in names.iter().enumerate() {
                            ui.selectable_value(axis, i, name.as_str());
                        }
                    });
            }
        });
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(180.);
                ui.strong(if c.choices.len() > 1 {
                    "Multi instrument"
                } else {
                    "Single instrument"
                });
                for (j, a) in c.choices.iter_mut().enumerate() {
                    egui::ComboBox::from_id_salt(("source", j))
                        .selected_text(self.project.assets[*a].name())
                        .show_ui(ui, |ui| {
                            for (k, v) in self.project.assets.iter().enumerate() {
                                ui.selectable_value(a, k, v.name());
                            }
                        });
                }
                ui.horizontal(|ui| {
                    if ui.button("+ Variation").clicked() {
                        c.choices.push(self.asset)
                    }
                    if c.choices.len() > 1 && ui.button("Remove last").clicked() {
                        c.choices.pop();
                    }
                });
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.set_width(155.);
                for (label, v, lo) in [
                    ("Start", &mut c.start, 0.),
                    ("Length", &mut c.length, 0.001),
                    ("Fade in", &mut c.fade_in, 0.),
                    ("Fade out", &mut c.fade_out, 0.),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(label);
                        ui.add(
                            egui::DragValue::new(v)
                                .range(lo..=3600.)
                                .speed(0.02)
                                .suffix(" s"),
                        );
                    });
                }
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.set_width(220.);
                ui.add(egui::Slider::new(&mut c.gain, 0.0..=2.).text("Gain"));
                ui.add(egui::Slider::new(&mut c.pan, -1.0..=1.).text("Pan"));
                ui.add(egui::Slider::new(&mut c.semitones, -24.0..=24.).text("Pitch (st)"));
                ui.checkbox(&mut c.repeat_sample, "Loop sample");
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.set_width(240.);
                ui.collapsing("Parameter condition and gain", |ui| {
                    ui.add(
                        egui::Slider::new(&mut c.min_parameter, 0.0..=c.max_parameter)
                            .text("Minimum"),
                    );
                    ui.add(
                        egui::Slider::new(&mut c.max_parameter, c.min_parameter..=1.)
                            .text("Maximum"),
                    );
                    ui.add(egui::Slider::new(&mut c.gain_at_max, 0.0..=2.).text("Gain at 1"));
                });
                ui.collapsing("Scatterer", |ui| {
                    let mut on = c.scatter.is_some();
                    if ui.checkbox(&mut on, "Scatter playlist").changed() {
                        c.scatter = on.then(Scatter::default)
                    }
                    if let Some(s) = &mut c.scatter {
                        ui.add(
                            egui::Slider::new(&mut s.interval_min, 0.005..=s.interval_max)
                                .logarithmic(true)
                                .text("Min interval"),
                        );
                        ui.add(
                            egui::Slider::new(&mut s.interval_max, s.interval_min..=60.)
                                .logarithmic(true)
                                .text("Max interval"),
                        );
                        ui.add(egui::Slider::new(&mut s.spread, 0.0..=1.).text("Stereo spread"));
                        ui.add(
                            egui::Slider::new(&mut s.pitch_range, 0.0..=24.).text("Pitch spread"),
                        );
                        ui.add(egui::Slider::new(&mut s.voices, 1..=64).text("Voice limit"));
                    }
                });
                ui.label("Dialogue key (optional)");
                ui.text_edit_singleline(&mut c.dialogue_key);
                ui.collapsing("Gain automation", |ui| {
                    let mut on = c.envelope.is_some();
                    if ui.checkbox(&mut on, "AHDSR envelope").changed() {
                        c.envelope = on.then_some(Envelope {
                            attack: 0.01,
                            hold: 0.,
                            decay: 0.1,
                            sustain: 0.7,
                            release: 0.2,
                        })
                    }
                    if let Some(e) = &mut c.envelope {
                        for (label, x) in [
                            ("Attack", &mut e.attack),
                            ("Hold", &mut e.hold),
                            ("Decay", &mut e.decay),
                            ("Release", &mut e.release),
                        ] {
                            ui.horizontal(|ui| {
                                ui.label(label);
                                ui.add(
                                    egui::DragValue::new(x)
                                        .range(0.0..=60.)
                                        .speed(0.01)
                                        .suffix(" s"),
                                );
                            });
                        }
                        ui.add(egui::Slider::new(&mut e.sustain, 0.0..=1.).text("Sustain"));
                    }

                    if ui.button("+ Curve point").clicked() {
                        let mut edges: Vec<_> = c.curve.iter().map(|k| k.x).collect();
                        edges.insert(0, 0.);
                        edges.push(1.);
                        let x = if c.curve.is_empty() {
                            0.
                        } else if c.curve.last().unwrap().x < 1. {
                            1.
                        } else {
                            let gap = edges
                                .windows(2)
                                .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))
                                .unwrap();
                            (gap[0] + gap[1]) * 0.5
                        };
                        if !c.curve.iter().any(|k| k.x == x) {
                            let gain = c.parameter_gain(x);
                            c.curve.push(CurvePoint { x, gain });
                            c.curve.sort_by(|a, b| a.x.total_cmp(&b.x));
                        }
                    }
                    let mut del = None;
                    for i in 0..c.curve.len() {
                        let lo = if i > 0 {
                            c.curve[i - 1].x.next_up()
                        } else {
                            0.
                        };
                        let hi = c.curve.get(i + 1).map_or(1., |k| k.x.next_down());
                        let k = &mut c.curve[i];
                        ui.push_id(i, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("At");
                                ui.add(egui::DragValue::new(&mut k.x).speed(0.01).range(lo..=hi));
                                ui.label("Gain");
                                ui.add(
                                    egui::DragValue::new(&mut k.gain)
                                        .speed(0.01)
                                        .range(0.0..=4.),
                                );
                                if ui.small_button("Remove").clicked() {
                                    del = Some(i)
                                }
                            });
                        });
                    }
                    if let Some(i) = del {
                        c.curve.remove(i);
                    }
                    let mut enabled = c.lfo.is_some();
                    if ui.checkbox(&mut enabled, "Amplitude LFO").changed() {
                        c.lfo = enabled.then_some(Modulation { hz: 2., depth: 0.5 })
                    }
                    if let Some(l) = &mut c.lfo {
                        ui.add(
                            egui::Slider::new(&mut l.hz, 0.01..=200.)
                                .logarithmic(true)
                                .text("Hz"),
                        );
                        ui.add(egui::Slider::new(&mut l.depth, 0.0..=1.).text("Depth"));
                    }
                });
            });
        });
        if ui.button("Remove instrument").clicked() {
            t.clips.remove(i);
            self.clip = None
        }
    }
    fn mixer(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Mixer");
            if ui.button("+ Bus").clicked() {
                self.project
                    .buses
                    .push(Bus::new(&format!("Bus {}", self.project.buses.len() + 1)))
            }
        });
        let names: Vec<_> = self.project.buses.iter().map(|b| b.name.clone()).collect();
        let previous = self.project.buses.clone();
        ui.add_space(12.);
        egui::ScrollArea::both().show(ui, |ui| {
            ui.horizontal_top(|ui| {
                for (i, b) in self.project.buses.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.set_width(148.);
                            ui.strong("Group bus");
                            ui.text_edit_singleline(&mut b.name);
                            ui.checkbox(&mut b.mute, "Mute");
                            egui::ComboBox::from_id_salt("output")
                                .selected_text(b.output.map_or("Master", |t| names[t].as_str()))
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut b.output, None, "Master");
                                    for (j, n) in names.iter().enumerate() {
                                        if j != i {
                                            ui.selectable_value(&mut b.output, Some(j), n);
                                        }
                                    }
                                });
                            ui.menu_button("+ Send", |ui| {
                                for (j, n) in names.iter().enumerate() {
                                    if j != i && ui.button(n).clicked() {
                                        b.sends.push(BusSend { bus: j, gain: 0.5 });
                                        ui.close_menu()
                                    }
                                }
                            });
                            let mut remove = None;
                            for (j, s) in b.sends.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::DragValue::new(&mut s.gain)
                                            .range(0.0..=4.)
                                            .speed(0.01)
                                            .prefix(format!("{} ", names[s.bus])),
                                    );
                                    if ui.small_button("-").clicked() {
                                        remove = Some(j)
                                    }
                                });
                            }
                            if let Some(j) = remove {
                                b.sends.remove(j);
                            }
                            ui.menu_button("+ Effect", |ui| {
                                for (label, fx) in [
                                    (
                                        "3-band EQ",
                                        Effect::ThreeEq {
                                            low: 1.,
                                            mid: 1.,
                                            high: 1.,
                                        },
                                    ),
                                    (
                                        "Compressor",
                                        Effect::Compressor {
                                            threshold: 0.3,
                                            ratio: 4.,
                                            attack_ms: 5.,
                                            release_ms: 80.,
                                            sidechain: None,
                                        },
                                    ),
                                    ("Gain", Effect::Gain(1.)),
                                    ("Limiter", Effect::Limiter(0.8)),
                                    ("Distortion", Effect::Distortion(1.5)),
                                ] {
                                    if ui.button(label).clicked() {
                                        b.effects.push(fx);
                                        ui.close_menu()
                                    }
                                }
                            });
                            let mut remove = None;
                            for (j, fx) in b.effects.iter_mut().enumerate() {
                                ui.push_id(("effect", j), |ui| {
                                    let drag =
                                        |ui: &mut egui::Ui,
                                         v: &mut f32,
                                         min: f32,
                                         max: f32,
                                         label: &str| {
                                            ui.add(
                                                egui::DragValue::new(v)
                                                    .range(min..=max)
                                                    .speed(0.01)
                                                    .prefix(label),
                                            );
                                        };
                                    match fx {
                                        Effect::Gain(v) => drag(ui, v, 0., 16., "Gain "),
                                        Effect::Distortion(v) => drag(ui, v, 0., 16., "Drive "),
                                        Effect::Limiter(v) => drag(ui, v, 0., 1., "Ceiling "),
                                        Effect::ThreeEq { low, mid, high } => {
                                            ui.label("3-band EQ");
                                            for (label, v) in
                                                [("Low ", low), ("Mid ", mid), ("High ", high)]
                                            {
                                                drag(ui, v, 0., 4., label)
                                            }
                                        }
                                        Effect::Compressor {
                                            threshold,
                                            ratio,
                                            attack_ms,
                                            release_ms,
                                            sidechain,
                                        } => {
                                            ui.label("Compressor");
                                            drag(ui, threshold, 0.001, 1., "Threshold ");
                                            drag(ui, ratio, 1., 40., "Ratio ");
                                            drag(ui, attack_ms, 0.1, 1000., "Attack ms ");
                                            drag(ui, release_ms, 1., 5000., "Release ms ");
                                            egui::ComboBox::from_id_salt("detector")
                                                .selected_text(
                                                    sidechain
                                                        .map_or("Input", |j| names[j].as_str()),
                                                )
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(sidechain, None, "Input");
                                                    for (j, n) in names.iter().enumerate() {
                                                        if j != i {
                                                            ui.selectable_value(
                                                                sidechain,
                                                                Some(j),
                                                                n,
                                                            );
                                                        }
                                                    }
                                                });
                                        }
                                    }
                                    if ui.small_button("Remove effect").clicked() {
                                        remove = Some(j)
                                    }
                                });
                            }
                            if let Some(j) = remove {
                                b.effects.remove(j);
                            }

                            ui.add(
                                egui::Slider::new(&mut b.gain, 0.0..=2.)
                                    .vertical()
                                    .text("Gain"),
                            );
                            ui.separator();
                            ui.label("Low-pass · Hz");
                            ui.add(
                                egui::Slider::new(&mut b.lowpass_hz, 20.0..=24000.)
                                    .logarithmic(true),
                            );
                            ui.label("Delay · 250 ms");
                            ui.add(egui::Slider::new(&mut b.delay_mix, 0.0..=1.));
                        });
                    });
                }
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(100.);
                    ui.label(RichText::new("Master").color(MINT));
                    ui.add(
                        egui::Slider::new(&mut self.project.master, 0.0..=2.)
                            .vertical()
                            .text("Gain"),
                    );
                });
            });
        });
        ui.separator();
        ui.horizontal(|ui| {
            if ui.button("+ VCA").clicked() {
                self.project.vcas.push(Vca {
                    name: format!("VCA {}", self.project.vcas.len() + 1),
                    gain: 1.,
                    members: vec![],
                })
            }
            if ui.button("Capture snapshot").clicked() {
                self.project
                    .capture(format!("Snapshot {}", self.project.snapshots.len() + 1))
            }
        });
        for v in &mut self.project.vcas {
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut v.name).desired_width(90.));
                ui.add(egui::Slider::new(&mut v.gain, 0.0..=2.).text("Gain"));
                for (i, b) in self.project.buses.iter().enumerate() {
                    let mut enabled = v.members.contains(&i);
                    if ui.checkbox(&mut enabled, &b.name).changed() {
                        if enabled {
                            v.members.push(i)
                        } else {
                            v.members.retain(|k| *k != i)
                        }
                    }
                }
            });
        }
        let mut recall = None;
        for (i, s) in self.project.snapshots.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut s.name).desired_width(120.));
                if ui.button("Recall").clicked() {
                    recall = Some(i)
                }
            });
        }
        if let Some(i) = recall {
            let _ = self.project.recall(i);
            if let Some(c) = &self.live {
                let _ = c.send(&live::LiveCommand::FadeSnapshot(i, 0.25));
            }
        }
        if self.project.buses != previous
            && let Err(e) = self.project.validate()
        {
            self.project.buses = previous;
            self.status = e.to_string();
        }
        if let Some(audio) = &self.audio {
            if self.project.buses != self.checkpoint.buses
                || self.project.master != self.checkpoint.master
                || self.project.vcas != self.checkpoint.vcas
            {
                let _ = audio.controls.set_routing(&self.project);
            }
            let id = self.project.events[self.event].bus;
            let b = &self.project.buses[id];
            audio
                .controls
                .set_mix(self.project.group_level(id), b.lowpass_hz, b.delay_mix);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_pages_and_all_inspectors_produce_draw_commands() {
        let mut studio = Studio::default();
        let ctx = egui::Context::default();
        for page in [Page::Timeline, Page::Mixer, Page::Sandbox, Page::Profiler] {
            for browser in [Browser::Events, Browser::Assets, Browser::Banks] {
                studio.page = page;
                studio.browser = browser;
                studio.clip = Some(0);
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(1220., 780.),
                    )),
                    ..Default::default()
                };
                let output = ctx.run(input, |ctx| studio.ui(ctx));
                assert!(!output.shapes.is_empty());
            }
        }
    }
}
