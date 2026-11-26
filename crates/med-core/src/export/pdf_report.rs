use crate::error::{CoreError, CoreResult};
use crate::export::ExportOptions;
use crate::models::{BloodPressureEntry, DailyLogEntry, Medication, SeizureEntry};
use crate::storage::Database;
use crate::storage::stats::{compute_bp_stats, compute_seizure_stats};
use chrono::Local;
use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point};
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, LineCap, LineJoin, Stroke};
use krilla::text::{Font, TextDirection};

const PAGE_W: f32 = 595.28; // A4 width in pt
const PAGE_H: f32 = 841.89; // A4 height in pt
const MARGIN_X: f32 = 40.0;
const MARGIN_TOP: f32 = 44.0;
const MARGIN_BOTTOM: f32 = 46.0;
const CONTENT_W: f32 = PAGE_W - 2.0 * MARGIN_X;

// Krilla's Page borrows Document mutably, so we build structured layout commands first
// and render page-by-page cleanly without self-referential borrows.
enum DrawOp {
    Text {
        x: f32,
        y: f32,
        size: f32,
        bold: bool,
        color: (u8, u8, u8),
        text: String,
    },
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: (u8, u8, u8),
    },
    HLine {
        x1: f32,
        x2: f32,
        y: f32,
        width: f32,
        color: (u8, u8, u8),
    },
}

struct ReportLayout {
    pages: Vec<Vec<DrawOp>>,
    y: f32,
}

#[derive(Clone, Copy)]
struct TextStyle {
    size: f32,
    bold: bool,
    color: (u8, u8, u8),
    line_height: f32,
}

impl ReportLayout {
    fn new() -> Self {
        Self {
            pages: vec![Vec::new()],
            y: MARGIN_TOP,
        }
    }

    fn current_ops(&mut self) -> &mut Vec<DrawOp> {
        self.pages.last_mut().expect("at least one page")
    }

    fn ensure_space(&mut self, needed: f32) {
        if self.y + needed > PAGE_H - MARGIN_BOTTOM {
            self.pages.push(Vec::new());
            self.y = MARGIN_TOP;
        }
    }

