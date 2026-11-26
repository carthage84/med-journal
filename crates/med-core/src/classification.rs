use serde::{Deserialize, Serialize};

/// Blood pressure category according to ESC/ESH & PTNT guidelines
/// with home blood pressure monitoring (HBPM) hypertension threshold (>= 135/85 mmHg).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BpCategory {
    Hypotension,
    Optimal,
    Normal,
    HighNormal,
    HypertensionGrade1,
    HypertensionGrade2,
    HypertensionGrade3,
}

impl BpCategory {
    pub fn classify(systolic: u16, diastolic: u16) -> Self {
        if systolic < 90 || diastolic < 60 {
            return Self::Hypotension;
        }
        if systolic >= 180 || diastolic >= 110 {
            return Self::HypertensionGrade3;
        }
        if systolic >= 160 || diastolic >= 100 {
            return Self::HypertensionGrade2;
        }
        if systolic >= 135 || diastolic >= 85 {
            return Self::HypertensionGrade1;
        }
        if systolic >= 130 || diastolic >= 80 {
            return Self::HighNormal;
        }
        if systolic >= 120 {
            return Self::Normal;
        }
        Self::Optimal
    }

    pub fn label_pl(self) -> &'static str {
        match self {
            Self::Hypotension => "Niedociśnienie",
            Self::Optimal => "Optymalne",
            Self::Normal => "Prawidłowe",
            Self::HighNormal => "Wysokie prawidłowe",
            Self::HypertensionGrade1 => "Nadciśnienie (próg domowy / I st.)",
            Self::HypertensionGrade2 => "Nadciśnienie II st.",
            Self::HypertensionGrade3 => "Nadciśnienie III st.",
        }
    }

    pub fn is_elevated_home(self) -> bool {
        matches!(
            self,
            Self::HypertensionGrade1 | Self::HypertensionGrade2 | Self::HypertensionGrade3
        )
    }
}

#[cfg(test)]
mod tests {
    use super::BpCategory;

    #[test]
    fn classifies_home_bp_thresholds_accurately() {
        assert_eq!(BpCategory::classify(88, 62), BpCategory::Hypotension);
        assert_eq!(BpCategory::classify(118, 76), BpCategory::Optimal);
        assert_eq!(BpCategory::classify(126, 78), BpCategory::Normal);
        assert_eq!(BpCategory::classify(132, 82), BpCategory::HighNormal);
        assert_eq!(BpCategory::classify(135, 84), BpCategory::HypertensionGrade1);
        assert_eq!(BpCategory::classify(128, 86), BpCategory::HypertensionGrade1);
        assert_eq!(BpCategory::classify(164, 92), BpCategory::HypertensionGrade2);
        assert_eq!(BpCategory::classify(182, 112), BpCategory::HypertensionGrade3);
    }
}
