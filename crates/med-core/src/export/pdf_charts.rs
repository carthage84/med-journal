use crate::classification::BpCategory;
use crate::export::pdf_report::{CONTENT_W, MARGIN_X, ReportLayout};
use crate::i18n::{t, tf, translate_tag};
use crate::models::{BloodPressureEntry, DailyLogEntry, SeizureEntry};
use std::collections::{BTreeMap, HashMap};

pub(super) fn render_bp_charts(layout: &mut ReportLayout, entries: &[BloodPressureEntry]) {
    if entries.is_empty() {
        return;
    }
    let locale = layout.locale;

    // 1. Category distribution bar
    render_bp_distribution_bar(layout, entries);

    // 2. Trend line chart (requires >= 2 readings)
    if entries.len() < 2 {
        return;
    }

    let chart_h = 132.0;
    layout.ensure_space(chart_h + 26.0);

    let top = layout.y;
    layout.add_text(
        MARGIN_X,
        top,
        8.5,
        true,
        (31, 41, 55),
        t(locale, "pdf.chart.bp_trend"),
    );

    // Legend on the right of chart title
    let leg_y = top;
    layout.add_rect(MARGIN_X + 275.0, leg_y - 6.0, 8.0, 6.0, (13, 122, 114));
    layout.add_text(
        MARGIN_X + 286.0,
        leg_y,
        7.6,
        false,
        (55, 65, 81),
        t(locale, "pdf.chart.bp_legend_sys"),
    );
    layout.add_rect(MARGIN_X + 318.0, leg_y - 6.0, 8.0, 6.0, (29, 78, 216));
    layout.add_text(
        MARGIN_X + 329.0,
        leg_y,
        7.6,
        false,
        (55, 65, 81),
        t(locale, "pdf.chart.bp_legend_dia"),
    );
    layout.add_rect(MARGIN_X + 360.0, leg_y - 6.0, 8.0, 6.0, (147, 51, 234));
    layout.add_text(
        MARGIN_X + 371.0,
        leg_y,
        7.6,
        false,
        (55, 65, 81),
        t(locale, "pdf.chart.bp_legend_hr"),
    );

    let box_x = MARGIN_X;
    let box_y = top + 6.0;
    let box_w = CONTENT_W;
    let box_h = 108.0;
    layout.add_rect(box_x, box_y, box_w, box_h, (250, 252, 252));
    layout.add_rect_outline(box_x, box_y, box_w, box_h, 0.5, (213, 221, 224));

    let pad_l = 28.0;
    let pad_r = 10.0;
    let pad_t = 10.0;
    let pad_b = 18.0;
    let plot_x = box_x + pad_l;
    let plot_y = box_y + pad_t;
    let plot_w = box_w - pad_l - pad_r;
    let plot_h = box_h - pad_t - pad_b;

    // Entries arrive newest-first; take up to 40 most recent and plot chronologically.
    let mut series: Vec<&BloodPressureEntry> = entries.iter().take(40).collect();
    series.reverse();

    let mut min_val = 60u16;
    let mut max_val = 150u16;
    for e in &series {
        min_val = min_val.min(e.avg_diastolic);
        max_val = max_val.max(e.avg_systolic);
        if let Some(hr) = e.avg_pulse {
            min_val = min_val.min(hr);
            max_val = max_val.max(hr);
        }
    }
    let min_y = (min_val.saturating_sub(10) / 10) * 10;
    let max_y = (max_val + 19) / 10 * 10;
    let span = f32::from((max_y - min_y).max(20));

    let x_at = |i: usize, len: usize| -> f32 {
        if len <= 1 {
            plot_x + plot_w / 2.0
        } else {
            plot_x + (i as f32 / (len - 1) as f32) * plot_w
        }
    };
    let y_at = |val: f32| -> f32 { plot_y + ((f32::from(max_y) - val) / span) * plot_h };

    // Grid lines (4 steps)
    for step in 0..=4 {
        let frac = step as f32 / 4.0;
        let val = f32::from(min_y) + frac * span;
        let y = y_at(val);
        layout.add_line(
            (plot_x, y),
            (plot_x + plot_w, y),
            0.35,
            (226, 232, 236),
            None,
        );
        layout.add_text(
            box_x + 4.0,
            y + 2.5,
            6.8,
            false,
            (107, 114, 128),
            format!("{}", val.round() as i32),
        );
    }

    // HBPM reference thresholds (135 & 85 mmHg)
    if 135 >= min_y && 135 <= max_y {
        let y135 = y_at(135.0);
        layout.add_line(
            (plot_x, y135),
            (plot_x + plot_w, y135),
            0.8,
            (220, 38, 38),
            Some(vec![3.5, 3.0]),
        );
    }
    if 85 >= min_y && 85 <= max_y {
        let y85 = y_at(85.0);
        layout.add_line(
            (plot_x, y85),
            (plot_x + plot_w, y85),
            0.8,
            (217, 119, 6),
            Some(vec![3.5, 3.0]),
        );
    }

    let len = series.len();
    let sys_pts: Vec<(f32, f32)> = series
        .iter()
        .enumerate()
        .map(|(i, e)| (x_at(i, len), y_at(f32::from(e.avg_systolic))))
        .collect();
    let dia_pts: Vec<(f32, f32)> = series
        .iter()
        .enumerate()
        .map(|(i, e)| (x_at(i, len), y_at(f32::from(e.avg_diastolic))))
        .collect();
    let hr_pts: Vec<(f32, f32)> = series
        .iter()
        .enumerate()
        .filter_map(|(i, e)| e.avg_pulse.map(|hr| (x_at(i, len), y_at(f32::from(hr)))))
        .collect();

    let dot_r = if len > 25 { 1.6 } else { 2.2 };
    if hr_pts.len() >= 2 {
        layout.add_polyline(&hr_pts, 1.35, (147, 51, 234), Some(vec![4.0, 2.5]));
    }
    for &(x, y) in &hr_pts {
        layout.add_circle(x, y, dot_r * 0.9, (147, 51, 234));
    }
    layout.add_polyline(&sys_pts, 1.5, (13, 122, 114), None);
    layout.add_polyline(&dia_pts, 1.5, (29, 78, 216), None);

    for &(x, y) in &sys_pts {
        layout.add_circle(x, y, dot_r, (13, 122, 114));
    }
    for &(x, y) in &dia_pts {
        layout.add_circle(x, y, dot_r, (29, 78, 216));
    }

    // X-axis date labels (first, middle, last)
    let x_label_y = box_y + box_h - 5.0;
    if let Some(first) = series.first() {
        layout.add_text(
            plot_x,
            x_label_y,
            6.8,
            false,
            (107, 114, 128),
            short_date(&first.measured_at),
        );
    }
    if len >= 3 {
        let mid = series[len / 2];
        layout.add_text(
            plot_x + plot_w / 2.0 - 16.0,
            x_label_y,
            6.8,
            false,
            (107, 114, 128),
            short_date(&mid.measured_at),
        );
    }
    if let Some(last) = series.last() {
        layout.add_text(
            plot_x + plot_w - 38.0,
            x_label_y,
            6.8,
            false,
            (107, 114, 128),
            short_date(&last.measured_at),
        );
    }

    layout.y = box_y + box_h + 11.0;
    layout.add_text(
        MARGIN_X,
        layout.y,
        7.4,
        false,
        (107, 114, 128),
        t(locale, "pdf.chart.bp_threshold_note"),
    );
    layout.y += 12.0;
}

