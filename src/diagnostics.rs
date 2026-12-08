use std::time::{Duration, Instant};

#[derive(Default)]
struct FrameStats {
    frames: u64,
    overviews: u64,
    empty: u64,
    skipped: u64,
    gaps_over_50ms: u64,
    gaps_over_250ms: u64,
    max_gap: Duration,
    max_work: Duration,
}

pub(crate) struct Diagnostics {
    started: Instant,
    reported: Instant,
    stats: FrameStats,
}

impl Diagnostics {
    pub fn enabled() -> Option<Self> {
        std::env::var_os("ROMAN_GLIDE_DIAGNOSTICS")?;
        let now = Instant::now();
        Some(Self {
            started: now,
            reported: now,
            stats: FrameStats::default(),
        })
    }

    pub fn frame(
        &mut self,
        gap: Duration,
        work: Duration,
        overview: bool,
        empty: bool,
        presented: bool,
    ) {
        let now = Instant::now();
        let uptime = now.duration_since(self.started).as_secs_f64();
        let stats = &mut self.stats;
        stats.gaps_over_50ms += u64::from(gap >= Duration::from_millis(50));
        stats.gaps_over_250ms += u64::from(gap >= Duration::from_millis(250));
        stats.max_gap = stats.max_gap.max(gap);
        if gap >= Duration::from_millis(250) {
            eprintln!(
                "roman_gap uptime={uptime:.3} gap_ms={} frame_work_ms={}",
                gap.as_millis(),
                work.as_millis()
            );
        }
        stats.frames += 1;
        stats.overviews += u64::from(overview);
        stats.empty += u64::from(empty);
        stats.skipped += u64::from(!presented);
        stats.max_work = stats.max_work.max(work);
        let interval = now.duration_since(self.reported);
        if interval >= Duration::from_secs(10) {
            eprintln!(
                "roman_frames uptime={uptime:.3} interval={:.3} frames={} overviews={} empty={} skipped={} gaps50={} gaps250={} max_gap_ms={} max_work_ms={}",
                interval.as_secs_f64(),
                stats.frames,
                stats.overviews,
                stats.empty,
                stats.skipped,
                stats.gaps_over_50ms,
                stats.gaps_over_250ms,
                stats.max_gap.as_millis(),
                stats.max_work.as_millis(),
            );
            self.reported = now;
            self.stats = FrameStats::default();
        }
    }
}
