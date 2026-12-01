use crate::error::{CoreError, CoreResult};
use crate::export::ExportOptions;
use crate::export::pdf_charts;
use crate::i18n::{Locale, format_duration, t, tf, translate_tag};
use crate::models::{
    BloodPressureEntry, DailyLogEntry, IntakeStatus, Medication, MedicationIntake,
    MedicationRelation, SeizureEntry,
};
use crate::storage::Database;
use crate::storage::stats::{compute_bp_stats, compute_seizure_stats};
use chrono::Local;
use krilla::Document;
use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point};
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{Fill, LineCap, LineJoin, Stroke, StrokeDash};
use krilla::text::{Font, TextDirection};

pub(super) const PAGE_W: f32 = 595.28; // A4 width in pt
pub(super) const PAGE_H: f32 = 841.89; // A4 height in pt
pub(super) const MARGIN_X: f32 = 40.0;
const MARGIN_TOP: f32 = 44.0;
const MARGIN_BOTTOM: f32 = 46.0;
pub(super) const CONTENT_W: f32 = PAGE_W - 2.0 * MARGIN_X;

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
    RectOutline {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        width: f32,
        color: (u8, u8, u8),
    },
    Polyline {
        points: Vec<(f32, f32)>,
        width: f32,
        color: (u8, u8, u8),
        dash: Option<Vec<f32>>,
    },
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
        color: (u8, u8, u8),
    },
}

pub(super) struct ReportLayout {
    pages: Vec<Vec<DrawOp>>,
    pub(super) y: f32,
    pub(super) locale: Locale,
}

#[derive(Clone, Copy)]
struct TextStyle {
    size: f32,
    bold: bool,
    color: (u8, u8, u8),
    line_height: f32,
}

impl ReportLayout {
    fn new(locale: Locale) -> Self {
        Self {
            pages: vec![Vec::new()],
            y: MARGIN_TOP,
            locale,
        }
    }

    fn current_ops(&mut self) -> &mut Vec<DrawOp> {
        self.pages.last_mut().expect("at least one page")
    }

    pub(super) fn ensure_space(&mut self, needed: f32) {
        if self.y + needed > PAGE_H - MARGIN_BOTTOM {
            self.pages.push(Vec::new());
            self.y = MARGIN_TOP;
        }
    }