fn render_bp_distribution_bar(layout: &mut ReportLayout, entries: &[BloodPressureEntry]) {
    let locale = layout.locale;
    let total = entries.len();
    if total == 0 {
        return;
    }

    let mut target_cnt = 0usize;
    let mut high_norm_cnt = 0usize;
    let mut elevated_cnt = 0usize;

    for e in entries {
        match e.category {
            BpCategory::Optimal | BpCategory::Normal | BpCategory::Hypotension => target_cnt += 1,
            BpCategory::HighNormal => high_norm_cnt += 1,
            BpCategory::HypertensionGrade1
            | BpCategory::HypertensionGrade2
            | BpCategory::HypertensionGrade3 => elevated_cnt += 1,
        }
    }

    let pct = |c: usize| -> usize { ((c as f32 / total as f32) * 100.0).round() as usize };

    layout.ensure_space(30.0);
    let y = layout.y;
    let bar_x = MARGIN_X;
    let bar_w = CONTENT_W;
    let bar_h = 9.0;

    let w_target = (target_cnt as f32 / total as f32) * bar_w;
    let w_hn = (high_norm_cnt as f32 / total as f32) * bar_w;
    let w_elev = (bar_w - w_target - w_hn).max(0.0);

    let mut cursor = bar_x;
    if w_target > 0.2 {
        layout.add_rect(cursor, y - 6.0, w_target, bar_h, (22, 163, 74));
        cursor += w_target;
    }
    if w_hn > 0.2 {
        layout.add_rect(cursor, y - 6.0, w_hn, bar_h, (217, 119, 6));
        cursor += w_hn;
    }
    if w_elev > 0.2 {
        layout.add_rect(cursor, y - 6.0, w_elev, bar_h, (220, 38, 38));
    }

    let legend_y = y + 12.0;
    let label_str = format!(
        "{}  {}   |   {}   |   {}",
        t(locale, "pdf.chart.bp_dist"),
        tf(
            locale,
            "pdf.chart.bp_dist_normal",
            &[("pct", &pct(target_cnt).to_string())]
        ),
        tf(
            locale,
            "pdf.chart.bp_dist_high_normal",
            &[("pct", &pct(high_norm_cnt).to_string())],
        ),
        tf(
            locale,
            "pdf.chart.bp_dist_elevated",
            &[("pct", &pct(elevated_cnt).to_string())],
        ),
    );
    layout.add_text(MARGIN_X, legend_y, 7.6, false, (55, 65, 81), label_str);
    layout.y = legend_y + 12.0;
}

