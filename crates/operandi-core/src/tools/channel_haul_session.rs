//! The open Channel Haul tool (OmniHaul stage 1; CHL-185, CHL-213): while
//! it is on, a drag in a 3D view with a channel's assigned mouse button
//! and direction changes the channels `haul_assign::haul_targets` names.
//!
//! The tool is a task slot like the numeric sessions (`ToolSession::
//! channel_haul`, `ActiveTask::ChannelHaul`): at most one task is open,
//! starting another replaces it, and Q / Esc drop it (UIC-66).
//!
//! One drag is one transaction (UIC-53: one drag, one undo step):
//! - press: the drag keeps a copy of the scene and each channel's start;
//! - motion: the values are previewed straight into the scene, with no
//!   history at all (no checkpoint, so redo and Max Undo are untouched);
//! - release: the scene goes back to the copy and ONE
//!   `operandi.channel.setValues` line is handed to the caller to run, or
//!   nothing when every value ended where it started;
//! - cancel (Esc, focus loss, any command, a time change or a document
//!   switch arriving mid-drag): the scene goes back to the copy and
//!   history is as it was.
use crate::animation::ChannelKey;
use crate::haul::{Axis, Button, Pair, Tracker};
use crate::time_tick::Tick;
use crate::{Editor, Result, Scene};

/// A Channel Haul that is on, with the drag in progress if one is held.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChannelHaulSession {
    drag: Option<ChannelDrag>,
}

/// How far one pixel moves a channel: `per_px` in the channel's stored
/// units, rounded to whole numbers when `whole` (the Channels panel's
/// Value-column rates, `channels_list_values::drag_step`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HaulRate {
    pub per_px: f64,
    pub whole: bool,
}

/// One channel a held drag moves.
#[derive(Clone, Debug, PartialEq)]
pub struct HaulTarget {
    pub key: ChannelKey,
    pub axis: Axis,
    pub start: f64,
    pub rate: HaulRate,
}

/// A held Channel Haul drag.
#[derive(Clone, Debug, PartialEq)]
struct ChannelDrag {
    button: Button,
    tracker: Tracker,
    /// The scene at the press: cancel and release go back to it.
    start: Scene,
    targets: Vec<HaulTarget>,
    /// The tracker's distance at the last motion, so a speed change only
    /// affects motion from then on (no jump when Shift goes down).
    last: f32,
    /// Speed-scaled pixels moved so far along the locked axis.
    moved: f64,
}

impl ChannelDrag {
    /// Each target's value for the distance moved so far.
    fn values(&self) -> impl Iterator<Item = (&HaulTarget, f64)> + '_ {
        let axis = self.tracker.axis;
        self.targets.iter().map(move |t| {
            if Some(t.axis) != axis {
                return (t, t.start);
            }
            let v = t.start + self.moved * t.rate.per_px;
            (t, if t.rate.whole { v.round() } else { v })
        })
    }
}

impl ChannelHaulSession {
    /// True when no drag is held, so the scene holds only committed work
    /// (an auto-save backup may be taken, `Editor::backup_ready`).
    pub fn is_settled(&self) -> bool {
        self.drag.is_none()
    }

    /// The channels the held drag moves (for the overlay), if one is held.
    pub fn drag_targets(&self) -> Option<&[HaulTarget]> {
        self.drag.as_ref().map(|d| d.targets.as_slice())
    }

    /// The axis the held drag locked to, once the motion is clear.
    pub fn drag_axis(&self) -> Option<Axis> {
        self.drag.as_ref().and_then(|d| d.tracker.axis)
    }
}

/// The targets a press of `button` drags: the haul targets assigned to
/// it, minus the ones a single edit would refuse (locked, driven, locked
/// item, not a number), each with its start value and rate.
fn press_targets(
    e: &Editor,
    button: Button,
    rate: &dyn Fn(&Scene, &ChannelKey) -> HaulRate,
) -> Vec<HaulTarget> {
    let items = e.scene.selected_items();
    crate::haul_assign::haul_targets(&e.scene, &e.anim.selected_channels, &items)
        .into_iter()
        .filter(|(_, slot)| slot.button == button)
        .filter(|(key, _)| crate::anim::channel_set_values::refusal(&e.scene, key).is_none())
        .filter_map(|(key, slot)| {
            let start = crate::animation::read(&e.scene, &key)?;
            let rate = rate(&e.scene, &key);
            Some(HaulTarget {
                key,
                axis: slot.axis,
                start,
                rate,
            })
        })
        .collect()
}

