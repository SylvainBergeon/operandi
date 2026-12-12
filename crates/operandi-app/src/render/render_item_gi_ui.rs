//! The Render item's Global Illumination tab (render settings mapping
//! plan 2026-12-12, built on Direct Caustics spec v1). Sections in the
//! reference order: Ambient Light, Indirect Illumination, Environment
//! Importance Sampling, Irradiance Caching, Caustics.
//!
//! Rows Cycles reads are live. Rows that belong to the reference's older
//! renderer (Indirect Samples, Range, Indirect SSS, Environment Samples,
//! the whole Irradiance Caching section and the photon rows) stay in
//! place, greyed with the reason (UIC-92), and keep their saved values.
//! Indirect Volumetrics and Environment Importance Sampling are greyed
//! until the renderer interface carries them (plan stage 2).
use crate::form::Unit;
use crate::form::rows::{check_d, choice_d, number_d, section};
use crate::unavailable::Gate;
use crate::*;
use operandi_core::render_settings::{
    Caustics, IndirectSss, IrradianceUsage, MAX_AMBIENT_INTENSITY, MAX_DEPTH, MAX_GI_SAMPLES,
    MAX_LOCAL_PHOTONS, MAX_TOTAL_PHOTONS, RenderSettings,
};

/// Why a row of the reference's older renderer is greyed: Cycles traces
/// every bounce itself and has nothing for it to drive.
const LEGACY_ONLY: &str = "Kept with the scene. Cycles traces every bounce \
                           itself, so it has nothing for this to change";
/// Why the irradiance cache rows are greyed.
const NO_IRRADIANCE_CACHE: &str = "Kept with the scene. Cycles has no irradiance \
                                   cache: it traces bounced light every sample";
/// Why the photon rows are greyed (DC-Q02).
const NO_PHOTONS: &str = "Kept with the scene. Cycles traces caustics without photons";
/// Rows the renderer interface doesn't carry yet (plan stage 2).
const NOT_WIRED_YET: &str = "Kept with the scene. Cycles doesn't read this yet";

/// The whole tab. `note` collects each row's response for the one
/// "Render Settings" undo step (RI-04).
pub(crate) fn global_illumination_tab(
    ui: &mut Ui,
    s: &mut RenderSettings,
    defaults: &RenderSettings,
    note: &mut impl FnMut(Response),
) {
    ambient_section(ui, s, defaults, note);
    indirect_section(ui, s, defaults, note);
    environment_section(ui, s, defaults, note);
    irradiance_section(ui, s, defaults, note);
    caustics_section(ui, s, defaults, note);
}

/// Ambient Light: an even light from every direction that the camera
/// doesn't see (Cycles: added to the world beside dome lights). Ambient
/// Color greys while the intensity is 0 (UIC-92, UIC-93).
fn ambient_section(
    ui: &mut Ui,
    s: &mut RenderSettings,
    defaults: &RenderSettings,
    note: &mut impl FnMut(Response),
) {
    let (g, d) = (&mut s.gi, &defaults.gi);
    section(ui, "Ambient Light", false, |ui| {
        note(number_d(
            ui,
            "Ambient Intensity",
            &mut g.ambient_intensity,
            d.ambient_intensity,
            Unit::Suffix(" W/srm²"),
            0.0..=MAX_AMBIENT_INTENSITY,
            "Even light from every direction, lighting everything a little. The \
             camera doesn't see it, and nearby surfaces shade it like sky light",
        ));
        ui.gated_ui(
            crate::unavailable::unless(g.ambient_intensity > 0.0, "Ambient Intensity is 0"),
            |ui| {
                crate::form::rows::status(g.ambient_color != d.ambient_color);
                ui.horizontal(|ui| {
                    crate::option_row::label(ui, "Ambient Color");
                    crate::option_row::fill(ui, |ui| {
                        let field = crate::colour_field::show(
                            ui,
                            &mut g.ambient_color,
                            crate::colour_field::Options::ui(),
                        );
                        note(field.response.on_hover_text("Colour of the ambient light"));
                    })
                });
            },
        );
    });
}

