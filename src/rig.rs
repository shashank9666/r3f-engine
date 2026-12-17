//! Scene-owned rigid-part practice rig. Joint animation is evaluated in local
//! space; offsets are not scaled by the visual primitive dimensions.
use crate::stage::{orientation, KeyEasing, MAX_FRAME};
use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_JOINTS: usize = 64;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rig {
    pub name: String,
    pub position: [f32; 3],
    pub joints: Vec<RigJoint>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RigJoint {
    pub name: String,
    pub parent: Option<usize>,
    pub offset: [f32; 3],
    pub rotation: [f32; 3],
    pub part_center: [f32; 3],
    pub size: [f32; 3],
    pub color: [u8; 3],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<RotationKey>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RotationKey {
    pub frame: u32,
    pub rotation: [f32; 3],
    #[serde(default, skip_serializing_if = "linear")]
    pub easing: KeyEasing,
}

fn linear(easing: &KeyEasing) -> bool {
    *easing == KeyEasing::Linear
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JointPose {
    pub position: Vec3,
    pub orientation: Quat,
    pub model: Mat4,
    pub color: [u8; 3],
}

impl RigJoint {
    /// Add or replace one key from the authored local pose. Overwriting a key
    /// deliberately preserves the easing already chosen for its outgoing span.
    pub fn set_key(&mut self, frame: u32) {
        if frame > MAX_FRAME {
            return;
        }
        match self.keys.binary_search_by_key(&frame, |key| key.frame) {
            Ok(index) => self.keys[index].rotation = self.rotation,
            Err(index) => self.keys.insert(
                index,
                RotationKey {
                    frame,
                    rotation: self.rotation,
                    easing: KeyEasing::Linear,
                },
            ),
        }
    }

    pub fn orientation_at(&self, preview_frame: Option<f32>) -> Quat {
        let Some(frame) = preview_frame.filter(|frame| frame.is_finite()) else {
            return orientation(self.rotation);
        };
        let Some(first) = self.keys.first() else {
            return orientation(self.rotation);
        };
        let last = self.keys.last().unwrap();
        if frame <= first.frame as f32 {
            return orientation(first.rotation);
        }
        if frame >= last.frame as f32 {
            return orientation(last.rotation);
        }
        let right = self
            .keys
            .partition_point(|key| (key.frame as f32) < frame)
            .clamp(1, self.keys.len() - 1);
        let (left, right) = (self.keys[right - 1], self.keys[right]);
        let span = right.frame.saturating_sub(left.frame).max(1) as f32;
        let t = left
            .easing
            .factor(((frame - left.frame as f32) / span).clamp(0., 1.));
        if t <= 0. {
            orientation(left.rotation)
        } else if t >= 1. {
            orientation(right.rotation)
        } else {
            orientation(left.rotation).slerp(orientation(right.rotation), t)
        }
    }
}

fn within(value: [f32; 3], min: f32, max: f32) -> bool {
    value.iter().all(|coord| (min..=max).contains(coord))
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= 64 && name.chars().all(|ch| !ch.is_control())
}

impl Rig {
    /// A deliberately simple, fully editable humanoid study. The pose is
    /// articulated rigid boxes, not a skin or an import format.
    pub fn practice() -> Self {
        let mut joints = Vec::new();
        let mut joint = |name: &str, parent, offset, rotation, part_center, size, color| {
            let index = joints.len();
            joints.push(RigJoint {
                name: name.into(),
                parent,
                offset,
                rotation,
                part_center,
                size,
                color,
                keys: Vec::new(),
            });
            index
        };
        let metal = [140, 161, 187];
        let suit = [53, 109, 168];
        let light = [105, 186, 241];
        let accent = [247, 180, 97];
        let hips = joint(
            "Hips",
            None,
            [0., 1.65, 0.],
            [0.; 3],
            [0., 0., 0.],
            [0.85, 0.42, 0.47],
            suit,
        );
        let chest = joint(
            "Chest",
            Some(hips),
            [0., 0.23, 0.],
            [0.; 3],
            [0., 0.42, 0.],
            [1.10, 0.87, 0.53],
            light,
        );
        joint(
            "Head",
            Some(chest),
            [0., 0.88, 0.],
            [0.; 3],
            [0., 0.34, 0.035],
            [0.55, 0.59, 0.49],
            accent,
        );

        for (side, sign) in [("L", 1.0), ("R", -1.0)] {
            let arm = joint(
                &format!("Upper Arm.{side}"),
                Some(chest),
                [sign * 0.68, 0.69, 0.],
                [0., 0., sign * 11.],
                [0., -0.32, 0.],
                [0.32, 0.66, 0.34],
                suit,
            );
            let forearm = joint(
                &format!("Forearm.{side}"),
                Some(arm),
                [0., -0.67, 0.],
                [0.; 3],
                [0., -0.28, 0.],
                [0.30, 0.54, 0.30],
                light,
            );
            joint(
                &format!("Hand.{side}"),
                Some(forearm),
                [0., -0.57, 0.],
                [0.; 3],
                [0., -0.10, 0.04],
                [0.25, 0.24, 0.30],
                metal,
            );
            let thigh = joint(
                &format!("Thigh.{side}"),
                Some(hips),
                [sign * 0.28, -0.17, 0.],
                [0.; 3],
                [0., -0.34, 0.],
                [0.38, 0.68, 0.40],
                suit,
            );
            let shin = joint(
                &format!("Shin.{side}"),
                Some(thigh),
                [0., -0.69, 0.],
                [0.; 3],
                [0., -0.31, 0.],
                [0.32, 0.62, 0.33],
                light,
            );
            joint(
                &format!("Foot.{side}"),
                Some(shin),
                [0., -0.62, 0.],
                [0.; 3],
                [0., -0.085, 0.075],
                [0.36, 0.17, 0.57],
                metal,
            );
        }
        Self {
            name: "Practice Rig".into(),
            position: [0.; 3],
            joints,
        }
    }

    /// Require parent-first order, one root and distinct, useful row names.
    /// This excludes cycles and invalid child references before drawing.
    pub fn valid(&self) -> bool {
        if !valid_name(&self.name)
            || !within(self.position, -1000., 1000.)
            || self.joints.is_empty()
            || self.joints.len() > MAX_JOINTS
        {
            return false;
        }
        let mut names = HashSet::with_capacity(self.joints.len());
        self.joints.iter().enumerate().all(|(index, joint)| {
            let parent_valid = match joint.parent {
                None => index == 0,
                Some(parent) => parent < index,
            };
            parent_valid
                && valid_name(&joint.name)
                && names.insert(joint.name.as_str())
                && within(joint.offset, -100., 100.)
                && within(joint.rotation, -360., 360.)
                && within(joint.part_center, -100., 100.)
                && within(joint.size, 0.05, 100.)
                && joint
                    .keys
                    .windows(2)
                    .all(|keys| keys[0].frame < keys[1].frame)
                && joint
                    .keys
                    .iter()
                    .all(|key| key.frame <= MAX_FRAME && within(key.rotation, -360., 360.))
        })
    }

    pub fn last_frame(&self) -> u32 {
        self.joints
            .iter()
            .flat_map(|joint| joint.keys.last())
            .map(|key| key.frame)
            .max()
            .unwrap_or_default()
    }

    pub fn evaluate(&self, preview_frame: Option<f32>) -> Vec<JointPose> {
        let mut result: Vec<JointPose> = Vec::with_capacity(self.joints.len());
        let origin = Vec3::from(self.position);
        for joint in &self.joints {
            let local_rotation = joint.orientation_at(preview_frame);
            let offset = Vec3::from(joint.offset);
            let (position, orientation) = match joint.parent.and_then(|parent| result.get(parent)) {
                Some(parent) => (
                    parent.position + parent.orientation * offset,
                    (parent.orientation * local_rotation).normalize(),
                ),
                None => (origin + offset, local_rotation),
            };
            let center = position + orientation * Vec3::from(joint.part_center);
            result.push(JointPose {
                position,
                orientation,
                model: Mat4::from_scale_rotation_translation(
                    joint.size.into(),
                    orientation,
                    center,
                ),
                color: joint.color,
            });
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(rig: &Rig, name: &str) -> usize {
        rig.joints
            .iter()
            .position(|joint| joint.name == name)
            .unwrap()
    }

    #[test]
    fn f_k_carries_the_full_chain_without_scaling_joint_offsets() {
        let mut rig = Rig::practice();
        let hips = index(&rig, "Hips");
        let arm = index(&rig, "Upper Arm.L");
        let hand = index(&rig, "Hand.L");
        let other_hand = index(&rig, "Hand.R");
        let authored = rig.evaluate(None);
        rig.joints[arm].size = [10.; 3];
        assert_eq!(authored[hand].position, rig.evaluate(None)[hand].position);

        rig.joints[arm].rotation = [0., 0., 140.];
        let raised = rig.evaluate(None);
        assert!(raised[hand].position.y > authored[hand].position.y + 0.8);
        assert_eq!(raised[other_hand].position, authored[other_hand].position);

        rig.joints[hips].rotation = [0., 90., 0.];
        let turned = rig.evaluate(None);
        let relative = raised[hand].position - raised[hips].position;
        let expected =
            turned[hips].position + Quat::from_rotation_y(90_f32.to_radians()) * relative;
        assert!(turned[hand].position.abs_diff_eq(expected, 1e-5));
    }

    #[test]
    fn tracks_reopen_hold_the_full_chain_and_follow_outgoing_easing() {
        let mut rig = Rig::practice();
        let arm = index(&rig, "Upper Arm.L");
        let hand = index(&rig, "Hand.L");
        rig.joints[arm].rotation = [0., 0., 0.];
        rig.joints[arm].set_key(0);
        rig.joints[arm].keys[0].easing = KeyEasing::Hold;
        rig.joints[arm].set_key(0);
        assert_eq!(rig.joints[arm].keys[0].easing, KeyEasing::Hold);
        rig.joints[arm].rotation = [0., 0., 120.];
        rig.joints[arm].set_key(24);
        assert_eq!(rig.last_frame(), 24);

        let document = serde_json::to_string(&rig).unwrap();
        let mut reopened: Rig = serde_json::from_str(&document).unwrap();
        assert!(reopened.valid());
        assert_eq!(rig, reopened);
        assert_eq!(rig.evaluate(Some(12.)), reopened.evaluate(Some(12.)));
        assert_eq!(reopened.evaluate(Some(0.)), reopened.evaluate(Some(23.9)));
        assert!(!reopened.evaluate(Some(24.))[hand]
            .position
            .abs_diff_eq(reopened.evaluate(Some(12.))[hand].position, 1e-5));

        let linear_midpoint = {
            let rig = &mut reopened;
            rig.joints[arm].keys[0].easing = KeyEasing::Linear;
            rig.evaluate(Some(12.))[hand].position
        };
        reopened.joints[arm].keys[0].easing = KeyEasing::EaseIn;
        assert!(!reopened.evaluate(Some(12.))[hand]
            .position
            .abs_diff_eq(linear_midpoint, 1e-3));
    }

    #[test]
    fn rejects_bad_hierarchy_names_extents_and_tracks() {
        let rig = Rig::practice();
        assert!(rig.valid());
        let arm = index(&rig, "Upper Arm.L");

        let mut broken = rig.clone();
        broken.joints[arm].parent = Some(arm);
        assert!(!broken.valid());
        broken.joints[arm].parent = None;
        assert!(!broken.valid());
        broken = rig.clone();
        broken.joints[arm].name = broken.joints[0].name.clone();
        assert!(!broken.valid());
        broken = rig.clone();
        broken.joints[arm].size[0] = f32::NAN;
        assert!(!broken.valid());
        broken = rig.clone();
        broken.joints[arm].set_key(8);
        broken.joints[arm].set_key(12);
        broken.joints[arm].keys[1].frame = 8;
        assert!(!broken.valid());
        broken.joints[arm].keys[1].frame = MAX_FRAME + 1;
        assert!(!broken.valid());
    }
}