    pub(super) fn add_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: (u8, u8, u8)) {
        self.current_ops().push(DrawOp::Rect { x, y, w, h, color });
    }

    pub(super) fn add_rect_outline(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        width: f32,
        color: (u8, u8, u8),
    ) {
        self.current_ops().push(DrawOp::RectOutline {
            x,
            y,
            w,
            h,
            width,
            color,
        });
    }

    pub(super) fn add_line(
        &mut self,
        start: (f32, f32),
        end: (f32, f32),
        width: f32,
        color: (u8, u8, u8),
        dash: Option<Vec<f32>>,
    ) {
        self.current_ops().push(DrawOp::Polyline {
            points: vec![start, end],
            width,
            color,
            dash,
        });
    }

    pub(super) fn add_polyline(
        &mut self,
        points: &[(f32, f32)],
        width: f32,
        color: (u8, u8, u8),
        dash: Option<Vec<f32>>,
    ) {
        if points.len() < 2 {
            return;
        }
        self.current_ops().push(DrawOp::Polyline {
            points: points.to_vec(),
            width,
            color,
            dash,
        });
    }

    pub(super) fn add_circle(&mut self, cx: f32, cy: f32, r: f32, color: (u8, u8, u8)) {
        self.current_ops().push(DrawOp::Circle { cx, cy, r, color });
    }

    fn add_hline(&mut self, y: f32, width: f32, color: (u8, u8, u8)) {
        self.add_line((MARGIN_X, y), (PAGE_W - MARGIN_X, y), width, color, None);
    }

    pub(super) fn add_text(
        &mut self,
        x: f32,
        y: f32,
        size: f32,
        bold: bool,
        color: (u8, u8, u8),
        text: impl Into<String>,
    ) {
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
        self.add_text(
            MARGIN_X + 8.0,
            self.y + 1.0,
            11.5,
            true,
            (15, 118, 110),
            title,
        );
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
            .ok_or_else(|| CoreError::export("err.export.font_load"))?;
        let font_bold = Font::new(dejavu::sans::bold().to_vec().into(), 0)
            .ok_or_else(|| CoreError::export("err.export.font_load"))?;

        let mut document = Document::new();
        let total_pages = self.pages.len();
        let footer_text = t(self.locale, "pdf.footer");

        for (idx, ops) in self.pages.into_iter().enumerate() {
            let settings = PageSettings::from_wh(PAGE_W, PAGE_H)
                .ok_or_else(|| CoreError::export("err.export.page_size"))?;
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
                    DrawOp::RectOutline {
                        x,
                        y,
                        w,
                        h,
                        width,
                        color,
                    } => {
                        let mut pb = PathBuilder::new();
                        pb.move_to(x, y);
                        pb.line_to(x + w, y);
                        pb.line_to(x + w, y + h);
                        pb.line_to(x, y + h);
                        pb.close();
                        if let Some(path) = pb.finish() {
                            surface.set_fill(None);
                            surface.set_stroke(Some(make_stroke(color, width, None)));
                            surface.draw_path(&path);
                        }
                    }
                    DrawOp::Polyline {
                        points,
                        width,
                        color,
                        dash,
                    } => {
                        if let Some((first, rest)) = points.split_first() {
                            let mut pb = PathBuilder::new();
                            pb.move_to(first.0, first.1);
                            for &(px, py) in rest {
                                pb.line_to(px, py);
                            }
                            if let Some(path) = pb.finish() {
                                surface.set_fill(None);
                                surface.set_stroke(Some(make_stroke(color, width, dash)));
                                surface.draw_path(&path);
                            }
                        }
                    }
                    DrawOp::Circle { cx, cy, r, color } => {
                        // Approximate circle with 4 cubic Bézier curves (k = 0.55228475).
                        let k = r * 0.552_284_8;
                        let mut pb = PathBuilder::new();
                        pb.move_to(cx, cy - r);
                        pb.cubic_to(cx + k, cy - r, cx + r, cy - k, cx + r, cy);
                        pb.cubic_to(cx + r, cy + k, cx + k, cy + r, cx, cy + r);
                        pb.cubic_to(cx - k, cy + r, cx - r, cy + k, cx - r, cy);
                        pb.cubic_to(cx - r, cy - k, cx - k, cy - r, cx, cy - r);
                        pb.close();
                        if let Some(path) = pb.finish() {
                            surface.set_stroke(None);
                            surface.set_fill(Some(make_fill(color)));
                            surface.draw_path(&path);
                        }
                    }
                    DrawOp::Text {
                        x,
                        y,
                        size,
                        bold,
                        color,
                        text,
                    } => {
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
                &footer_text,
                false,
                TextDirection::Auto,
            );
            let page_label = tf(
                self.locale,
                "pdf.page_counter",
                &[
                    ("current", &(idx + 1).to_string()),
                    ("total", &total_pages.to_string()),
                ],
            );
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
            .map_err(|e| CoreError::export_msg("err.export.pdf_render", format!("{e:?}")))
    }
}

fn make_fill(color: (u8, u8, u8)) -> Fill {
    Fill {
        paint: rgb::Color::new(color.0, color.1, color.2).into(),
        opacity: NormalizedF32::ONE,
        rule: Default::default(),
    }
}

fn make_stroke(color: (u8, u8, u8), width: f32, dash: Option<Vec<f32>>) -> Stroke {
    Stroke {
        paint: rgb::Color::new(color.0, color.1, color.2).into(),
        width,
        miter_limit: 4.0,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        opacity: NormalizedF32::ONE,
        dash: dash.map(|array| StrokeDash { array, offset: 0.0 }),
    }
}

