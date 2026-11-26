use crate::error::{CoreError, CoreResult};
use crate::i18n::{Locale, t, translate_tag};
use crate::models::DateRangeFilter;
use crate::storage::Database;

const UTF8_BOM: &str = "\u{FEFF}";

impl Database {
    pub fn export_blood_pressure_csv(
        &self,
        filter: &DateRangeFilter,
        locale: Locale,
    ) -> CoreResult<String> {
        let entries = self.list_blood_pressure(filter)?;
        let mut wtr = csv::Writer::from_writer(Vec::new());
        wtr.write_record([
            t(locale, "csv.bp.datetime"),
            t(locale, "csv.bp.period"),
            t(locale, "csv.bp.sys1"),
            t(locale, "csv.bp.dia1"),
            t(locale, "csv.bp.hr1"),
            t(locale, "csv.bp.sys2"),
            t(locale, "csv.bp.dia2"),
            t(locale, "csv.bp.hr2"),
            t(locale, "csv.bp.avg_sys"),
            t(locale, "csv.bp.avg_dia"),
            t(locale, "csv.bp.avg_hr"),
            t(locale, "csv.bp.category"),
            t(locale, "csv.bp.arm"),
            t(locale, "csv.bp.posture"),
            t(locale, "csv.bp.med_rel"),
            t(locale, "csv.bp.arrhythmia"),
            t(locale, "csv.bp.symptoms"),
            t(locale, "csv.bp.notes"),
        ])?;

        for e in entries {
            let symptoms: Vec<String> = e
                .symptoms
                .iter()
                .map(|s| translate_tag(locale, "bp", s))
                .collect();
            wtr.write_record([
                e.measured_at,
                e.day_period.label(locale),
                e.systolic.to_string(),
                e.diastolic.to_string(),
                opt_u16(e.pulse),
                opt_u16(e.systolic_2),
                opt_u16(e.diastolic_2),
                opt_u16(e.pulse_2),
                e.avg_systolic.to_string(),
                e.avg_diastolic.to_string(),
                opt_u16(e.avg_pulse),
                e.category.label(locale),
                e.arm.label(locale),
                e.posture.label(locale),
                e.medication_relation.label(locale),
                bool_label(locale, e.arrhythmia_detected),
                symptoms.join("; "),
                e.notes,
            ])?;
        }

        finish_csv(wtr)
    }

    pub fn export_seizures_csv(
        &self,
        filter: &DateRangeFilter,
        locale: Locale,
    ) -> CoreResult<String> {
        let entries = self.list_seizures(filter)?;
        let mut wtr = csv::Writer::from_writer(Vec::new());
        wtr.write_record([
            t(locale, "csv.sz.datetime"),
            t(locale, "csv.sz.duration"),
            t(locale, "csv.sz.stopwatch"),
            t(locale, "csv.sz.consciousness"),
            t(locale, "csv.sz.types"),
            t(locale, "csv.sz.aura"),
            t(locale, "csv.sz.aura_symptoms"),
            t(locale, "csv.sz.triggers"),
            t(locale, "csv.sz.post_ictal"),
            t(locale, "csv.sz.recovery"),
            t(locale, "csv.sz.injury"),
            t(locale, "csv.sz.injury_details"),
            t(locale, "csv.sz.rescue_med"),
            t(locale, "csv.sz.rescue_details"),
            t(locale, "csv.sz.emergency"),
            t(locale, "csv.sz.reporter"),
            t(locale, "csv.sz.notes"),
        ])?;

        for e in entries {
            let types = join_tags(locale, "seizure", &e.seizure_types, "; ");
            let aura = join_tags(locale, "aura", &e.aura_symptoms, "; ");
            let triggers = join_tags(locale, "trigger", &e.triggers, "; ");
            let post = join_tags(locale, "post_ictal", &e.post_ictal_symptoms, "; ");
            wtr.write_record([
                e.occurred_at,
                e.duration_seconds.map(|v| v.to_string()).unwrap_or_default(),
                bool_label(locale, e.used_stopwatch),
                e.consciousness.label(locale),
                types,
                bool_label(locale, e.aura_present),
                aura,
                triggers,
                post,
                e.recovery_minutes.map(|v| v.to_string()).unwrap_or_default(),
                bool_label(locale, e.injury_occurred),
                e.injury_details,
                bool_label(locale, e.rescue_med_given),
                e.rescue_med_details,
                bool_label(locale, e.emergency_called),
                e.reporter.label(locale),
                e.notes,
            ])?;
        }

        finish_csv(wtr)
    }