/// Indirect Illumination: its switch cuts bounced light off matte
/// surfaces; Bounces is Settings ▸ Diffuse Depth itself (plan J1).
fn indirect_section(
    ui: &mut Ui,
    s: &mut RenderSettings,
    defaults: &RenderSettings,
    note: &mut impl FnMut(Response),
) {
    section(ui, "Indirect Illumination", false, |ui| {
        // UIC-87: a checkbox row has no left label.
        note(check_d(
            ui,
            "Enable",
            &mut s.gi.indirect,
            defaults.gi.indirect,
            "Light bounces off matte surfaces onto others. Off leaves direct light, \
             reflections and refractions only",
        ));
        let off = crate::unavailable::unless(s.gi.indirect, "Indirect Illumination is off");
        ui.gated_ui(crate::unavailable::first([off, Some(LEGACY_ONLY)]), |ui| {
            note(number_d(
                ui,
                "Indirect Samples",
                &mut s.gi.indirect_samples,
                defaults.gi.indirect_samples,
                Unit::Count,
                1..=MAX_GI_SAMPLES,
                "Cycles follows one bounce path per pixel sample: raise Maximum Quality",
            ));
        });
        ui.gated_ui(off, |ui| {
            note(number_d(
                ui,
                "Bounces",
                &mut s.diffuse_depth,
                defaults.diffuse_depth,
                Unit::Count,
                0..=MAX_DEPTH,
                "Most times light bounces off matte surfaces. The same setting as \
                 Diffuse Depth on the Settings tab",
            ));
        });
        ui.gated_ui(crate::unavailable::first([off, Some(LEGACY_ONLY)]), |ui| {
            note(number_d(
                ui,
                "Range",
                &mut s.gi.indirect_range,
                defaults.gi.indirect_range,
                Unit::Distance,
                0.0..=1e9,
                "How far bounced light reaches; 0 is no limit. Cycles always traces \
                 the whole way",
            ));
        });
        ui.gated_ui(Some(LEGACY_ONLY), |ui| {
            let options: Vec<(IndirectSss, &str)> =
                IndirectSss::ALL.iter().map(|&o| (o, o.label())).collect();
            note(choice_d(
                ui,
                "Indirect SSS",
                &mut s.gi.indirect_sss,
                &defaults.gi.indirect_sss,
                &options,
                "Cycles always lets bounced light reach subsurface materials",
            ));
        });
        ui.gated_ui(
            crate::unavailable::first([off, Some(NOT_WIRED_YET)]),
            |ui| {
                note(check_d(
                    ui,
                    "Indirect Volumetrics",
                    &mut s.gi.indirect_volumetrics,
                    defaults.gi.indirect_volumetrics,
                    "Light bounces inside fog and smoke",
                ));
            },
        );
    });
}

/// Environment Importance Sampling (stage 2 wires Enable to Cycles' world
/// importance sampling; Environment Samples has no twin).
fn environment_section(
    ui: &mut Ui,
    s: &mut RenderSettings,
    defaults: &RenderSettings,
    note: &mut impl FnMut(Response),
) {
    let (g, d) = (&mut s.gi, &defaults.gi);
    section(ui, "Environment Importance Sampling", false, |ui| {
        ui.gated_ui(Some(NOT_WIRED_YET), |ui| {
            note(check_d(
                ui,
                "Enable",
                &mut g.environment_importance,
                d.environment_importance,
                "Aims rays at the bright parts of the environment, such as the sun in \
                 an HDR image",
            ));
        });
        ui.gated_ui(Some(LEGACY_ONLY), |ui| {
            note(number_d(
                ui,
                "Environment Samples",
                &mut g.environment_samples,
                d.environment_samples,
                Unit::Count,
                1..=MAX_GI_SAMPLES,
                "Cycles samples the environment once per pixel sample",
            ));
        });
    });
}