    fn add_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: (u8, u8, u8)) {
        self.current_ops().push(DrawOp::Rect { x, y, w, h, color });
    }

    fn add_hline(&mut self, y: f32, width: f32, color: (u8, u8, u8)) {
        self.current_ops().push(DrawOp::HLine {
            x1: MARGIN_X,
            x2: PAGE_W - MARGIN_X,
            y,
            width,
            color,
        });
    }

    fn add_text(&mut self, x: f32, y: f32, size: f32, bold: bool, color: (u8, u8, u8), text: impl Into<String>) {
        self.current_ops().push(DrawOp::Text {
            x,
            y,
            size,
            bold,
            color,
            text: text.into(),
        });
    }

    fn add_section_heading(&mut self, title: &str) {
        self.ensure_space(34.0);
        self.y += 8.0;
        self.add_rect(MARGIN_X, self.y - 13.0, CONTENT_W, 20.0, (238, 246, 245));
        self.add_text(MARGIN_X + 8.0, self.y + 1.0, 11.5, true, (15, 118, 110), title);
        self.y += 18.0;
    }

    fn add_wrapped_lines(&mut self, x: f32, max_chars: usize, style: TextStyle, text: &str) {
        for line in wrap_text(text, max_chars) {
            self.ensure_space(style.line_height + 2.0);
            let y = self.y;
            self.add_text(x, y, style.size, style.bold, style.color, line);
            self.y += style.line_height;
        }
    }

    fn render(self) -> CoreResult<Vec<u8>> {
        let font_regular = Font::new(dejavu::sans::regular().to_vec().into(), 0)
            .ok_or_else(|| CoreError::Export("Nie udało się załadować fontu DejaVu Sans.".into()))?;
        let font_bold = Font::new(dejavu::sans::bold().to_vec().into(), 0)
            .ok_or_else(|| CoreError::Export("Nie udało się załadować fontu DejaVu Sans Bold.".into()))?;

        let mut document = Document::new();
        let total_pages = self.pages.len();

        for (idx, ops) in self.pages.into_iter().enumerate() {
            let settings = PageSettings::from_wh(PAGE_W, PAGE_H)
                .ok_or_else(|| CoreError::Export("Nieprawidłowy rozmiar strony A4.".into()))?;
            let mut page = document.start_page_with(settings);
            let mut surface = page.surface();

            for op in ops {
                match op {
                    DrawOp::Rect { x, y, w, h, color } => {
                        let mut pb = PathBuilder::new();
                        pb.move_to(x, y);
                        pb.line_to(x + w, y);
                        pb.line_to(x + w, y + h);
                        pb.line_to(x, y + h);
                        pb.close();
                        if let Some(path) = pb.finish() {
                            surface.set_stroke(None);
                            surface.set_fill(Some(make_fill(color)));
                            surface.draw_path(&path);
                        }
                    }
                    DrawOp::HLine { x1, x2, y, width, color } => {
                        let mut pb = PathBuilder::new();
                        pb.move_to(x1, y);
                        pb.line_to(x2, y);
                        if let Some(path) = pb.finish() {
                            surface.set_fill(None);
                            surface.set_stroke(Some(Stroke {
                                paint: rgb::Color::new(color.0, color.1, color.2).into(),
                                width,
                                miter_limit: 4.0,
                                line_cap: LineCap::Butt,
                                line_join: LineJoin::Miter,
                                opacity: NormalizedF32::ONE,
                                dash: None,
                            }));
                            surface.draw_path(&path);
                        }
                    }
                    DrawOp::Text { x, y, size, bold, color, text } => {
                        surface.set_stroke(None);
                        surface.set_fill(Some(make_fill(color)));
                        let font = if bold {
                            font_bold.clone()
                        } else {
                            font_regular.clone()
                        };
                        surface.draw_text(
                            Point::from_xy(x, y),
                            font,
                            size,
                            &text,
                            false,
                            TextDirection::Auto,
                        );
                    }
                }
            }

            // Footer on every page
            let footer_y = PAGE_H - 24.0;
            surface.set_stroke(None);
            surface.set_fill(Some(make_fill((110, 118, 129))));
            surface.draw_text(
                Point::from_xy(MARGIN_X, footer_y),
                font_regular.clone(),
                8.0,
                "Wygenerowano lokalnie w aplikacji Med Journal — materiał pomocniczy do konsultacji lekarskiej",
                false,
                TextDirection::Auto,
            );
            let page_label = format!("Strona {} / {}", idx + 1, total_pages);
            surface.draw_text(
                Point::from_xy(PAGE_W - MARGIN_X - 58.0, footer_y),
                font_regular.clone(),
                8.0,
                &page_label,
                false,
                TextDirection::Auto,
            );

            surface.finish();
            page.finish();
        }

        document
            .finish()
            .map_err(|e| CoreError::Export(format!("Błąd generowania PDF: {e:?}")))
    }
}

fn make_fill(color: (u8, u8, u8)) -> Fill {
    Fill {
        paint: rgb::Color::new(color.0, color.1, color.2).into(),
        opacity: NormalizedF32::ONE,
        rule: Default::default(),
    }
}

