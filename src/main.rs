mod storage;

use eframe::egui;
use storage::Storage;
use chrono::Local;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    
    eframe::run_native(
        "Zen Journal",
        options,
        Box::new(|_cc| Box::new(ZenJournal::new())),
    )
}

#[derive(PartialEq)]
enum Mode {
    Writing,
    Archive,
    Settings,
}

struct ZenJournal {
    storage: Storage,
    mode: Mode,
    today_date: String,
    today_content: String,
    journal_content: String,
    search_query: String,
    last_date_check: chrono::NaiveDate,
}

impl ZenJournal {
    fn new() -> Self {
        let storage = Storage::new();
        storage.aggregate_if_needed();
        
        let (date, content) = storage.load_today();
        let journal = storage.load_journal();

        Self {
            storage,
            mode: Mode::Writing,
            today_date: date,
            today_content: content,
            journal_content: journal,
            search_query: String::new(),
            last_date_check: Local::now().date_naive(),
        }
    }

    fn save(&mut self) {
        self.storage.save_today(&self.today_date, &self.today_content);
    }

    fn sync(&mut self) {
        self.save();
        self.storage.aggregate_if_needed();
        let (date, content) = self.storage.load_today();
        self.today_date = date;
        self.today_content = content;
        self.journal_content = self.storage.load_journal();
        self.last_date_check = Local::now().date_naive();
    }
}

impl eframe::App for ZenJournal {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Automatic midnight date-change detection
        let current_date = Local::now().date_naive();
        if current_date > self.last_date_check {
            self.sync();
        }

        // Apply low contrast dark theme
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(30, 30, 30);
        visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(30, 30, 30);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(45, 45, 45);
        ctx.set_visuals(visuals);

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.selectable_label(self.mode == Mode::Writing, "Write").clicked() {
                    self.mode = Mode::Writing;
                }
                if ui.selectable_label(self.mode == Mode::Archive, "Journal").clicked() {
                    self.journal_content = self.storage.load_journal();
                    self.mode = Mode::Archive;
                }
                if ui.selectable_label(self.mode == Mode::Settings, "Settings").clicked() {
                    self.mode = Mode::Settings;
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            match self.mode {
                Mode::Writing => {
                    ui.vertical_centered(|ui| {
                        ui.add_space(20.0);
                        ui.heading(&self.today_date);
                        ui.add_space(20.0);
                    });

                    let text_edit = egui::TextEdit::multiline(&mut self.today_content)
                        .hint_text("Write your thoughts here...")
                        .desired_width(f32::INFINITY)
                        .desired_rows(20)
                        .frame(false);
                    
                    if ui.add_sized(ui.available_size(), text_edit).changed() {
                        self.save();
                    }
                }
                Mode::Archive => {
                    ui.horizontal(|ui| {
                        ui.label("Search:");
                        ui.text_edit_singleline(&mut self.search_query);
                        if ui.button("Clear").clicked() {
                            self.search_query.clear();
                        }
                    });
                    ui.separator();
                    
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let mut content = if self.search_query.is_empty() {
                            self.journal_content.clone()
                        } else {
                            self.journal_content
                                .lines()
                                .filter(|line| line.to_lowercase().contains(&self.search_query.to_lowercase()))
                                .collect::<Vec<_>>()
                                .join("\n")
                        };
                        ui.add_sized(
                            ui.available_size(),
                            egui::TextEdit::multiline(&mut content)
                                .desired_width(f32::INFINITY)
                                .interactive(true) // Allow selection
                        );
                    });
                }
                Mode::Settings => {
                    ui.heading("Settings");
                    ui.add_space(10.0);
                    
                    ui.label("Date Format:");
                    ui.radio_value(&mut self.storage.config.date_format, 1, "Tuesday 20 January 2026");
                    ui.radio_value(&mut self.storage.config.date_format, 2, "2026-01-20 (Tue)");
                    ui.radio_value(&mut self.storage.config.date_format, 3, "Jan 20, 2026");
                    
                    ui.add_space(10.0);
                    ui.checkbox(&mut self.storage.config.add_separator, "Add separator (---) between entries");

                    if ui.button("Apply & Save Settings").clicked() {
                        let config_path = self.storage.data_dir.join("config.toml");
                        let content = toml::to_string(&self.storage.config).unwrap_or_default();
                        std::fs::write(config_path, content).ok();
                        self.today_date = self.storage.format_date(Local::now());
                    }
                }
            }
        });

        // Auto-save every 10 seconds or so (actually saving on change now, but good to have)
        if ctx.input(|i| i.time) % 10.0 < 0.1 {
            self.save();
        }
    }
}
