<!-- help-ids: Render Item: Settings Tab ; template: panel ; since: 0.1.0 -->
# Render item: Settings tab

The **Settings** tab of the Render item sets how clean the final picture is and how far light bounces.

Click **Render** at the top of the Shader Tree, then click **Settings** in the Properties panel.

## Parts of the tab

### Sampling

| Name | What it does | Default |
|---|---|---|
| **Maximum Quality** | The most samples each pixel gets. Low is fast and noisy, high is clean and slow. | 64 |
| **Noise Threshold** | A pixel stops sampling once its noise is below this. Higher is faster and noisier; 0 % samples every pixel to **Maximum Quality**. | 10 % |
| **Antialiasing Filter** | How each pixel blends its samples. **Gaussian** is soft and smooth, **Box** the sharpest and most jagged, **Blackman-Harris** in between. Picking one sets the width it starts with. | Gaussian |
| **Filter Width** | How far, in pixels, each sample spreads. Wider is softer. | 1.5 px |

### Ray Depth

| Name | What it does | Default |
|---|---|---|
| **Diffuse Depth** | The most times light bounces off matte surfaces. 0 is direct light only. Also shown as **Bounces** on the Global Illumination tab. | 8 |
| **Reflection Depth** | The most mirror and glossy bounces. | 4 |
| **Refraction Depth** | The most bounces through glass and liquids. Too low turns stacked glass black. | 8 |

### More

| Name | What it does | Default |
|---|---|---|
| **Maximum Radiance** | Bounced light brighter than this is clamped, to stop fireflies. 0 is off. | 10 |

With a kit's renderer chosen, the rows only Cycles reads are greyed.

## Related
- [Render item: Global Illumination tab](global-illumination.md)