impl Database {
    pub fn export_pdf(&self, options: &ExportOptions) -> CoreResult<Vec<u8>> {
        let locale = options.locale;
        let filter = options.date_filter();
        let settings = self.get_settings()?;
        let meds = if options.include_medications {
            self.list_medications(false)?
        } else {
            Vec::new()
        };
        let intakes = if options.include_medications {
            self.list_medication_intakes(&filter)?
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

        let mut layout = ReportLayout::new(locale);

        // Title banner
        layout.add_text(
            MARGIN_X,
            layout.y,
            17.0,
            true,
            (17, 24, 39),
            t(locale, "pdf.title"),
        );
        layout.y += 16.0;

        let generated_at = Local::now().format("%Y-%m-%d %H:%M").to_string();
        let range_label = match (&filter.from, &filter.to) {
            (Some(f), Some(to_date)) => format!("{f} — {to_date}"),
            (Some(f), None) => tf(locale, "pdf.range_from", &[("from", f)]),
            (None, Some(to_date)) => tf(locale, "pdf.range_to", &[("to", to_date)]),
            (None, None) => t(locale, "pdf.range_all"),
        };
        layout.add_text(
            MARGIN_X,
            layout.y,
            9.0,
            false,
            (75, 85, 99),
            tf(
                locale,
                "pdf.meta_line",
                &[("range", &range_label), ("generated", &generated_at)],
            ),
        );
        layout.y += 13.0;

        if !settings.patient_label.is_empty() || !settings.diagnosis_note.is_empty() {
            let mut info_parts = Vec::new();
            if !settings.patient_label.is_empty() {
                info_parts.push(tf(
                    locale,
                    "pdf.patient_prefix",
                    &[("value", &settings.patient_label)],
                ));
            }
            if !settings.diagnosis_note.is_empty() {
                info_parts.push(tf(
                    locale,
                    "pdf.diagnosis_prefix",
                    &[("value", &settings.diagnosis_note)],
                ));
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
            render_medications_section(&mut layout, &meds, &intakes);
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

fn render_medications_section(
    layout: &mut ReportLayout,
    meds: &[Medication],
    intakes: &[MedicationIntake],
) {
    let locale = layout.locale;
    layout.add_section_heading(&t(locale, "pdf.sec.meds"));
    if meds.is_empty() {
        layout.add_text(
            MARGIN_X,
            layout.y,
            9.0,
            false,
            (107, 114, 128),
            t(locale, "pdf.meds.empty"),
        );
        layout.y += 16.0;
        return;
    }

    for med in meds {
        layout.ensure_space(28.0);
        let status = if med.active {
            t(locale, "med.status.active")
        } else {
            t(locale, "med.status.inactive")
        };
        let header = format!(
            "• {} — {} ({}) [{}]",
            med.name,
            med.dosage,
            med.category.label(locale),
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
            details.push(tf(locale, "pdf.meds.schedule", &[("value", &med.schedule)]));
        }
        if med.reminder_enabled && !med.reminder_times.is_empty() {
            let freq = med.frequency_label(locale);
            let joined = format!("{} ({})", freq, med.reminder_times.join(", "));
            details.push(tf(locale, "pdf.meds.reminders", &[("value", &joined)]));
        }
        if let Some(start) = &med.started_at {
            details.push(tf(locale, "pdf.meds.from", &[("value", start)]));
        }
        if let Some(changed) = &med.changed_at {
            details.push(tf(locale, "pdf.meds.changed", &[("value", changed)]));
        }
        if !med.notes.is_empty() {
            details.push(tf(locale, "pdf.meds.notes", &[("value", &med.notes)]));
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

    if !intakes.is_empty() {
        let taken_count = intakes
            .iter()
            .filter(|i| i.status == IntakeStatus::Taken)
            .count();
        let skipped_count = intakes.len() - taken_count;
        layout.y += 4.0;
        layout.add_wrapped_lines(
            MARGIN_X,
            95,
            TextStyle {
                size: 8.6,
                bold: true,
                color: (31, 41, 55),
                line_height: 12.0,
            },
            &tf(
                locale,
                "pdf.intakes.heading",
                &[
                    ("count", &intakes.len().to_string()),
                    ("taken", &taken_count.to_string()),
                    ("skipped", &skipped_count.to_string()),
                ],
            ),
        );

        let ad_hoc_lbl = t(locale, "pdf.intakes.ad_hoc");
        for intake in intakes.iter().take(40) {
            layout.ensure_space(16.0);
            let slot = intake.scheduled_time.as_deref().unwrap_or(&ad_hoc_lbl);
            let exact = intake.taken_at.replace('T', " ");
            let line = format!(
                "{} ({})  |  {} {}  |  {} @ {}{}",
                intake.scheduled_date,
                slot,
                intake.medication_name,
                intake.dosage,
                intake.status.label(locale),
                exact,
                if intake.notes.is_empty() {
                    String::new()
                } else {
                    format!("  — {}", intake.notes)
                }
            );
            let color = if intake.status == IntakeStatus::Skipped {
                (185, 28, 28)
            } else {
                (55, 65, 81)
            };
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                94,
                TextStyle {
                    size: 8.0,
                    bold: false,
                    color,
                    line_height: 11.0,
                },
                &line,
            );
        }
        layout.y += 4.0;
    }
}

fn render_bp_section(layout: &mut ReportLayout, entries: &[BloodPressureEntry]) {
    let locale = layout.locale;
    layout.add_section_heading(&t(locale, "pdf.sec.bp"));
    if entries.is_empty() {
        layout.add_text(
            MARGIN_X,
            layout.y,
            9.0,
            false,
            (107, 114, 128),
            t(locale, "pdf.bp.empty"),
        );
        layout.y += 16.0;
        return;
    }

    let stats = compute_bp_stats(entries);
    let sys_str = stats
        .avg_systolic
        .map(|v| v.to_string())
        .unwrap_or_else(|| "-".into());
    let dia_str = stats
        .avg_diastolic
        .map(|v| v.to_string())
        .unwrap_or_else(|| "-".into());
    let hr_str = stats
        .avg_pulse
        .map(|v| v.to_string())
        .unwrap_or_else(|| "-".into());

    let avg_line = tf(
        locale,
        "pdf.bp.kpi",
        &[
            ("count", &stats.count.to_string()),
            ("sys", &sys_str),
            ("dia", &dia_str),
            ("hr", &hr_str),
            ("elevated", &stats.elevated_home_count.to_string()),
            ("arrhythmia", &stats.arrhythmia_count.to_string()),
        ],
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

    let none_label = t(locale, "common.none");
    let morning_str = match (stats.morning_avg_systolic, stats.morning_avg_diastolic) {
        (Some(s), Some(d)) => format!("{s}/{d} mmHg"),
        _ => none_label.clone(),
    };
    let evening_str = match (stats.evening_avg_systolic, stats.evening_avg_diastolic) {
        (Some(s), Some(d)) => format!("{s}/{d} mmHg"),
        _ => none_label,
    };
    layout.add_text(
        MARGIN_X,
        layout.y,
        8.5,
        false,
        (75, 85, 99),
        tf(
            locale,
            "pdf.bp.morning_evening",
            &[("morning", &morning_str), ("evening", &evening_str)],
        ),
    );
    layout.y += 14.0;

    // Vector trend & distribution charts before detailed table
    pdf_charts::render_bp_charts(layout, entries);

    let col_dt = t(locale, "pdf.bp.col_dt");
    let col_period = t(locale, "pdf.bp.col_period");
    let col_bp = t(locale, "pdf.bp.col_bp");
    let col_hr = t(locale, "pdf.bp.col_hr");
    let col_eval = t(locale, "pdf.bp.col_eval");
    let col_ctx = t(locale, "pdf.bp.col_ctx");

    let draw_table_header = |l: &mut ReportLayout| {
        l.add_rect(MARGIN_X, l.y - 10.0, CONTENT_W, 15.0, (243, 244, 246));
        let y = l.y;
        l.add_text(MARGIN_X + 3.0, y, 7.8, true, (31, 41, 55), col_dt.clone());
        l.add_text(
            MARGIN_X + 82.0,
            y,
            7.8,
            true,
            (31, 41, 55),
            col_period.clone(),
        );
        l.add_text(MARGIN_X + 132.0, y, 7.8, true, (31, 41, 55), col_bp.clone());
        l.add_text(MARGIN_X + 180.0, y, 7.8, true, (31, 41, 55), col_hr.clone());
        l.add_text(
            MARGIN_X + 212.0,
            y,
            7.8,
            true,
            (31, 41, 55),
            col_eval.clone(),
        );
        l.add_text(
            MARGIN_X + 354.0,
            y,
            7.8,
            true,
            (31, 41, 55),
            col_ctx.clone(),
        );
        l.y += 16.0;
    };

    layout.ensure_space(36.0);
    draw_table_header(layout);

    for e in entries {
        let dt_short = e.measured_at.replace('T', " ");
        let dt_short = dt_short.get(..16).unwrap_or(&dt_short);
        let avg_bp = format!("{}/{}", e.avg_systolic, e.avg_diastolic);
        let hr = e
            .avg_pulse
            .map(|p| p.to_string())
            .unwrap_or_else(|| "-".into());

        let status = if let (Some(s2), Some(d2)) = (e.systolic_2, e.diastolic_2) {
            format!(
                "{} ({}/{} & {}/{})",
                e.category.short_label(locale),
                e.systolic,
                e.diastolic,
                s2,
                d2
            )
        } else {
            e.category.label(locale)
        };
        let status_lines = wrap_text(&status, 30);

        let mut ctx_parts = vec![format!(
            "{}, {}",
            e.arm.label(locale),
            e.posture.label(locale)
        )];
        if e.medication_relation != MedicationRelation::NotApplicable {
            ctx_parts.push(e.medication_relation.label(locale));
        }
        if e.arrhythmia_detected {
            ctx_parts.push(t(locale, "pdf.bp.arrhythmia_flag"));
        }
        if !e.symptoms.is_empty() {
            let translated = e
                .symptoms
                .iter()
                .map(|s| translate_tag(locale, "bp", s))
                .collect::<Vec<_>>()
                .join(", ");
            ctx_parts.push(translated);
        }
        if !e.notes.is_empty() {
            ctx_parts.push(e.notes.clone());
        }
        let ctx_lines = wrap_text(&ctx_parts.join("; "), 34);

        let line_count = status_lines.len().max(ctx_lines.len()).max(1);
        let row_line_h = 10.5;
        let row_height = line_count as f32 * row_line_h + 6.0;

        if layout.y + row_height > PAGE_H - MARGIN_BOTTOM {
            layout.pages.push(Vec::new());
            layout.y = MARGIN_TOP;
            draw_table_header(layout);
        }

        let y = layout.y;
        let bp_color = if e.category.is_elevated_home() {
            (185, 28, 28)
        } else {
            (17, 24, 39)
        };
        layout.add_text(MARGIN_X + 3.0, y, 7.8, false, (31, 41, 55), dt_short);
        layout.add_text(
            MARGIN_X + 82.0,
            y,
            7.8,
            false,
            (55, 65, 81),
            e.day_period.label(locale),
        );
        layout.add_text(MARGIN_X + 132.0, y, 8.2, true, bp_color, avg_bp);
        layout.add_text(MARGIN_X + 180.0, y, 7.8, false, (31, 41, 55), hr);

        for (li, line) in status_lines.iter().enumerate() {
            layout.add_text(
                MARGIN_X + 212.0,
                y + li as f32 * row_line_h,
                7.6,
                false,
                (55, 65, 81),
                line,
            );
        }
        for (li, line) in ctx_lines.iter().enumerate() {
            layout.add_text(
                MARGIN_X + 354.0,
                y + li as f32 * row_line_h,
                7.6,
                false,
                (75, 85, 99),
                line,
            );
        }

        let last_baseline = y + (line_count - 1) as f32 * row_line_h;
        layout.add_hline(last_baseline + 4.5, 0.35, (229, 231, 235));
        layout.y = last_baseline + 15.0;
    }
    layout.y += 6.0;
}

fn render_seizures_section(layout: &mut ReportLayout, entries: &[SeizureEntry]) {
    let locale = layout.locale;
    layout.add_section_heading(&t(locale, "pdf.sec.seizures"));
    if entries.is_empty() {
        layout.add_text(
            MARGIN_X,
            layout.y,
            9.0,
            false,
            (107, 114, 128),
            t(locale, "pdf.sz.empty"),
        );
        layout.y += 16.0;
        return;
    }

    let today = Local::now().date_naive();
    let stats = compute_seizure_stats(entries, today);
    let triggers_summary = if stats.top_triggers.is_empty() {
        t(locale, "common.none")
    } else {
        stats
            .top_triggers
            .iter()
            .take(3)
            .map(|tr| {
                format!(
                    "{} ({}x)",
                    translate_tag(locale, "trigger", &tr.name),
                    tr.count
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let avg_dur = stats
        .avg_duration_seconds
        .map(|s| format_duration(locale, s))
        .unwrap_or_else(|| t(locale, "common.no_data"));

    layout.add_wrapped_lines(
        MARGIN_X,
        95,
        TextStyle {
            size: 8.8,
            bold: true,
            color: (31, 41, 55),
            line_height: 12.0,
        },
        &tf(
            locale,
            "pdf.sz.kpi",
            &[
                ("count", &stats.total_count.to_string()),
                ("avg_dur", &avg_dur),
                ("triggers", &triggers_summary),
            ],
        ),
    );
    layout.y += 4.0;

    // Monthly frequency & top triggers vector charts
    pdf_charts::render_seizure_charts(layout, entries);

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
                let tag = if e.used_stopwatch {
                    t(locale, "pdf.sz.stopwatch_tag")
                } else {
                    String::new()
                };
                format!("{}{tag}", format_duration(locale, s))
            })
            .unwrap_or_else(|| t(locale, "common.unspecified"));

        let consciousness_lbl = e.consciousness.label(locale);
        let reporter_lbl = e.reporter.label(locale);
        layout.add_rect(MARGIN_X, layout.y - 10.0, CONTENT_W, 15.0, (254, 242, 242));
        layout.add_text(
            MARGIN_X + 5.0,
            layout.y,
            8.8,
            true,
            (153, 27, 27),
            tf(
                locale,
                "pdf.sz.entry_header",
                &[
                    ("dt", dt),
                    ("dur", &dur),
                    ("consciousness", &consciousness_lbl),
                    ("reporter", &reporter_lbl),
                ],
            ),
        );
        layout.y += 14.0;

        if !e.seizure_types.is_empty() {
            let joined = translate_join(locale, "seizure", &e.seizure_types);
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_dark,
                &tf(locale, "pdf.sz.types", &[("value", &joined)]),
            );
        }
        if e.aura_present {
            let aura_desc = if e.aura_symptoms.is_empty() {
                t(locale, "pdf.sz.aura_present")
            } else {
                translate_join(locale, "aura", &e.aura_symptoms)
            };
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_muted,
                &tf(locale, "pdf.sz.aura", &[("value", &aura_desc)]),
            );
        }
        if !e.triggers.is_empty() {
            let joined = translate_join(locale, "trigger", &e.triggers);
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_muted,
                &tf(locale, "pdf.sz.triggers", &[("value", &joined)]),
            );
        }
        if !e.post_ictal_symptoms.is_empty() || e.recovery_minutes.is_some() {
            let mut post = Vec::new();
            if !e.post_ictal_symptoms.is_empty() {
                post.push(translate_join(locale, "post_ictal", &e.post_ictal_symptoms));
            }
            if let Some(mins) = e.recovery_minutes {
                post.push(tf(
                    locale,
                    "pdf.sz.recovery",
                    &[("mins", &mins.to_string())],
                ));
            }
            let joined = post.join(" | ");
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_muted,
                &tf(locale, "pdf.sz.post_ictal", &[("value", &joined)]),
            );
        }

        let mut safety = Vec::new();
        if e.injury_occurred {
            let d = if e.injury_details.is_empty() {
                t(locale, "pdf.sz.injury_yes")
            } else {
                tf(
                    locale,
                    "pdf.sz.injury_detail",
                    &[("value", &e.injury_details)],
                )
            };
            safety.push(d);
        }
        if e.rescue_med_given {
            let d = if e.rescue_med_details.is_empty() {
                t(locale, "pdf.sz.rescue_yes")
            } else {
                tf(
                    locale,
                    "pdf.sz.rescue_detail",
                    &[("value", &e.rescue_med_details)],
                )
            };
            safety.push(d);
        }
        if e.emergency_called {
            safety.push(t(locale, "pdf.sz.emergency_yes"));
        }
        if !safety.is_empty() {
            let joined = safety.join(" | ");
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_warn,
                &tf(locale, "pdf.sz.safety", &[("value", &joined)]),
            );
        }
        if !e.notes.is_empty() {
            layout.add_wrapped_lines(
                MARGIN_X + 6.0,
                92,
                body_note,
                &tf(locale, "pdf.sz.notes", &[("value", &e.notes)]),
            );
        }
        layout.y += 6.0;
    }
}

fn render_daily_logs_section(layout: &mut ReportLayout, logs: &[DailyLogEntry]) {
    let locale = layout.locale;
    layout.add_section_heading(&t(locale, "pdf.sec.daily"));
    if logs.is_empty() {
        layout.add_text(
            MARGIN_X,
            layout.y,
            9.0,
            false,
            (107, 114, 128),
            t(locale, "pdf.dl.empty"),
        );
        layout.y += 16.0;
        return;
    }

    // Medication adherence & sleep duration vector charts
    pdf_charts::render_daily_charts(layout, logs);

    for log in logs {
        layout.ensure_space(26.0);
        let mut parts = vec![if log.meds_taken {
            t(locale, "pdf.dl.meds_taken")
        } else {
            t(locale, "pdf.dl.meds_missed")
        }];
        if !log.missed_meds_note.is_empty() {
            parts.push(format!("({})", log.missed_meds_note));
        }
        if let Some(h) = log.sleep_hours {
            let q = log
                .sleep_quality
                .map(|sq| format!(" ({})", sq.label(locale)))
                .unwrap_or_default();
            let val = format!("{h:.1} h{q}");
            parts.push(tf(locale, "pdf.dl.sleep", &[("value", &val)]));
        } else if let Some(sq) = log.sleep_quality {
            let val = sq.label(locale);
            parts.push(tf(locale, "pdf.dl.sleep", &[("value", &val)]));
        }
        if let Some(stress) = log.stress_level {
            parts.push(tf(
                locale,
                "pdf.dl.stress",
                &[("value", &stress.to_string())],
            ));
        }
        if let Some(phase) = log.cycle_phase
            && phase != crate::models::CyclePhase::None
        {
            let val = phase.label(locale);
            parts.push(tf(locale, "pdf.dl.cycle", &[("value", &val)]));
        }
        if !log.side_effects.is_empty() {
            let val = translate_join(locale, "side_effect", &log.side_effects);
            parts.push(tf(locale, "pdf.dl.side_effects", &[("value", &val)]));
        }
        if !log.notes.is_empty() {
            parts.push(tf(locale, "pdf.dl.notes", &[("value", &log.notes)]));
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
        // layout.y is already advanced by line_height (11.5) past the last line's baseline.
        // Place the divider 4.5pt below the last baseline and leave clean space before the next row.
        let divider_y = layout.y - 7.0;
        layout.add_hline(divider_y, 0.35, (220, 224, 230));
        layout.y = divider_y + 12.5;
    }
}

fn translate_join(locale: Locale, ns: &str, items: &[String]) -> String {
    items
        .iter()
        .map(|s| translate_tag(locale, ns, s))
        .collect::<Vec<_>>()
        .join(", ")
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
