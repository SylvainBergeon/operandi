//! Spiral as a Mesh Stack step (`curve.spiral.item`, Jason 2027-01-01): the
//! curve its settings make, rows that show the current ring, keys that stay
//! with their ring, and a wire from Strand Tubes above it.
use crate::mesh_stack_tools::{add, ok, with_base};
use glam::DVec3;
use operandi_core::animation::{self, ChannelKey};
use operandi_core::mesh_stack_editor::OpRef;
use operandi_core::meshop_spiral::{COLLIDES, SPIRAL_ID, changes_to, options_of};
use operandi_core::spiral::SpiralOptions;
use operandi_core::step_rings::ring_channel;
use operandi_core::*;
use serde_json::{Value, json};

fn values(e: &Editor, op: OpRef) -> Value {
    let item = e.scene.item(op.item).unwrap();
    let ops = &item.mesh_stack.as_ref().unwrap().ops;
    ops.iter().find(|o| o.id == op.op).unwrap().kind.values()
}
fn options(e: &Editor, op: OpRef) -> SpiralOptions {
    options_of(&values(e, op)).unwrap()
}
fn set(e: &mut Editor, op: OpRef, v: Value) -> Result<()> {
    let values = v.as_object().unwrap().clone();
    e.dispatch(Command::MeshOpSet { op, values })
}
fn started() -> (Editor, u64, OpRef) {
    let (mut e, item) = with_base(Mesh::default());
    let op = add(&mut e, item, SPIRAL_ID, json!({}));
    (e, item, op)
}

#[test]
fn a_new_step_is_an_upright_spring() {
    let (mut e, item, op) = started();
    let mesh = ok(&e, item);
    assert_eq!((mesh.faces.len(), mesh.vertices.len()), (1, 145));
    assert!(mesh.vertices[0].distance(DVec3::new(0.25, 0., 0.)) < 1e-9);
    assert!(mesh.vertices[144].distance(DVec3::new(0.25, 1., 0.)) < 1e-9);
    // The settings the tool gives are the ones that run.
    let mut o = SpiralOptions::between(DVec3::ONE, DVec3::new(2., 5., 1.));
    o.add_after(1, DVec3::new(4., 6., 1.)).unwrap();
    o.insert(0, 0.3).unwrap();
    o.clockwise = true;
    o.start_angle = 40.;
    o.rings[1].bias = -0.5;
    set(&mut e, op, Value::Object(changes_to(&o))).unwrap();
    let back = options(&e, op);
    assert!((back.start_angle - 40.).abs() < 1e-9);
    assert_eq!(back.rings, o.rings);
    assert_eq!(
        ok(&e, item).vertices,
        back.shape().unwrap().points().unwrap()
    );
    // One step back and forth.
    e.dispatch(Command::Undo).unwrap();
    assert_eq!(ok(&e, item).vertices, mesh.vertices);
    e.dispatch(Command::Redo).unwrap();
    assert_eq!(options(&e, op), back);
}

