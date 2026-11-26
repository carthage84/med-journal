use crate::error::CoreResult;
use crate::models::DateRangeFilter;
use crate::storage::Database;

const UTF8_BOM: &str = "\u{FEFF}";

impl Database {
    pub fn export_blood_pressure_csv(&self, filter: &DateRangeFilter) -> CoreResult<String> {
        let entries = self.list_blood_pressure(filter)?;
        let mut wtr = csv::Writer::from_writer(Vec::new());
        wtr.write_record([
            "Data i godzina",
            "Pora dnia",
            "SYS 1 (mmHg)",
            "DIA 1 (mmHg)",
            "Puls 1 (ud./min)",
            "SYS 2 (mmHg)",
            "DIA 2 (mmHg)",
            "Puls 2 (ud./min)",
            "Średnia SYS",
            "Średnia DIA",
            "Średni puls",
            "Klasyfikacja (ESC/PTNT)",
            "Ramię",
            "Pozycja",
            "Relacja do leków",
            "Arytmia",
            "Objawy",
            "Notatki",
        ])?;

        for e in entries {
            wtr.write_record([
                e.measured_at,
                e.day_period.label_pl().to_string(),
                e.systolic.to_string(),
                e.diastolic.to_string(),
                opt_u16(e.pulse),
                opt_u16(e.systolic_2),
                opt_u16(e.diastolic_2),
                opt_u16(e.pulse_2),
                e.avg_systolic.to_string(),
                e.avg_diastolic.to_string(),
                opt_u16(e.avg_pulse),
                e.category.label_pl().to_string(),
                e.arm.label_pl().to_string(),
                e.posture.label_pl().to_string(),
                e.medication_relation.label_pl().to_string(),
                bool_pl(e.arrhythmia_detected).to_string(),
                e.symptoms.join("; "),
                e.notes,
            ])?;
        }

        finish_csv(wtr)
    }

    pub fn export_seizures_csv(&self, filter: &DateRangeFilter) -> CoreResult<String> {
        let entries = self.list_seizures(filter)?;
        let mut wtr = csv::Writer::from_writer(Vec::new());
        wtr.write_record([
            "Data i godzina",
            "Czas trwania (s)",
            "Stoper",
            "Świadomość",
            "Typ / objawy napadu",
            "Aura",
            "Objawy aury",
            "Wyzwalacze",
            "Stan po napadzie",
            "Powrót do siebie (min)",
            "Uraz",
            "Opis urazu",
            "Lek doraźny",
            "Szczegóły leku doraźnego",
            "Wezwano pogotowie",
            "Kto opisał",
            "Notatki",
        ])?;

        for e in entries {
            wtr.write_record([
                e.occurred_at,
                e.duration_seconds.map(|v| v.to_string()).unwrap_or_default(),
                bool_pl(e.used_stopwatch).to_string(),
                e.consciousness.label_pl().to_string(),
                e.seizure_types.join("; "),
                bool_pl(e.aura_present).to_string(),
                e.aura_symptoms.join("; "),
                e.triggers.join("; "),
                e.post_ictal_symptoms.join("; "),
                e.recovery_minutes.map(|v| v.to_string()).unwrap_or_default(),
                bool_pl(e.injury_occurred).to_string(),
                e.injury_details,
                bool_pl(e.rescue_med_given).to_string(),
                e.rescue_med_details,
                bool_pl(e.emergency_called).to_string(),
                e.reporter.label_pl().to_string(),
                e.notes,
            ])?;
        }

        finish_csv(wtr)
    }

    pub fn export_daily_logs_csv(&self, filter: &DateRangeFilter) -> CoreResult<String> {
        let entries = self.list_daily_logs(filter)?;
        let mut wtr = csv::Writer::from_writer(Vec::new());
        wtr.write_record([
            "Data",
            "Leki przyjęte",
            "Pominięte leki",
            "Sen (godz.)",
            "Jakość snu",
            "Stres (1-5)",
            "Działania niepożądane",
            "Faza cyklu",
            "Notatki",
        ])?;

        for e in entries {
            wtr.write_record([
                e.date,
                bool_pl(e.meds_taken).to_string(),
                e.missed_meds_note,
                e.sleep_hours.map(|h| format!("{h:.1}")).unwrap_or_default(),
                e.sleep_quality
                    .map(|q| q.label_pl().to_string())
                    .unwrap_or_default(),
                e.stress_level.map(|s| s.to_string()).unwrap_or_default(),
                e.side_effects.join("; "),
                e.cycle_phase
                    .map(|c| c.label_pl().to_string())
                    .unwrap_or_default(),
                e.notes,
            ])?;
        }

        finish_csv(wtr)
    }
}

fn opt_u16(val: Option<u16>) -> String {
    val.map(|v| v.to_string()).unwrap_or_default()
}

fn bool_pl(val: bool) -> &'static str {
    if val { "Tak" } else { "Nie" }
}

fn finish_csv(wtr: csv::Writer<Vec<u8>>) -> CoreResult<String> {
    let bytes = wtr
        .into_inner()
        .map_err(|e| crate::error::CoreError::Export(e.to_string()))?;
    let body = String::from_utf8(bytes)
        .map_err(|e| crate::error::CoreError::Export(e.to_string()))?;
    Ok(format!("{UTF8_BOM}{body}"))
}
