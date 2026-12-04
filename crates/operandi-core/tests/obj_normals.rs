//! #540: an OBJ file's normals (`vn`) come in as each mesh's Vertex Normal
//! map, which shading uses in place of the normals worked out from the
//! shape. Import Normals (on by default) turns it off.
//!
//! Acceptance criteria:
//! 1. `f v/vt/vn` and `f v//vn` corners get the file's normals, unit
//!    length, in a map named "Vertex Normal" that shading reads.
//! 2. A polygon whose corners don't all name a normal has no normals; the
//!    file's others still come in.
//! 3. A file without `vn` gets no normal map (as before).
//! 4. Import Normals off: no normal map, whatever the file has.
//! 5. A Z-up scene turns the normals with the points.
//! 6. A normal index past the file's normals is refused with its line.
use glam::DVec3;
use operandi_core::interchange::{self, IoOptions};
use operandi_core::shading::{SmoothingSettings, mesh_corner_normals};
use operandi_core::vertex_normals::DEFAULT_MAP;
use operandi_core::*;

/// `text` imported as an OBJ file with `options`; its first mesh.
fn import(name: &str, text: &str, options: IoOptions) -> Result<Mesh> {
    let dir = std::env::temp_dir().join(format!("operandi-obj-normals-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    interchange::set_io_options(options);
    let imported = interchange::import(&path);
    interchange::set_io_options(IoOptions::default());
    let scene = imported?.scene;
    let item = scene.items.iter().find(|i| !i.mesh.faces.is_empty());
    Ok((*item.expect("a mesh").mesh).clone())
}

/// A flat quad in the XY plane whose corners lean their normals outward,
/// and a triangle with no normals.
const LEANING: &str = "v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nv 2 0 0\n\
    vt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\n\
    vn -1 -1 2\nvn 1 -1 2\nvn 0 0 5\nvn -1 1 2\n\
    f 1/1/1 2/2/2 3/3/3 4/4/4\nf 2//2 5//3 3//3\nf 2 5 3\n";

fn corners(mesh: &Mesh, f: usize) -> Vec<Option<DVec3>> {
    mesh.attributes.corner_normals[DEFAULT_MAP][f].clone()
}

fn close(a: DVec3, b: DVec3) -> bool {
    a.distance(b) < 1e-9
}

#[test]
fn obj_normals_become_the_vertex_normal_map_shading_reads() {
    let mesh = import("leaning.obj", LEANING, IoOptions::default()).unwrap();
    assert_eq!(mesh.attributes.normal_map_order, [DEFAULT_MAP]);
    let quad = corners(&mesh, 0);
    let expected = [(-1., -1., 2.), (1., -1., 2.), (0., 0., 1.), (-1., 1., 2.)]
        .map(|(x, y, z)| DVec3::new(x, y, z).normalize());
    for (got, want) in quad.iter().zip(expected) {
        assert!(close(got.unwrap(), want), "{got:?} vs {want}");
    }
    // `v//vn` corners too.
    assert!(corners(&mesh, 1).iter().all(Option::is_some));
    // Shading takes the file's normals, not the flat quad's +Z.
    let shaded = mesh_corner_normals(&mesh, &SmoothingSettings::default());
    assert!(close(shaded[0][0], expected[0]));
}

#[test]
fn a_polygon_without_normals_is_left_to_shading() {
    let mesh = import("partial.obj", LEANING, IoOptions::default()).unwrap();
    assert!(corners(&mesh, 2).iter().all(Option::is_none));
    let shaded = mesh_corner_normals(&mesh, &SmoothingSettings::default());
    assert!(close(shaded[2][0], DVec3::Z), "{:?}", shaded[2][0]);
}

#[test]
fn a_file_without_normals_gets_no_normal_map() {
    let text = "v 0 0 0\nv 1 0 0\nv 1 1 0\nf 1 2 3\n";
    let mesh = import("plain.obj", text, IoOptions::default()).unwrap();
    assert!(mesh.attributes.corner_normals.is_empty());
    assert!(mesh.attributes.normal_map_order.is_empty());
}

#[test]
fn import_normals_off_leaves_them_out() {
    let options = IoOptions {
        obj_import_normals: false,
        ..Default::default()
    };
    let mesh = import("off.obj", LEANING, options).unwrap();
    assert!(mesh.attributes.corner_normals.is_empty());
}

#[test]
fn a_z_up_scene_turns_the_normals_with_the_points() {
    let text = "v 0 0 0\nv 1 0 0\nv 1 0 -1\nvn 0 1 0\nf 1//1 2//1 3//1\n";
    let options = IoOptions {
        up_axis: 2,
        ..Default::default()
    };
    let mesh = import("zup.obj", text, options).unwrap();
    // The file's up (Y) is the scene's up (Z).
    assert!(
        corners(&mesh, 0)
            .iter()
            .all(|n| close(n.unwrap(), DVec3::Z))
    );
}

#[test]
fn a_normal_index_past_the_file_s_normals_is_refused() {
    let text = "v 0 0 0\nv 1 0 0\nv 1 1 0\nvn 0 0 1\nf 1//1 2//1 3//2\n";
    let err = import("bad.obj", text, IoOptions::default()).unwrap_err();
    assert!(
        err.contains("line 5") && err.contains("out of range"),
        "{err}"
    );
}
