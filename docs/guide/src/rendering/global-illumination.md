<!-- help-ids: Render Item: Global Illumination Tab ; template: panel ; since: 0.1.0 -->
# Render item: Global Illumination tab

The **Global Illumination** tab of the Render item sets how light spreads around the scene after it first lands: an even ambient light, light bouncing off surfaces, and caustics (bright patterns focused by glass).

Click **Render** at the top of the Shader Tree, then click **Global Illumination** in the Properties panel.

Cycles traces every bounce of light itself. Some rows on this tab belong to an older kind of renderer that saved time by guessing (a cache of bounced light, photons for caustics). Cycles has nothing for them to change, so they stay where they are, greyed, and keep the values a scene came with. Hover over a greyed row to see why.

## Parts of the tab

### Ambient Light

| Name | What it does | Default |
|---|---|---|
| **Ambient Intensity** | Adds even light from every direction, so nothing is fully black. The camera doesn't see it as a background. Corners and the undersides of things still get less of it, like light from an overcast sky. | 0 W/srm² (off) |
| **Ambient Color** | The ambient light's colour. Greyed while **Ambient Intensity** is 0. | White |

### Indirect Illumination

| Name | What it does | Default |
|---|---|---|
| **Enable** | Light bounces off matte surfaces onto others: a red wall tints the floor next to it. Off leaves direct light, reflections and refractions only, which is faster and darker. | On |
| **Indirect Samples** | Greyed. Cycles follows one bounce path per pixel sample; raise **Maximum Quality** on the Settings tab instead. | 64 |
| **Bounces** | The most times light bounces off matte surfaces. This is the same setting as **Diffuse Depth** on the Settings tab: change one and the other follows. | 8 |
| **Range** | Greyed. Cycles always follows bounced light the whole way. | 0 m |
| **Indirect SSS** | Greyed. Bounced light always reaches subsurface materials in Cycles. | Indirect Affects SSS |
| **Indirect Volumetrics** | Light bouncing inside fog and smoke. Greyed for now: kept with the scene but not yet used by the render. | Off |

### Environment Importance Sampling

| Name | What it does | Default |
|---|---|---|
| **Enable** | Aims rays at the bright parts of the environment, such as the sun in an HDR image. Greyed for now: Cycles always does this today. | On |
| **Environment Samples** | Greyed. Cycles samples the environment once per pixel sample. | 256 |

### Irradiance Caching

The whole section is greyed. Cycles has no irradiance cache: it traces bounced light every sample, so there is nothing to cache or reuse.

### Caustics

| Name | What it does | Default |
|---|---|---|
| **Direct Caustics** | Lights focused by glass and liquids throw bright patterns on what they land on. Each light's **Affect Caustics** sets its share. | Off |
| **Total Photons**, **Local Photons**, **Walkthrough Mode** | Greyed. Cycles traces caustics without photons; raise **Maximum Quality** for cleaner caustics. | 100000, 32, Off |
| **Indirect Caustics** | Whether bounced light focused by mirrors and glass is traced, such as the sky seen through a glass. **None** is faster and cleaner, less real. | Refraction Only |

## Common tasks

### Lift the shadows a little
1. Set **Ambient Intensity** to a small value such as 0.05.
2. Pick an **Ambient Color** if the lift should be tinted.

### Render faster, with direct light only
1. Under **Indirect Illumination**, turn **Enable** off.

## Related
- [Image Processing: Bloom and Glare](image-processing.md)
- [Render passes](render-passes.md)
