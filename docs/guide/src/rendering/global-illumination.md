<!-- help-ids: Render Item: Global Illumination Tab ; template: panel ; since: 0.1.0 -->
# Render item: Global Illumination tab

The **Global Illumination** tab of the Render item sets how light spreads around the scene after it first lands: an even ambient light, light bouncing off surfaces, and caustics (bright patterns focused by glass).

Click **Render** at the top of the Shader Tree, then click **Global Illumination** in the Properties panel.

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
| **Bounces** | The most times light bounces off matte surfaces. This is the same setting as **Diffuse Depth** on the Settings tab: change one and the other follows. Greyed while **Enable** is off. | 8 |

### Caustics

| Name | What it does | Default |
|---|---|---|
| **Direct Caustics** | Lights focused by glass and liquids throw bright patterns on what they land on. Each light's **Affect Caustics** sets its share. Raise **Maximum Quality** for cleaner caustics. | Off |
| **Indirect Caustics** | Whether bounced light focused by mirrors and glass is traced, such as the sky seen through a glass. **None** is faster and cleaner, less real. | Refraction Only |

Imported scene files can hold settings for an older kind of renderer (an irradiance cache, photon counts). Cycles traces every bounce itself, so those settings are skipped and listed in the import report.

## Common tasks

### Lift the shadows a little
1. Set **Ambient Intensity** to a small value such as 0.05.
2. Pick an **Ambient Color** if the lift should be tinted.

### Render faster, with direct light only
1. Under **Indirect Illumination**, turn **Enable** off.

## Related
- [Image Processing: Bloom and Glare](image-processing.md)
- [Render passes](render-passes.md)
