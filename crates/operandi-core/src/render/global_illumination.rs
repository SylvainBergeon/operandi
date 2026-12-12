//! The Render item's Global Illumination tab rows (render settings
//! mapping plan, 2026-12-12): ambient light, indirect illumination,
//! environment importance sampling and irradiance caching. Caustics live
//! on `RenderSettings` itself (Direct Caustics spec v1).
//!
//! Cycles is a path tracer, so only some rows change the render:
//! Ambient Intensity and Color (an even light from every direction that
//! the camera doesn't see), Indirect Illumination's switch (bounced light
//! off matte surfaces) and its Bounces (the same setting as Diffuse
//! Depth). The other rows belong to the reference's older renderer; they
//! are kept with the scene, so imported values survive, and the panel
//! shows them greyed (UIC-92).
use serde::{Deserialize, Serialize};

/// Indirect Samples a scene starts with.
pub const DEFAULT_INDIRECT_SAMPLES: u32 = 64;
/// Environment Samples a scene starts with.
pub const DEFAULT_ENVIRONMENT_SAMPLES: u32 = 256;
/// Irradiance Samples a scene starts with.
pub const DEFAULT_IRRADIANCE_SAMPLES: u32 = 256;
/// Irradiance Rate a scene starts with, in pixels.
pub const DEFAULT_IRRADIANCE_RATE: f64 = 2.5;
/// Irradiance Ratio a scene starts with.
pub const DEFAULT_IRRADIANCE_RATIO: f64 = 6.0;
/// Most samples the sample-count rows take.
pub const MAX_GI_SAMPLES: u32 = 65536;
/// Most Ambient Intensity the panel takes, W/sr/m².
pub const MAX_AMBIENT_INTENSITY: f64 = 1e6;

/// Indirect SSS (kept; Cycles always lets bounced light reach
/// subsurface materials). Labels are provisional (RS-L66 gives only the
/// saved words).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum IndirectSss {
    None,
    #[default]
    IndirectAffectsSss,
    SssAffectsIndirect,
    Both,
}

impl IndirectSss {
    pub const ALL: [Self; 4] = [
        Self::None,
        Self::IndirectAffectsSss,
        Self::SssAffectsIndirect,
        Self::Both,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::IndirectAffectsSss => "Indirect Affects SSS",
            Self::SssAffectsIndirect => "SSS Affects Indirect",
            Self::Both => "Both",
        }
    }
}

/// Irradiance Usage (kept): which bounces the cache served. Labels are
/// provisional (RS-L72 gives only the saved words).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum IrradianceUsage {
    FirstBounce,
    SecondBounce,
    #[default]
    FirstAndSecondBounces,
}

impl IrradianceUsage {
    pub const ALL: [Self; 3] = [
        Self::FirstBounce,
        Self::SecondBounce,
        Self::FirstAndSecondBounces,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::FirstBounce => "First Bounce",
            Self::SecondBounce => "Second Bounce",
            Self::FirstAndSecondBounces => "First and Second Bounces",
        }
    }
}

/// The Global Illumination tab's rows. `Default` is what a scene saved
/// before the tab had them meant: no ambient light, bounced light on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GlobalIllumination {
    /// Ambient Intensity, W/sr/m²: radiance of an even light from every
    /// direction. 0 is none.
    pub ambient_intensity: f64,
    /// Ambient Color, linear RGB.
    pub ambient_color: [f64; 3],
    /// Indirect Illumination's Enable: light bounces off matte surfaces.
    /// Off leaves direct light, reflections and refractions.
    pub indirect: bool,
    /// Indirect Samples (kept; Cycles traces one bounce path per sample).
    pub indirect_samples: u32,
    /// Indirect Range in metres, 0 no limit (kept; no Cycles twin).
    pub indirect_range: f64,
    /// Indirect SSS (kept).
    pub indirect_sss: IndirectSss,
    /// Indirect Volumetrics (kept; wired in stage 2).
    pub indirect_volumetrics: bool,
    /// Environment Importance Sampling's Enable (kept; wired in stage 2).
    pub environment_importance: bool,
    /// Environment Samples (kept; Cycles samples the world once per
    /// sample).
    pub environment_samples: u32,
    /// Irradiance Caching (kept; Cycles has no irradiance cache).
    pub irradiance: IrradianceCaching,
}