    pub fn export_daily_logs_csv(
        &self,
        filter: &DateRangeFilter,
        locale: Locale,
    ) -> CoreResult<String> {
        let entries = self.list_daily_logs(filter)?;
        let mut wtr = csv::Writer::from_writer(Vec::new());
        wtr.write_record([
            t(locale, "csv.dl.date"),
            t(locale, "csv.dl.meds_taken"),
            t(locale, "csv.dl.missed_note"),
            t(locale, "csv.dl.sleep_hours"),
            t(locale, "csv.dl.sleep_quality"),
            t(locale, "csv.dl.stress"),
            t(locale, "csv.dl.side_effects"),
            t(locale, "csv.dl.cycle_phase"),
            t(locale, "csv.dl.notes"),
        ])?;

        for e in entries {
            let side_effects = join_tags(locale, "side_effect", &e.side_effects, "; ");
            wtr.write_record([
                e.date,
                bool_label(locale, e.meds_taken),
                e.missed_meds_note,
                e.sleep_hours.map(|h| format!("{h:.1}")).unwrap_or_default(),
                e.sleep_quality
                    .map(|q| q.label(locale))
                    .unwrap_or_default(),
                e.stress_level.map(|s| s.to_string()).unwrap_or_default(),
                side_effects,
                e.cycle_phase
                    .map(|c| c.label(locale))
                    .unwrap_or_default(),
                e.notes,
            ])?;
        }

        finish_csv(wtr)
    }

    pub fn export_medication_intakes_csv(
        &self,
        filter: &DateRangeFilter,
        locale: Locale,
    ) -> CoreResult<String> {
        let entries = self.list_medication_intakes(filter)?;
        let mut wtr = csv::Writer::from_writer(Vec::new());
        wtr.write_record([
            t(locale, "csv.intake.scheduled_date"),
            t(locale, "csv.intake.scheduled_time"),
            t(locale, "csv.intake.medication"),
            t(locale, "csv.intake.dosage"),
            t(locale, "csv.intake.status"),
            t(locale, "csv.intake.taken_at"),
            t(locale, "csv.intake.notes"),
        ])?;

        for e in entries {
            wtr.write_record([
                e.scheduled_date,
                e.scheduled_time.unwrap_or_default(),
                e.medication_name,
                e.dosage,
                e.status.label(locale),
                e.taken_at,
                e.notes,
            ])?;
        }

        finish_csv(wtr)
    }
}

fn join_tags(locale: Locale, ns: &str, items: &[String], sep: &str) -> String {
    items
        .iter()
        .map(|item| translate_tag(locale, ns, item))
        .collect::<Vec<_>>()
        .join(sep)
}

fn opt_u16(val: Option<u16>) -> String {
    val.map(|v| v.to_string()).unwrap_or_default()
}

fn bool_label(locale: Locale, val: bool) -> String {
    if val {
        t(locale, "bool.yes")
    } else {
        t(locale, "bool.no")
    }
}

fn finish_csv(wtr: csv::Writer<Vec<u8>>) -> CoreResult<String> {
    let bytes = wtr
        .into_inner()
        .map_err(|e| CoreError::export_msg("err.prefix.csv", e.to_string()))?;
    let body = String::from_utf8(bytes)
        .map_err(|e| CoreError::export_msg("err.prefix.csv", e.to_string()))?;
    Ok(format!("{UTF8_BOM}{body}"))
}
