//! Thuat toan SM-2 don gian cho flashcard (port tu shared/learning/sm2.js).

#[derive(Debug, Clone, PartialEq)]
pub struct Sm2Card {
    pub ease: f64,
    pub interval_days: i64,
    pub reps: i64,
    pub lapses: i64,
}

impl Default for Sm2Card {
    fn default() -> Self {
        Sm2Card {
            ease: 2.5,
            interval_days: 0,
            reps: 0,
            lapses: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sm2Next {
    pub ease: f64,
    pub interval_days: i64,
    pub reps: i64,
    pub lapses: i64,
    pub due_ms: i64,
    pub last_quality: i64,
}

pub fn review_flashcard(card: &Sm2Card, quality: i64, now_ms: i64) -> Sm2Next {
    let q = quality.clamp(0, 5);
    let mut ease = if card.ease == 0.0 { 2.5 } else { card.ease };
    let mut interval_days = card.interval_days;
    let mut reps = card.reps;
    let mut lapses = card.lapses;

    ease += 0.1 - (5 - q) as f64 * (0.08 + (5 - q) as f64 * 0.02);
    ease = ease.clamp(1.3, 3.0);

    if q < 3 {
        reps = 0;
        interval_days = 1;
        lapses += 1;
    } else {
        reps += 1;
        if reps == 1 {
            interval_days = 1;
        } else if reps == 2 {
            interval_days = 6;
        } else {
            interval_days = (interval_days as f64 * ease).round() as i64;
            if interval_days < 1 {
                interval_days = 1;
            }
        }
    }
    interval_days = interval_days.min(365);
    Sm2Next {
        ease: (ease * 100.0).round() / 100.0,
        interval_days,
        reps,
        lapses,
        due_ms: now_ms + interval_days * 86400000,
        last_quality: q,
    }
}
