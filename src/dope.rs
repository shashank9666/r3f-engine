use crate::{
    camera_track::CameraKey,
    rig::RotationKey,
    scene::Scene,
    stage::{KeyEasing, TransformKey, MAX_FRAME},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Track {
    Object(usize),
    Camera,
    Joint(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeyRef {
    pub track: Track,
    pub frame: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Object(TransformKey),
    Camera(CameraKey),
    Joint(RotationKey),
}

impl Key {
    pub fn easing(self) -> KeyEasing {
        match self {
            Self::Object(k) => k.easing,
            Self::Camera(k) => k.easing,
            Self::Joint(k) => k.easing,
        }
    }
    pub fn with_easing(mut self, easing: KeyEasing) -> Self {
        match &mut self {
            Self::Object(k) => k.easing = easing,
            Self::Camera(k) => k.easing = easing,
            Self::Joint(k) => k.easing = easing,
        }
        self
    }
    fn with_frame(mut self, frame: u32) -> Self {
        match &mut self {
            Self::Object(k) => k.frame = frame,
            Self::Camera(k) => k.frame = frame,
            Self::Joint(k) => k.frame = frame,
        }
        self
    }
}

#[derive(Clone, Copy)]
pub struct Drag {
    pub anchor: KeyRef,
    pub delta: i32,
}

pub struct Sheet {
    pub active: Option<Track>,
    pub selection: BTreeSet<KeyRef>,
    pub filter: String,
    pub start: u32,
    pub span: u32,
    pub preview_shot: bool,
    pub keyed_only: bool,
    pub drag: Option<Drag>,
    pub status: String,
}

impl Default for Sheet {
    fn default() -> Self {
        Self {
            active: None,
            selection: BTreeSet::new(),
            filter: String::new(),
            start: 0,
            span: 240,
            preview_shot: false,
            keyed_only: false,
            drag: None,
            status: String::new(),
        }
    }
}

pub fn get(scene: &Scene, key: KeyRef) -> Option<Key> {
    let f = key.frame;
    match key.track {
        Track::Object(i) => find(&scene.objects.get(i)?.keys, f, |k| k.frame).map(Key::Object),
        Track::Camera => find(&scene.camera_keys, f, |k| k.frame).map(Key::Camera),
        Track::Joint(i) => {
            find(&scene.rig.as_ref()?.joints.get(i)?.keys, f, |k| k.frame).map(Key::Joint)
        }
    }
}
fn find<K: Copy>(keys: &[K], f: u32, frame: impl Fn(&K) -> u32) -> Option<K> {
    keys.binary_search_by_key(&f, frame).ok().map(|i| keys[i])
}
pub fn frames(scene: &Scene, track: Track) -> Vec<u32> {
    match track {
        Track::Object(i) => scene
            .objects
            .get(i)
            .map_or_else(Vec::new, |o| o.keys.iter().map(|k| k.frame).collect()),
        Track::Camera => scene.camera_keys.iter().map(|k| k.frame).collect(),
        Track::Joint(i) => scene
            .rig
            .as_ref()
            .and_then(|rig| rig.joints.get(i))
            .map_or_else(Vec::new, |joint| {
                joint.keys.iter().map(|k| k.frame).collect()
            }),
    }
}
fn put_in<K>(keys: &mut Vec<K>, item: K, f: u32, frame: impl Fn(&K) -> u32) {
    match keys.binary_search_by_key(&f, frame) {
        Ok(i) => keys[i] = item,
        Err(i) => keys.insert(i, item),
    }
}
pub fn put(scene: &mut Scene, at: KeyRef, key: Key) -> bool {
    if at.frame > MAX_FRAME {
        return false;
    }
    match (at.track, key.with_frame(at.frame)) {
        (Track::Object(i), Key::Object(k)) => {
            let Some(object) = scene.objects.get_mut(i) else {
                return false;
            };
            put_in(&mut object.keys, k, at.frame, |v| v.frame);
        }
        (Track::Camera, Key::Camera(k)) => put_in(&mut scene.camera_keys, k, at.frame, |v| v.frame),
        (Track::Joint(i), Key::Joint(k)) => {
            let Some(joint) = scene.rig.as_mut().and_then(|r| r.joints.get_mut(i)) else {
                return false;
            };
            put_in(&mut joint.keys, k, at.frame, |v| v.frame);
        }
        _ => return false,
    }
    true
}
fn delete_from<K>(keys: &mut Vec<K>, f: u32, frame: impl Fn(&K) -> u32) {
    if let Ok(i) = keys.binary_search_by_key(&f, frame) {
        keys.remove(i);
    }
}
pub fn remove(scene: &mut Scene, at: KeyRef) {
    let f = at.frame;
    match at.track {
        Track::Object(i) => {
            if let Some(o) = scene.objects.get_mut(i) {
                delete_from(&mut o.keys, f, |k| k.frame);
            }
        }
        Track::Camera => delete_from(&mut scene.camera_keys, f, |k| k.frame),
        Track::Joint(i) => {
            if let Some(j) = scene.rig.as_mut().and_then(|r| r.joints.get_mut(i)) {
                delete_from(&mut j.keys, f, |k| k.frame);
            }
        }
    }
}

/// Atomic move; permits a group to cross its own source frames, but never replaces unrelated keys.
pub fn retime(
    scene: &mut Scene,
    selected: &BTreeSet<KeyRef>,
    delta: i32,
) -> Result<BTreeSet<KeyRef>, &'static str> {
    let mut destinations = BTreeMap::new();
    for &from in selected {
        let f = from
            .frame
            .checked_add_signed(delta)
            .filter(|f| *f <= MAX_FRAME)
            .ok_or("Move stays within the timeline.")?;
        let to = KeyRef { frame: f, ..from };
        let item = get(scene, from).ok_or("One of the selected keys no longer exists.")?;
        if !selected.contains(&to) && get(scene, to).is_some() {
            return Err("That move would overwrite an unselected key.");
        }
        destinations.insert(to, item);
    }
    for &from in selected {
        remove(scene, from);
    }
    for (&at, &key) in &destinations {
        put(scene, at, key);
    }
    Ok(destinations.into_keys().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_move_is_atomic_and_keeps_sort_order_values_and_easing() {
        let mut s = Scene::example();
        for n in [5, 10, 20] {
            s.objects[0].set_key(n);
        }
        s.objects[0].keys[0].easing = KeyEasing::EaseOut;
        let track = Track::Object(0);
        let a = |frame| KeyRef { track, frame };
        let selected = [a(5), a(10)].into_iter().collect();
        let updated = retime(&mut s, &selected, 5).unwrap();
        assert_eq!(frames(&s, track), [10, 15, 20]);
        assert_eq!(get(&s, a(10)).unwrap().easing(), KeyEasing::EaseOut);
        let before = s.clone();
        assert!(retime(&mut s, &updated, 5).is_err());
        assert_eq!(s, before);
        assert!(retime(&mut s, &updated, -100).is_err());
        assert_eq!(s, before);
    }

    #[test]
    fn camera_joint_and_object_keys_share_retiming_and_persist() {
        let mut s = Scene::example();
        s.rig = Some(crate::rig::Rig::practice());
        s.rig.as_mut().unwrap().joints[0].keys.clear();
        s.rig.as_mut().unwrap().joints[0].set_key(14);
        s.objects[0].set_key(14);
        crate::camera_track::set_camera_key(
            &mut s.camera_keys,
            14,
            crate::camera::Camera::default().saved(),
        );
        let selected = [Track::Joint(0), Track::Object(0), Track::Camera]
            .map(|track| KeyRef { track, frame: 14 })
            .into_iter()
            .collect();
        let moved = retime(&mut s, &selected, 11).unwrap();
        assert_eq!(moved.len(), 3);
        for at in moved {
            assert_eq!(at.frame, 25);
            assert!(get(&s, at).is_some());
        }
        assert_eq!(
            Scene::parse(&serde_json::to_string(&s).unwrap()).unwrap(),
            s
        );
    }
}