impl Database {
    pub fn export_pdf(&self, options: &ExportOptions) -> CoreResult<Vec<u8>> {
        let filter = options.date_filter();
        let settings = self.get_settings()?;
        let meds = if options.include_medications {
            self.list_medications(false)?
        } else {
            Vec::new()
        };
        let bp_entries = if options.include_blood_pressure {
            self.list_blood_pressure(&filter)?
        } else {
            Vec::new()
        };
        let seizures = if options.include_seizures {
            self.list_seizures(&filter)?
        } else {
            Vec::new()
        };
        let daily_logs = if options.include_daily_logs {
            self.list_daily_logs(&filter)?
        } else {
            Vec::new()
        };

        let mut layout = ReportLayout::new();

        // Title banner
        layout.add_text(
            MARGIN_X,
            layout.y,
            17.0,
            true,
            (17, 24, 39),
            "Med Journal — Raport zdrowotny",
        );
        layout.y += 16.0;

        let generated_at = Local::now().format("%Y-%m-%d %H:%M").to_string();
        let range_label = match (&filter.from, &filter.to) {
            (Some(f), Some(t)) => format!("{f} — {t}"),
            (Some(f), None) => format!("od {f}"),
            (None, Some(t)) => format!("do {t}"),
            (None, None) => "Wszystkie zapisane dane".to_string(),
        };
        layout.add_text(
            MARGIN_X,
            layout.y,
            9.0,
            false,
            (75, 85, 99),
            format!("Zakres: {range_label}   |   Wygenerowano: {generated_at}"),
        );
        layout.y += 13.0;

        if !settings.patient_label.is_empty() || !settings.diagnosis_note.is_empty() {
            let mut info_parts = Vec::new();
            if !settings.patient_label.is_empty() {
                info_parts.push(format!("Pacjent: {}", settings.patient_label));
            }
            if !settings.diagnosis_note.is_empty() {
                info_parts.push(format!("Kontekst kliniczny: {}", settings.diagnosis_note));
            }
            layout.add_wrapped_lines(
                MARGIN_X,
                92,
                TextStyle {
                    size: 9.0,
                    bold: false,
                    color: (31, 41, 55),
                    line_height: 12.0,
                },
                &info_parts.join("   |   "),
            );
        }

        layout.add_hline(layout.y + 2.0, 1.0, (15, 118, 110));
        layout.y += 12.0;

        if options.include_medications {
            render_medications_section(&mut layout, &meds);
        }
        if options.include_blood_pressure {
            render_bp_section(&mut layout, &bp_entries);
        }
        if options.include_seizures {
            render_seizures_section(&mut layout, &seizures);
        }
        if options.include_daily_logs {
            render_daily_logs_section(&mut layout, &daily_logs);
        }

        layout.render()
    }
}

fn render_medications_section(layout: &mut ReportLayout, meds: &[Medication]) {
    layout.add_section_heading("1. Przyjmowane leki i dawkowanie");
    if meds.is_empty() {
        layout.add_text(MARGIN_X, layout.y, 9.0, false, (107, 114, 128), "Brak zapisanych leków.");
        layout.y += 16.0;
        return;
    }

    for med in meds {
        layout.ensure_space(28.0);
        let status = if med.active { "aktywny" } else { "zakończony" };
        let header = format!(
            "• {} — {} ({}) [{}]",
            med.name,
            med.dosage,
            med.category.label_pl(),
            status
        );
        layout.add_wrapped_lines(
            MARGIN_X + 4.0,
            90,
            TextStyle {
                size: 9.2,
                bold: true,
                color: (17, 24, 39),
                line_height: 12.0,
            },
            &header,
        );

        let mut details = Vec::new();
        if !med.schedule.is_empty() {
            details.push(format!("Schemat: {}", med.schedule));
        }
        if let Some(start) = &med.started_at {
            details.push(format!("Od: {start}"));
        }
        if let Some(changed) = &med.changed_at {
            details.push(format!("Zmiana dawki: {changed}"));
        }
        if !med.notes.is_empty() {
            details.push(format!("Uwagi: {}", med.notes));
        }
        if !details.is_empty() {
            layout.add_wrapped_lines(
                MARGIN_X + 14.0,
                88,
                TextStyle {
                    size: 8.5,
                    bold: false,
                    color: (75, 85, 99),
                    line_height: 11.0,
                },
                &details.join("  |  "),
            );
        }
        layout.y += 3.0;
    }
}

