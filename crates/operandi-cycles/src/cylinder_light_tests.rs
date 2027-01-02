//! How strongly glowing tubes light a surface (#3247): a tube seen from
//! the side gives the light of a flat strip 2 × radius wide, which is what
//! its outside alone sends.
#![cfg(feature = "cycles")]
use super::*;
use operandi_core::camera_light::LightSettings;
use operandi_core::mesh::Mesh;
use operandi_core::scene::Transform;

const RADIUS: f64 = 0.1;
const LENGTH: f64 = 0.5;
/// Metres from the floor's surface to the light.
const HEIGHT: f64 = 3.0;

/// The middle of a grey floor (facing +Z at z = 0.5) lit only by `light`,
/// lying across it and hidden from the camera.
fn floor_under(mut light: LightSettings, mut place: Transform) -> f64 {
    let mut scene = Scene::default();
    scene.new_mesh().unwrap();
    scene.items.last_mut().unwrap().mesh =
        Mesh::box_mesh(DVec3::ZERO, DVec3::new(4.0, 4.0, 1.0), 1)
            .unwrap()
            .into();
    light.intensity = 5.0;
    light.color = [1.0; 3];
    place.translation = DVec3::new(0.0, 0.0, 0.5 + HEIGHT);
    scene.add_light(light, place).unwrap();
    let eye = DVec3::new(0.0, 0.0, 9.0);
    let mut settings = Settings::studio(
        8,
        8,
        View::perspective(eye, DVec3::X, DVec3::Y, -DVec3::Z, 0.02),
    )
    .with_scene_lights(&scene);
    settings.world[0].intensity = 0.0;
    settings.base_color = [0.5; 3];
    settings.roughness = 1.0;
    settings.samples = 256;
    settings.gpu = false;
    settings.denoise = false;
    let img = render(&scene_meshes(&scene).unwrap(), &settings).unwrap();
    img.rgba.chunks(4).map(|p| f64::from(p[1])).sum::<f64>() / 64.0
}

fn tube() -> f64 {
    let mut light = LightSettings::new(LightKind::Cylinder);
    light.radius = RADIUS;
    light.length = LENGTH;
    let lying = Transform {
        rotation: DVec3::new(0.0, std::f64::consts::FRAC_PI_2, 0.0),
        ..Default::default()
    };
    floor_under(light, lying)
}

/// An area light covering what the tube covers seen from the floor.
fn strip() -> f64 {
    let mut light = LightSettings::new(LightKind::Area);
    light.width = LENGTH;
    light.height = 2.0 * RADIUS;
    floor_under(light, Transform::default())
}

#[test]
fn a_cylinder_light_lights_like_a_strip_of_its_width() {
    let (tube, strip) = (tube(), strip());
    assert!(strip > 0.0);
    assert!(
        (tube / strip - 1.0).abs() < 0.05,
        "tube {tube}, strip {strip}"
    );
}

/// A negative scale turns the tube's surface over; its outside is still
/// the side that glows.
#[test]
fn a_mirrored_tube_keeps_its_outside_out() {
    for scale in [DVec3::ONE, DVec3::new(-1.0, 1.0, 1.0), -DVec3::ONE] {
        let world = DMat4::from_scale(scale);
        let (positions, triangles) = cylinder_tube(world, RADIUS, LENGTH);
        for t in triangles {
            let [a, b, c] = t.map(|i| DVec3::from(positions[i as usize].map(f64::from)));
            let centre = (a + b + c) / 3.0;
            let out = DVec3::new(centre.x, centre.y, 0.0);
            assert!((b - a).cross(c - a).dot(out) > 0.0, "scale {scale}");
        }
    }
}