/// The tracker's value pair: which directions this drag has channels on.
fn pair_for(targets: &[HaulTarget]) -> Pair {
    let has = |axis| {
        targets
            .iter()
            .any(|t| t.axis == axis)
            .then(|| "channel".to_string())
    };
    Pair {
        sideways: has(Axis::Sideways),
        up: has(Axis::Up),
    }
}

impl Editor {
    /// `Command::ArmChannelHaul`: turns Channel Haul on. Another open tool
    /// was already dropped by `tool_switch`; it needs no mesh and no
    /// selection, so it can't fail on an empty scene.
    pub(crate) fn arm_channel_haul(&mut self) -> Result<()> {
        if self.session.has_active_task() {
            return Err("Drop or Cancel the active tool before Channel Haul".into());
        }
        self.session.channel_haul = Some(ChannelHaulSession::default());
        Ok(())
    }

    /// A press of `button` at screen point `at` (y down) while Channel
    /// Haul is on. Starts a drag and answers true when the button drives
    /// at least one editable channel; false (nothing happens, UIC-78)
    /// otherwise, or when the tool is off or a drag is already held.
    pub fn channel_haul_press(
        &mut self,
        button: Button,
        at: [f32; 2],
        rate: &dyn Fn(&Scene, &ChannelKey) -> HaulRate,
    ) -> bool {
        if !self
            .session
            .channel_haul
            .as_ref()
            .is_some_and(|h| h.is_settled())
        {
            return false;
        }
        let targets = press_targets(self, button, rate);
        if targets.is_empty() {
            return false;
        }
        let drag = ChannelDrag {
            button,
            tracker: Tracker::new(at, &pair_for(&targets)),
            start: self.scene.clone(),
            targets,
            last: 0.,
            moved: 0.,
        };
        if let Some(h) = self.session.channel_haul.as_mut() {
            h.drag = Some(drag);
        }
        true
    }

    /// The button the held drag started with, if one is held.
    pub fn channel_haul_button(&self) -> Option<Button> {
        self.session
            .channel_haul
            .as_ref()
            .and_then(|h| h.drag.as_ref())
            .map(|d| d.button)
    }

    /// The pointer moved to `at` during a held drag; `speed` scales the
    /// motion from here on (UIC-53: Shift 10 times faster, Ctrl 10 times
    /// slower). Previews the new values with no undo step. Answers
    /// whether the scene changed.
    pub fn channel_haul_motion(&mut self, at: [f32; 2], speed: f64) -> bool {
        let Some(drag) = self
            .session
            .channel_haul
            .as_mut()
            .and_then(|h| h.drag.as_mut())
        else {
            return false;
        };
        let Some((_, distance)) = drag.tracker.update(at) else {
            return false;
        };
        drag.moved += f64::from(distance - drag.last) * speed;
        drag.last = distance;
        let values: Vec<(ChannelKey, f64)> =
            drag.values().map(|(t, v)| (t.key.clone(), v)).collect();
        let mut changed = false;
        for (key, v) in values {
            if crate::animation::read(&self.scene, &key) == Some(v) {
                continue;
            }
            // Checked when the drag started; a refusal now (a lock from a
            // script mid-drag) just leaves that channel where it is.
            changed |=
                crate::anim::channel_set_values::write_checked(&mut self.scene, &key, v).is_ok();
        }
        if changed {
            self.revision = self.revision.wrapping_add(1);
        }
        changed
    }

    /// Ends the held drag: the scene goes back to how it was at the press
    /// and the answer is the one command line that makes the drag's
    /// change (run it to record ONE undo step), or `None` when no value
    /// moved or no drag was held.
    pub fn channel_haul_release(&mut self) -> Option<String> {
        let drag = self.session.channel_haul.as_mut()?.drag.take()?;
        let pairs: Vec<(ChannelKey, f64)> = drag
            .values()
            .filter(|(t, v)| *v != t.start)
            .map(|(t, v)| (t.key.clone(), v))
            .collect();
        self.scene = drag.start;
        self.revision = self.revision.wrapping_add(1);
        let time: Tick = self.key_time();
        (!pairs.is_empty()).then(|| crate::anim::channel_set_values::line(&pairs, time))
    }

    /// Cancels a held drag (Esc, focus loss, or anything else arriving
    /// before its release): the scene goes back to how it was at the
    /// press; history was never touched. Does nothing with no drag held.
    pub fn cancel_channel_haul_drag(&mut self) {
        let Some(drag) = self
            .session
            .channel_haul
            .as_mut()
            .and_then(|h| h.drag.take())
        else {
            return;
        };
        self.scene = drag.start;
        self.revision = self.revision.wrapping_add(1);
    }
}