fn render_bp_section(layout: &mut ReportLayout, entries: &[BloodPressureEntry]) {
    layout.add_section_heading("2. Dzienniczek ciśnienia tętniczego (PTNT / ESC HBPM)");
    if entries.is_empty() {
        layout.add_text(
            MARGIN_X,
            layout.y,
            9.0,
            false,
            (107, 114, 128),
            "Brak pomiarów ciśnienia w wybranym zakresie dat.",
        );
        layout.y += 16.0;
        return;
    }

    let stats = compute_bp_stats(entries);
    let avg_line = format!(
        "Liczba pomiarów: {}   |   Średnia: {}/{} mmHg   |   Śr. puls: {} ud./min   |   >=135/85 (próg domowy): {}   |   Arytmia: {}",
        stats.count,
        stats.avg_systolic.map(|v| v.to_string()).unwrap_or_else(|| "-".into()),
        stats.avg_diastolic.map(|v| v.to_string()).unwrap_or_else(|| "-".into()),
        stats.avg_pulse.map(|v| v.to_string()).unwrap_or_else(|| "-".into()),
        stats.elevated_home_count,
        stats.arrhythmia_count,
    );
    layout.add_wrapped_lines(
        MARGIN_X,
        95,
        TextStyle {
            size: 8.8,
            bold: true,
            color: (31, 41, 55),
            line_height: 12.0,
        },
        &avg_line,
    );

    let morning_str = match (stats.morning_avg_systolic, stats.morning_avg_diastolic) {
        (Some(s), Some(d)) => format!("{s}/{d} mmHg"),
        _ => "brak".into(),
    };
    let evening_str = match (stats.evening_avg_systolic, stats.evening_avg_diastolic) {
        (Some(s), Some(d)) => format!("{s}/{d} mmHg"),
        _ => "brak".into(),
    };
    layout.add_text(
        MARGIN_X,
        layout.y,
        8.5,
        false,
        (75, 85, 99),
        format!("Średnia poranna: {morning_str}   |   Średnia wieczorna: {evening_str}"),
    );
    layout.y += 14.0;

    let draw_table_header = |l: &mut ReportLayout| {
        l.add_rect(MARGIN_X, l.y - 10.0, CONTENT_W, 15.0, (243, 244, 246));
        let y = l.y;
        l.add_text(MARGIN_X + 3.0, y, 8.0, true, (31, 41, 55), "Data i godz.");
        l.add_text(MARGIN_X + 92.0, y, 8.0, true, (31, 41, 55), "Pora");
        l.add_text(MARGIN_X + 144.0, y, 8.0, true, (31, 41, 55), "Śr. BP");
        l.add_text(MARGIN_X + 202.0, y, 8.0, true, (31, 41, 55), "Puls");
        l.add_text(MARGIN_X + 240.0, y, 8.0, true, (31, 41, 55), "Ocena / Seria");
        l.add_text(MARGIN_X + 372.0, y, 8.0, true, (31, 41, 55), "Kontekst / Uwagi");
        l.y += 14.0;
    };

    layout.ensure_space(32.0);
    draw_table_header(layout);

    for e in entries {
        if layout.y + 24.0 > PAGE_H - MARGIN_BOTTOM {
            layout.pages.push(Vec::new());
            layout.y = MARGIN_TOP;
            draw_table_header(layout);
        }

        let dt_short = e.measured_at.replace('T', " ");
        let dt_short = dt_short.get(..16).unwrap_or(&dt_short);
        let avg_bp = format!("{}/{}", e.avg_systolic, e.avg_diastolic);
        let hr = e.avg_pulse.map(|p| p.to_string()).unwrap_or_else(|| "-".into());
        let mut status = e.category.label_pl().to_string();
        if let (Some(s2), Some(d2)) = (e.systolic_2, e.diastolic_2) {
            status = format!("{} ({}/{} & {}/{})", short_bp_cat(e.category), e.systolic, e.diastolic, s2, d2);
        }
        let mut ctx_parts = vec![e.arm.label_pl().to_string()];
        if e.arrhythmia_detected {
            ctx_parts.push("ARYTMIA".into());
        }
        if !e.symptoms.is_empty() {
            ctx_parts.push(e.symptoms.join(", "));
        }
        if !e.notes.is_empty() {
            ctx_parts.push(e.notes.clone());
        }
        let ctx_text = truncate_chars(&ctx_parts.join("; "), 32);

        let y = layout.y;
        let bp_color = if e.category.is_elevated_home() {
            (185, 28, 28)
        } else {
            (17, 24, 39)
        };
        layout.add_text(MARGIN_X + 3.0, y, 8.0, false, (31, 41, 55), dt_short);
        layout.add_text(MARGIN_X + 92.0, y, 8.0, false, (55, 65, 81), e.day_period.label_pl());
        layout.add_text(MARGIN_X + 144.0, y, 8.2, true, bp_color, avg_bp);
        layout.add_text(MARGIN_X + 202.0, y, 8.0, false, (31, 41, 55), hr);
        layout.add_text(MARGIN_X + 240.0, y, 7.8, false, (55, 65, 81), truncate_chars(&status, 27));
        layout.add_text(MARGIN_X + 372.0, y, 7.8, false, (75, 85, 99), ctx_text);
        layout.add_hline(y + 4.0, 0.35, (229, 231, 235));
        layout.y += 14.0;
    }
    layout.y += 6.0;
}

