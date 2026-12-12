//! Render item rows that only Cycles has (render settings audit part 2,
//! CYCLES-EXTRAS RS-C list, 2026-12-12). Jason 2026-12-12: settings Cycles
//! has that the reference app lacks go into the panel where they belong,
//! so speed and quality controls aren't left out.
//!
//! Homes: Settings ▸ Ray Depth (Volume Depth, Transparency Depth, Total
//! Bounces), Settings ▸ More (Minimum Samples, Seed, Animate Seed, Clamp
//! Direct, Time Limit), Global Illumination ▸ Lights (Light Tree, Light
//! Threshold), ▸ Caustics (Filter Glossy) and ▸ Path Guiding.
//!
//! `Default` is what a scene saved before these rows rendered with
//! (Cycles' own values), except Transparency Depth: it used to follow
//! Refraction Depth, so a leafy tree went black at low refraction depths
//! (RS-C12); it now starts at 8 on its own.
use serde::{Deserialize, Serialize};

/// Most samples Minimum Samples and Training Samples take.
pub const MAX_EXTRA_SAMPLES: u32 = 65_536;
/// Most Clamp Direct takes (same ceiling as Maximum Radiance).
pub const MAX_CLAMP_DIRECT: f64 = 1e6;
/// Most minutes the final render Time Limit takes (same as the Preview's).
pub const MAX_FINAL_MINUTES: f64 = crate::render_settings::MAX_PREVIEW_MINUTES;
/// Transparency Depth for new and old scenes (Cycles' UI default).
pub const DEFAULT_TRANSPARENCY_DEPTH: u32 = 8;
/// Cycles' volume bounce limit, what scenes rendered with before the row.
pub const DEFAULT_VOLUME_DEPTH: u32 = 7;
/// Cycles' Filter Glossy default.
pub const DEFAULT_FILTER_GLOSSY: f64 = 1.0;
/// Most Filter Glossy and Light Threshold take.
pub const MAX_FILTER_GLOSSY: f64 = 10.0;
pub const MAX_LIGHT_THRESHOLD: f64 = 1.0;
/// Cycles' path guiding training samples default.
pub const DEFAULT_TRAINING_SAMPLES: u32 = 128;

/// The Cycles-only rows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CyclesExtras {
    /// RS-C02 Minimum Samples: samples every pixel takes before Noise
    /// Threshold may stop it. 0 lets Cycles pick.
    pub min_samples: u32,
    /// RS-C04 Seed: which noise pattern renders.
    pub seed: u32,
    /// RS-C04 Animate Seed: the seed adds the frame number, so noise
    /// doesn't stick to the screen in animations.
    pub animate_seed: bool,
    /// RS-C14 Clamp Direct: light seen directly is clamped to this; 0 is off.
    pub clamp_direct: f64,
    /// RS-C03 Time Limit for final renders (F9), minutes; 0 is no limit.
    pub time_limit: f64,
    /// RS-C10 Total Bounces: cap on every kind of bounce together; 0 is
    /// automatic (the largest of the depths).
    pub total_bounces: u32,
    /// RS-C11 Volume Depth: bounces inside smoke and fog.
    pub volume_depth: u32,
    /// RS-C12 Transparency Depth: see-through layers (cut-out leaves) a
    /// ray passes before it stops.
    pub transparency_depth: u32,
    /// RS-C07 Light Tree: pick lights by how much they matter.
    pub light_tree: bool,
    /// RS-C08 Light Threshold: lights dimmer than this at a point are
    /// skipped; 0 is off.
    pub light_threshold: f64,
    /// RS-C15 Filter Glossy: blurs sharp glossy bounces after the first.
    pub filter_glossy: f64,
    /// RS-C18 Path Guiding (CPU renders only).
    pub path_guiding: bool,
    /// RS-C19 which kinds of bounce are guided, and its training samples.
    pub surface_guiding: bool,
    pub volume_guiding: bool,
    pub training_samples: u32,
}