/// Irradiance Caching: the whole section is greyed (no Cycles cache).
fn irradiance_section(
    ui: &mut Ui,
    s: &mut RenderSettings,
    defaults: &RenderSettings,
    note: &mut impl FnMut(Response),
) {
    let (ic, d) = (&mut s.gi.irradiance, &defaults.gi.irradiance);
    section(ui, "Irradiance Caching", false, |ui| {
        ui.gated_ui(Some(NO_IRRADIANCE_CACHE), |ui| {
            note(check_d(
                ui,
                "Enable",
                &mut ic.enabled,
                d.enabled,
                NO_IRRADIANCE_CACHE,
            ));
            let options: Vec<(IrradianceUsage, &str)> = IrradianceUsage::ALL
                .iter()
                .map(|&o| (o, o.label()))
                .collect();
            note(choice_d(
                ui,
                "Irradiance Usage",
                &mut ic.usage,
                &d.usage,
                &options,
                NO_IRRADIANCE_CACHE,
            ));
            note(number_d(
                ui,
                "Irradiance Samples",
                &mut ic.samples,
                d.samples,
                Unit::Count,
                1..=MAX_GI_SAMPLES,
                NO_IRRADIANCE_CACHE,
            ));
            note(number_d(
                ui,
                "Irradiance Rate",
                &mut ic.rate,
                d.rate,
                Unit::Suffix(" px"),
                0.0..=1e6,
                NO_IRRADIANCE_CACHE,
            ));
            note(number_d(
                ui,
                "Irradiance Ratio",
                &mut ic.ratio,
                d.ratio,
                Unit::Scalar,
                0.0..=1e6,
                NO_IRRADIANCE_CACHE,
            ));
            note(check_d(
                ui,
                "Walkthrough Mode",
                &mut ic.walkthrough,
                d.walkthrough,
                NO_IRRADIANCE_CACHE,
            ));
        });
    });
}

/// Caustics (Direct Caustics spec v1). Indirect Caustics moved here from
/// Settings ▸ More (DC-Q05). The photon rows are greyed (DC-Q02).
fn caustics_section(
    ui: &mut Ui,
    s: &mut RenderSettings,
    defaults: &RenderSettings,
    note: &mut impl FnMut(Response),
) {
    section(ui, "Caustics", false, |ui| {
        let d = &defaults.direct_caustics;
        let dc = &mut s.direct_caustics;
        note(check_d(
            ui,
            "Direct Caustics",
            &mut dc.enabled,
            d.enabled,
            "Lights focused by glass and liquids throw bright patterns on what they \
             land on. Each light's Affect Caustics sets its share; glass needs smooth \
             shading",
        ));
        let off = crate::unavailable::unless(dc.enabled, "Direct Caustics is off");
        ui.gated_ui(crate::unavailable::first([off, Some(NO_PHOTONS)]), |ui| {
            note(number_d(
                ui,
                "Total Photons",
                &mut dc.total_photons,
                d.total_photons,
                Unit::Count,
                1..=MAX_TOTAL_PHOTONS,
                "Raise Maximum Quality for cleaner caustics",
            ));
            note(number_d(
                ui,
                "Local Photons",
                &mut dc.local_photons,
                d.local_photons,
                Unit::Count,
                1..=MAX_LOCAL_PHOTONS,
                NO_PHOTONS,
            ));
            note(check_d(
                ui,
                "Walkthrough Mode",
                &mut dc.walkthrough,
                d.walkthrough,
                "Cycles works caustics out again every frame",
            ));
        });
        let options: Vec<(Caustics, &str)> =
            Caustics::ALL.iter().map(|&c| (c, c.label())).collect();
        note(choice_d(
            ui,
            "Indirect Caustics",
            &mut s.caustics,
            &defaults.caustics,
            &options,
            "Whether bounced light focused by mirrors and glass is traced, such as the \
             sky through a glass. None is faster and cleaner, less real",
        ));
    });
}