fn render_seizures_section(layout: &mut ReportLayout, entries: &[SeizureEntry]) {
    layout.add_section_heading("3. Dzienniczek napadów padaczkowych (ILAE)");
    if entries.is_empty() {
        layout.add_text(
            MARGIN_X,
            layout.y,
            9.0,
            false,
            (107, 114, 128),
            "Brak zarejestrowanych napadów w wybranym zakresie dat.",
        );
        layout.y += 16.0;
        return;
    }

    let today = Local::now().date_naive();
    let stats = compute_seizure_stats(entries, today);
    let triggers_summary = if stats.top_triggers.is_empty() {
        "brak".to_string()
    } else {
        stats
            .top_triggers
            .iter()
            .take(3)
            .map(|t| format!("{} ({}x)", t.name, t.count))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let avg_dur = stats
        .avg_duration_seconds
        .map(format_duration)
        .unwrap_or_else(|| "brak danych".into());

    layout.add_wrapped_lines(
        MARGIN_X,
        95,
        TextStyle {
            size: 8.8,
            bold: true,
            color: (31, 41, 55),
            line_height: 12.0,
        },
        &format!(
            "Liczba napadów w zakresie: {}   |   Średni czas trwania: {}   |   Najczęstsze wyzwalacze: {}",
            stats.total_count, avg_dur, triggers_summary
        ),
    );
    layout.y += 4.0;

    let body_dark = TextStyle {
        size: 8.4,
        bold: false,
        color: (17, 24, 39),
        line_height: 11.0,
    };
    let body_muted = TextStyle {
        size: 8.4,
        bold: false,
        color: (55, 65, 81),
        line_height: 11.0,
    };
    let body_warn = TextStyle {
        size: 8.4,
        bold: true,
        color: (180, 83, 9),
        line_height: 11.0,
    };
    let body_note = TextStyle {
        size: 8.3,
        bold: false,
        color: (75, 85, 99),
        line_height: 11.0,
    };

    for e in entries {
        layout.ensure_space(68.0);
        let dt = e.occurred_at.replace('T', " ");
        let dt = dt.get(..16).unwrap_or(&dt);
        let dur = e
            .duration_seconds
            .map(|s| {
                let tag = if e.used_stopwatch { " [stoper]" } else { "" };
                format!("{}{tag}", format_duration(s))
            })
            .unwrap_or_else(|| "nieokreślony".into());

        layout.add_rect(MARGIN_X, layout.y - 10.0, CONTENT_W, 15.0, (254, 242, 242));
        layout.add_text(
            MARGIN_X + 5.0,
            layout.y,
            8.8,
            true,
            (153, 27, 27),
            format!(
                "{dt}  |  Czas: {dur}  |  Świadomość: {}  |  Opis: {}",
                e.consciousness.label_pl(),
                e.reporter.label_pl()
            ),
        );
        layout.y += 14.0;

        if !e.seizure_types.is_empty() {
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_dark,
                &format!("Objawy/typ: {}", e.seizure_types.join(", ")),
            );
        }
        if e.aura_present {
            let aura_desc = if e.aura_symptoms.is_empty() {
                "wystąpiła".to_string()
            } else {
                e.aura_symptoms.join(", ")
            };
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_muted,
                &format!("Aura: {aura_desc}"),
            );
        }
        if !e.triggers.is_empty() {
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_muted,
                &format!("Wyzwalacze: {}", e.triggers.join(", ")),
            );
        }
        if !e.post_ictal_symptoms.is_empty() || e.recovery_minutes.is_some() {
            let mut post = Vec::new();
            if !e.post_ictal_symptoms.is_empty() {
                post.push(e.post_ictal_symptoms.join(", "));
            }
            if let Some(mins) = e.recovery_minutes {
                post.push(format!("powrót do siebie: {mins} min"));
            }
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_muted,
                &format!("Po napadzie: {}", post.join(" | ")),
            );
        }

        let mut safety = Vec::new();
        if e.injury_occurred {
            let d = if e.injury_details.is_empty() {
                "Uraz: tak".into()
            } else {
                format!("Uraz: {}", e.injury_details)
            };
            safety.push(d);
        }
        if e.rescue_med_given {
            let d = if e.rescue_med_details.is_empty() {
                "Podano lek doraźny".into()
            } else {
                format!("Lek doraźny: {}", e.rescue_med_details)
            };
            safety.push(d);
        }
        if e.emergency_called {
            safety.push("Wezwano pogotowie".into());
        }
        if !safety.is_empty() {
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_warn,
                &format!("Bezpieczeństwo: {}", safety.join(" | ")),
            );
        }
        if !e.notes.is_empty() {
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_note,
                &format!("Notatki: {}", e.notes),
            );
        }
        layout.y += 6.0;
    }
}