impl Default for CyclesExtras {
    fn default() -> Self {
        Self {
            min_samples: 0,
            seed: 0,
            animate_seed: false,
            clamp_direct: 0.0,
            time_limit: 0.0,
            total_bounces: 0,
            volume_depth: DEFAULT_VOLUME_DEPTH,
            transparency_depth: DEFAULT_TRANSPARENCY_DEPTH,
            light_tree: true,
            light_threshold: 0.0,
            filter_glossy: DEFAULT_FILTER_GLOSSY,
            path_guiding: false,
            surface_guiding: true,
            volume_guiding: true,
            training_samples: DEFAULT_TRAINING_SAMPLES,
        }
    }
}

impl CyclesExtras {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// The seed Cycles renders `frame` with.
    pub fn seed_at(&self, frame: i64) -> u32 {
        if self.animate_seed {
            self.seed.wrapping_add(frame as u32)
        } else {
            self.seed
        }
    }

    /// Final render time limit in seconds (0 = none).
    pub fn time_limit_seconds(&self) -> f64 {
        self.time_limit * 60.0
    }

    pub fn validate(&self) -> crate::Result<()> {
        let in_range = |v: f64, hi: f64| v.is_finite() && (0.0..=hi).contains(&v);
        let max_depth = crate::render_settings::MAX_DEPTH;
        let checks: [(bool, String); 7] = [
            (
                self.min_samples <= MAX_EXTRA_SAMPLES,
                format!("Minimum Samples must be 0 to {MAX_EXTRA_SAMPLES}"),
            ),
            (
                in_range(self.clamp_direct, MAX_CLAMP_DIRECT),
                format!("Clamp Direct must be 0 to {MAX_CLAMP_DIRECT}"),
            ),
            (
                in_range(self.time_limit, MAX_FINAL_MINUTES),
                format!("Time Limit must be 0 to {MAX_FINAL_MINUTES} minutes"),
            ),
            (
                self.total_bounces <= max_depth
                    && self.volume_depth <= max_depth
                    && self.transparency_depth <= max_depth,
                format!("Ray depths must be 0 to {max_depth}"),
            ),
            (
                in_range(self.light_threshold, MAX_LIGHT_THRESHOLD),
                format!("Light Threshold must be 0 to {MAX_LIGHT_THRESHOLD}"),
            ),
            (
                in_range(self.filter_glossy, MAX_FILTER_GLOSSY),
                format!("Filter Glossy must be 0 to {MAX_FILTER_GLOSSY}"),
            ),
            (
                (1..=MAX_EXTRA_SAMPLES).contains(&self.training_samples),
                format!("Training Samples must be 1 to {MAX_EXTRA_SAMPLES}"),
            ),
        ];
        match checks.into_iter().find(|(ok, _)| !ok) {
            Some((_, message)) => Err(message),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_match_cycles() {
        let c = CyclesExtras::default();
        c.validate().unwrap();
        assert!(c.light_tree && !c.path_guiding);
        assert_eq!(c.volume_depth, 7);
        assert_eq!(c.seed_at(12), 0);
    }

    #[test]
    fn animate_seed_adds_the_frame() {
        let c = CyclesExtras {
            seed: 5,
            animate_seed: true,
            ..Default::default()
        };
        assert_eq!(c.seed_at(3), 8);
        assert_eq!(c.seed_at(-1), 4);
    }

    #[test]
    fn out_of_range_rows_are_refused() {
        for bad in [
            CyclesExtras {
                clamp_direct: f64::NAN,
                ..Default::default()
            },
            CyclesExtras {
                volume_depth: 129,
                ..Default::default()
            },
            CyclesExtras {
                training_samples: 0,
                ..Default::default()
            },
            CyclesExtras {
                time_limit: -1.0,
                ..Default::default()
            },
        ] {
            assert!(bad.validate().is_err(), "{bad:?}");
        }
    }
}