pub(super) fn render_seizure_charts(layout: &mut ReportLayout, entries: &[SeizureEntry]) {
    if entries.is_empty() {
        return;
    }
    let locale = layout.locale;

    // Group by YYYY-MM (sorted chronologically)
    let mut by_month: BTreeMap<String, usize> = BTreeMap::new();
    let mut trigger_counts: HashMap<String, usize> = HashMap::new();
    for e in entries {
        if let Some(ym) = e.occurred_at.get(..7) {
            *by_month.entry(ym.to_string()).or_insert(0) += 1;
        }
        for tr in &e.triggers {
            let trimmed = tr.trim();
            if !trimmed.is_empty() {
                *trigger_counts.entry(trimmed.to_string()).or_insert(0) += 1;
            }
        }
    }

    let months: Vec<(String, usize)> = by_month
        .into_iter()
        .rev()
        .take(8)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    let mut top_triggers: Vec<(String, usize)> = trigger_counts.into_iter().collect();
    top_triggers.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top_triggers.truncate(5);

    let box_h = 96.0;
    layout.ensure_space(box_h + 28.0);
    let top = layout.y;
    let half_w = (CONTENT_W - 12.0) / 2.0;

    // Left panel: Monthly seizure frequency bar chart
    let left_x = MARGIN_X;
    let box_y = top + 6.0;
    layout.add_text(
        left_x,
        top,
        8.3,
        true,
        (31, 41, 55),
        t(locale, "pdf.chart.seizure_freq"),
    );
    layout.add_rect(left_x, box_y, half_w, box_h, (250, 252, 252));
    layout.add_rect_outline(left_x, box_y, half_w, box_h, 0.5, (213, 221, 224));

    if !months.is_empty() {
        let max_cnt = months.iter().map(|(_, c)| *c).max().unwrap_or(1).max(1);
        let pad_x = 12.0;
        let pad_t = 16.0;
        let pad_b = 18.0;
        let plot_w = half_w - 2.0 * pad_x;
        let plot_h = box_h - pad_t - pad_b;
        let slot_w = plot_w / months.len() as f32;
        let bar_w = (slot_w * 0.6).min(24.0);

        for (i, (ym, cnt)) in months.iter().enumerate() {
            let bh = (*cnt as f32 / max_cnt as f32) * plot_h;
            let bx = left_x + pad_x + i as f32 * slot_w + (slot_w - bar_w) / 2.0;
            let by = box_y + pad_t + (plot_h - bh);
            layout.add_rect(bx, by, bar_w, bh.max(2.0), (185, 28, 28));
            layout.add_text(
                bx + bar_w / 2.0 - 3.0,
                by - 3.0,
                7.2,
                true,
                (153, 27, 27),
                cnt.to_string(),
            );
            let short_ym = ym.get(2..).unwrap_or(ym);
            layout.add_text(
                bx + bar_w / 2.0 - 11.0,
                box_y + box_h - 5.0,
                6.4,
                false,
                (107, 114, 128),
                short_ym,
            );
        }
    }

    // Right panel: Top triggers horizontal bar chart
    let right_x = MARGIN_X + half_w + 12.0;
    layout.add_text(
        right_x,
        top,
        8.3,
        true,
        (31, 41, 55),
        t(locale, "pdf.chart.seizure_triggers"),
    );
    layout.add_rect(right_x, box_y, half_w, box_h, (250, 252, 252));
    layout.add_rect_outline(right_x, box_y, half_w, box_h, 0.5, (213, 221, 224));

    if top_triggers.is_empty() {
        layout.add_text(
            right_x + 10.0,
            box_y + 48.0,
            8.0,
            false,
            (107, 114, 128),
            t(locale, "common.no_data"),
        );
    } else {
        let max_tr = top_triggers
            .iter()
            .map(|(_, c)| *c)
            .max()
            .unwrap_or(1)
            .max(1);
        let row_h = 16.5;
        for (i, (raw_name, cnt)) in top_triggers.iter().enumerate() {
            let ry = box_y + 13.0 + i as f32 * row_h;
            let label = translate_tag(locale, "trigger", raw_name);
            let short_lbl = truncate_short(&label, 19);
            layout.add_text(right_x + 7.0, ry, 7.2, false, (31, 41, 55), short_lbl);

            let bar_start = right_x + 112.0;
            let max_bar_w = (half_w - 138.0).max(20.0);
            let bw = (*cnt as f32 / max_tr as f32) * max_bar_w;
            layout.add_rect(bar_start, ry - 6.5, bw.max(4.0), 8.0, (217, 119, 6));
            layout.add_text(
                bar_start + bw + 4.0,
                ry,
                7.2,
                true,
                (146, 64, 14),
                format!("{cnt}x"),
            );
        }
    }

    layout.y = box_y + box_h + 12.0;
}