#[test]
fn rows_show_and_change_the_current_ring() {
    let (mut e, item, op) = started();
    let row = |e: &Editor, key: &str| values(e, op)[key].as_f64().unwrap();
    let before = ok(&e, item);
    // A ring added by count changes nothing and shares the turns.
    set(&mut e, op, json!({ "ringCount": 3 })).unwrap();
    for (p, q) in before.vertices.iter().zip(&ok(&e, item).vertices) {
        assert!(p.distance(*q) < 1e-9);
    }
    assert!((options(&e, op).all_turns() - 12.).abs() < 1e-9);
    set(
        &mut e,
        op,
        json!({ "ringCurrent": 2, "ringTurns": 2.5, "ringRadius": 2.0, "ringX": 0.5, "ringBias": 0.2 }),
    )
    .unwrap();
    let ring = options(&e, op).rings[1];
    assert_eq!(
        (ring.turns, ring.radius, ring.at.x, ring.bias),
        (2.5, 2., 0.5, 0.2)
    );
    set(&mut e, op, json!({ "ringCurrent": 1 })).unwrap();
    assert_eq!((row(&e, "ringRadius"), row(&e, "ringX")), (0.25, 0.));
    // Out of reach: the last one, whose Turns go nowhere.
    set(&mut e, op, json!({ "ringCurrent": 50 })).unwrap();
    assert_eq!(row(&e, "ringCurrent"), 3.);
    let item_ref = e.scene.item(item).unwrap();
    let kind = &item_ref.mesh_stack.as_ref().unwrap().ops[0].kind;
    let def = kind.def().unwrap();
    assert!(def.field_unavailable("ringTurns", &kind.values()).is_some());
    let before = values(&e, op);
    for bad in [
        json!({ "ringRadius": "wide" }),
        json!({ "direction": 2 }),
        json!({ "ringCount": 1 }),
        json!({ "ringCount": 1e12 }),
        json!({ "pointsPerTurn": 1 }),
        json!({ "ringCurrent": 1, "ringTurns": 1e15 }),
        json!({ "rings": [] }),
    ] {
        assert!(set(&mut e, op, bad.clone()).is_err(), "{bad}");
        assert_eq!(values(&e, op), before);
    }
}

#[test]
fn flat_on_and_off_gives_the_spring_back() {
    let (mut e, item, op) = started();
    let spring = ok(&e, item);
    set(&mut e, op, json!({ "flat": true })).unwrap();
    assert!(ok(&e, item).vertices.iter().all(|p| p.y.abs() < 1e-9));
    assert_eq!(options(&e, op).rings[0].radius, 0.);
    set(&mut e, op, json!({ "flat": true })).unwrap();
    set(&mut e, op, json!({ "flat": false })).unwrap();
    assert_eq!(ok(&e, item).vertices, spring.vertices);
}

#[test]
fn keys_stay_with_their_ring() {
    let (mut e, item, op) = started();
    set(&mut e, op, json!({ "ringCurrent": 2 })).unwrap();
    let name = ring_channel(SPIRAL_ID, &values(&e, op), "ringRadius");
    let key = ChannelKey::new(item, &format!("op{}.{name}", op.op));
    assert!(animation::keyable(&e.scene, item, &key.channel));
    let row = format!("op{}.ringRadius", op.op);
    assert!(!animation::keyable(&e.scene, item, &row));
    let names = animation::keyable_channels(&e.scene, item);
    assert!(names.contains(&key.channel) && !names.contains(&row));
    assert!(names.contains(&format!("op{}.easing", op.op)));
    // A ring in between moves it up one place; the channel is still its own.
    set(&mut e, op, json!({ "ringCount": 3, "ringCurrent": 3 })).unwrap();
    assert_eq!(ring_channel(SPIRAL_ID, &values(&e, op), "ringRadius"), name);
}

#[test]
fn it_saves_opens_and_makes_a_wire() {
    let (mut e, item, op) = started();
    set(&mut e, op, json!({ "ringCount": 3, "ringTurns": 3 })).unwrap();
    let curve = ok(&e, item);
    add(&mut e, item, "strand.tubes", json!({}));
    let wire = ok(&e, item);
    assert!(wire.vertices.len() > 3 * curve.vertices.len());
    let text = serde_json::to_string(&e.scene).unwrap();
    let scene: Scene = serde_json::from_str(&text).unwrap();
    let (was, now) = (e.scene.item(item).unwrap(), scene.item(item).unwrap());
    assert_eq!(was.mesh_stack, now.mesh_stack);
}

#[test]
fn coils_in_a_tight_bend_are_mentioned() {
    let (mut e, item, op) = started();
    let mut o = SpiralOptions::between(DVec3::ZERO, DVec3::X);
    o.add_after(1, DVec3::new(1., 1., 0.)).unwrap();
    o.rings[1].radius = 2.;
    set(&mut e, op, Value::Object(changes_to(&o))).unwrap();
    let now = e.mesh_stack.current(&e.scene, e.scene.item(item).unwrap());
    assert!(format!("{:?}", now.unwrap().statuses).contains(COLLIDES));
}