impl Default for GlobalIllumination {
    fn default() -> Self {
        Self {
            ambient_intensity: 0.0,
            ambient_color: [1.0; 3],
            indirect: true,
            indirect_samples: DEFAULT_INDIRECT_SAMPLES,
            indirect_range: 0.0,
            indirect_sss: IndirectSss::default(),
            indirect_volumetrics: false,
            environment_importance: true,
            environment_samples: DEFAULT_ENVIRONMENT_SAMPLES,
            irradiance: IrradianceCaching::default(),
        }
    }
}

/// The Irradiance Caching section, kept with the scene only.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct IrradianceCaching {
    pub enabled: bool,
    pub usage: IrradianceUsage,
    pub samples: u32,
    /// Irradiance Rate, pixels.
    pub rate: f64,
    pub ratio: f64,
    pub walkthrough: bool,
}

impl Default for IrradianceCaching {
    fn default() -> Self {
        Self {
            enabled: true,
            usage: IrradianceUsage::default(),
            samples: DEFAULT_IRRADIANCE_SAMPLES,
            rate: DEFAULT_IRRADIANCE_RATE,
            ratio: DEFAULT_IRRADIANCE_RATIO,
            walkthrough: false,
        }
    }
}

impl GlobalIllumination {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// The ambient light's radiance (linear RGB): colour × intensity.
    pub fn ambient_radiance(&self) -> [f64; 3] {
        self.ambient_color.map(|c| c * self.ambient_intensity)
    }

    pub fn validate(&self) -> crate::Result<()> {
        let finite_in = |v: f64, lo: f64, hi: f64| v.is_finite() && (lo..=hi).contains(&v);
        if !finite_in(self.ambient_intensity, 0.0, MAX_AMBIENT_INTENSITY) {
            return Err(format!(
                "Ambient Intensity must be 0 to {MAX_AMBIENT_INTENSITY}"
            ));
        }
        if self.ambient_color.iter().any(|&c| !finite_in(c, 0.0, 1e6)) {
            return Err("Ambient Color must be 0 or more".into());
        }
        let samples = [
            ("Indirect Samples", self.indirect_samples),
            ("Environment Samples", self.environment_samples),
            ("Irradiance Samples", self.irradiance.samples),
        ];
        for (label, n) in samples {
            if !(1..=MAX_GI_SAMPLES).contains(&n) {
                return Err(format!("{label} must be 1 to {MAX_GI_SAMPLES}"));
            }
        }
        if !finite_in(self.indirect_range, 0.0, 1e9) {
            return Err("Indirect Range must be 0 or more".into());
        }
        if !finite_in(self.irradiance.rate, 0.0, 1e6) || !finite_in(self.irradiance.ratio, 0.0, 1e6)
        {
            return Err("Irradiance Rate and Ratio must be 0 or more".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid_and_light_nothing() {
        let gi = GlobalIllumination::default();
        gi.validate().unwrap();
        assert_eq!(gi.ambient_radiance(), [0.0; 3]);
        assert!(gi.indirect);
    }

    #[test]
    fn ambient_radiance_is_colour_times_intensity() {
        let gi = GlobalIllumination {
            ambient_intensity: 2.0,
            ambient_color: [1.0, 0.5, 0.0],
            ..Default::default()
        };
        assert_eq!(gi.ambient_radiance(), [2.0, 1.0, 0.0]);
    }

    #[test]
    fn bad_values_are_refused() {
        let bad = [
            GlobalIllumination {
                ambient_intensity: -1.0,
                ..Default::default()
            },
            GlobalIllumination {
                ambient_color: [f64::NAN, 1.0, 1.0],
                ..Default::default()
            },
            GlobalIllumination {
                indirect_samples: 0,
                ..Default::default()
            },
            GlobalIllumination {
                indirect_range: -2.0,
                ..Default::default()
            },
        ];
        for gi in bad {
            assert!(gi.validate().is_err(), "{gi:?}");
        }
    }
}