fn render_daily_logs_section(layout: &mut ReportLayout, logs: &[DailyLogEntry]) {
    layout.add_section_heading("4. Dziennik codzienny (leki, sen, skutki uboczne, cykl)");
    if logs.is_empty() {
        layout.add_text(
            MARGIN_X,
            layout.y,
            9.0,
            false,
            (107, 114, 128),
            "Brak wpisów dziennych w wybranym zakresie dat.",
        );
        layout.y += 16.0;
        return;
    }

    for log in logs {
        layout.ensure_space(26.0);
        let mut parts = vec![
            format!("Leki: {}", if log.meds_taken { "przyjęte" } else { "POMINIĘTE" }),
        ];
        if !log.missed_meds_note.is_empty() {
            parts.push(format!("({})", log.missed_meds_note));
        }
        if let Some(h) = log.sleep_hours {
            let q = log
                .sleep_quality
                .map(|sq| format!(" ({})", sq.label_pl()))
                .unwrap_or_default();
            parts.push(format!("Sen: {h:.1} h{q}"));
        } else if let Some(sq) = log.sleep_quality {
            parts.push(format!("Sen: {}", sq.label_pl()));
        }
        if let Some(stress) = log.stress_level {
            parts.push(format!("Stres: {stress}/5"));
        }
        if let Some(phase) = log.cycle_phase
            && phase != crate::models::CyclePhase::None
        {
            parts.push(format!("Cykl: {}", phase.label_pl()));
        }
        if !log.side_effects.is_empty() {
            parts.push(format!("Skutki uboczne: {}", log.side_effects.join(", ")));
        }
        if !log.notes.is_empty() {
            parts.push(format!("Uwagi: {}", log.notes));
        }

        layout.add_wrapped_lines(
            MARGIN_X,
            94,
            TextStyle {
                size: 8.4,
                bold: false,
                color: (31, 41, 55),
                line_height: 11.5,
            },
            &format!("{} — {}", log.date, parts.join("  |  ")),
        );
        layout.add_hline(layout.y - 3.0, 0.3, (229, 231, 235));
        layout.y += 3.0;
    }
}

fn short_bp_cat(cat: crate::classification::BpCategory) -> &'static str {
    use crate::classification::BpCategory;
    match cat {
        BpCategory::Hypotension => "Niedociśn.",
        BpCategory::Optimal => "Optymalne",
        BpCategory::Normal => "Prawidłowe",
        BpCategory::HighNormal => "Wys. praw.",
        BpCategory::HypertensionGrade1 => "Nadciśn. I",
        BpCategory::HypertensionGrade2 => "Nadciśn. II",
        BpCategory::HypertensionGrade3 => "Nadciśn. III",
    }
}

fn format_duration(secs: u32) -> String {
    let m = secs / 60;
    let s = secs % 60;
    if m > 0 {
        format!("{m} min {s:02} s")
    } else {
        format!("{s} s")
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        text.to_string()
    } else {
        let mut s: String = chars.into_iter().take(max_chars.saturating_sub(1)).collect();
        s.push('…');
        s
    }
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let cur_len = current.chars().count();
            let word_len = word.chars().count();
            if cur_len == 0 {
                current.push_str(word);
            } else if cur_len + 1 + word_len <= max_chars {
                current.push(' ');
                current.push_str(word);
            } else {
                lines.push(std::mem::take(&mut current));
                current.push_str(word);
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}