pub(super) fn render_daily_charts(layout: &mut ReportLayout, logs: &[DailyLogEntry]) {
    if logs.is_empty() {
        return;
    }
    let locale = layout.locale;

    // 1. Medication adherence progress bar
    let total = logs.len();
    let taken = logs.iter().filter(|l| l.meds_taken).count();
    let pct = ((taken as f32 / total as f32) * 100.0).round() as usize;

    layout.ensure_space(28.0);
    let y = layout.y;
    layout.add_text(
        MARGIN_X,
        y,
        8.3,
        true,
        (31, 41, 55),
        tf(
            locale,
            "pdf.chart.adherence",
            &[
                ("taken", &taken.to_string()),
                ("total", &total.to_string()),
                ("pct", &pct.to_string()),
            ],
        ),
    );
    let bar_y = y + 4.0;
    layout.add_rect(MARGIN_X, bar_y, CONTENT_W, 8.0, (229, 231, 235));
    let fill_w = (taken as f32 / total as f32) * CONTENT_W;
    let fill_color = if pct >= 90 {
        (22, 163, 74)
    } else if pct >= 75 {
        (217, 119, 6)
    } else {
        (220, 38, 38)
    };
    if fill_w > 0.2 {
        layout.add_rect(MARGIN_X, bar_y, fill_w, 8.0, fill_color);
    }
    layout.y = bar_y + 18.0;

    // 2. Sleep duration bar chart (if >= 2 entries have sleep_hours)
    let mut sleep_logs: Vec<&DailyLogEntry> = logs
        .iter()
        .filter(|l| l.sleep_hours.is_some())
        .take(21)
        .collect();
    if sleep_logs.len() < 2 {
        return;
    }
    sleep_logs.reverse();

    let box_h = 84.0;
    layout.ensure_space(box_h + 28.0);
    let top = layout.y;
    layout.add_text(
        MARGIN_X,
        top,
        8.2,
        true,
        (31, 41, 55),
        tf(
            locale,
            "pdf.chart.sleep_title",
            &[("count", &sleep_logs.len().to_string())],
        ),
    );
    layout.add_text(
        MARGIN_X + 340.0,
        top,
        7.3,
        false,
        (185, 28, 28),
        t(locale, "pdf.chart.missed_meds_legend"),
    );

    let box_y = top + 5.0;
    layout.add_rect(MARGIN_X, box_y, CONTENT_W, box_h, (250, 252, 252));
    layout.add_rect_outline(MARGIN_X, box_y, CONTENT_W, box_h, 0.5, (213, 221, 224));

    let pad_l = 24.0;
    let pad_r = 10.0;
    let pad_t = 10.0;
    let pad_b = 16.0;
    let plot_x = MARGIN_X + pad_l;
    let plot_y = box_y + pad_t;
    let plot_w = CONTENT_W - pad_l - pad_r;
    let plot_h = box_h - pad_t - pad_b;

    let max_h = sleep_logs
        .iter()
        .filter_map(|l| l.sleep_hours)
        .fold(10.0f32, f32::max)
        .ceil()
        .clamp(10.0, 24.0);

    let y_at = |h: f32| -> f32 { plot_y + ((max_h - h) / max_h) * plot_h };

    // 7h reference line
    let y7 = y_at(7.0);
    layout.add_line(
        (plot_x, y7),
        (plot_x + plot_w, y7),
        0.7,
        (13, 122, 114),
        Some(vec![3.5, 3.0]),
    );
    layout.add_text(MARGIN_X + 4.0, y7 + 2.5, 6.8, false, (13, 122, 114), "7h");
    layout.add_text(
        MARGIN_X + 4.0,
        plot_y + 4.0,
        6.8,
        false,
        (107, 114, 128),
        format!("{}h", max_h as i32),
    );

    let slot_w = plot_w / sleep_logs.len() as f32;
    let bar_w = (slot_w * 0.65).min(18.0);
    for (i, log) in sleep_logs.iter().enumerate() {
        let hrs = log.sleep_hours.unwrap_or(0.0);
        let bh = (hrs / max_h) * plot_h;
        let bx = plot_x + i as f32 * slot_w + (slot_w - bar_w) / 2.0;
        let by = plot_y + (plot_h - bh);
        let color = if !log.meds_taken {
            (220, 38, 38)
        } else if hrs < 6.0 {
            (217, 119, 6)
        } else {
            (13, 122, 114)
        };
        layout.add_rect(bx, by, bar_w, bh.max(1.5), color);
    }

    if let Some(first) = sleep_logs.first() {
        layout.add_text(
            plot_x,
            box_y + box_h - 4.0,
            6.8,
            false,
            (107, 114, 128),
            short_date(&first.date),
        );
    }
    if let Some(last) = sleep_logs.last() {
        layout.add_text(
            plot_x + plot_w - 38.0,
            box_y + box_h - 4.0,
            6.8,
            false,
            (107, 114, 128),
            short_date(&last.date),
        );
    }

    layout.y = box_y + box_h + 12.0;
}

fn short_date(iso: &str) -> &str {
    iso.get(5..10).unwrap_or(iso)
}

fn truncate_short(text: &str, max_chars: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        text.to_string()
    } else {
        let mut s: String = chars
            .into_iter()
            .take(max_chars.saturating_sub(1))
            .collect();
        s.push('…');
        s
    }
}
