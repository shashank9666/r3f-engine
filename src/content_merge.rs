use crate::{
    blueprint::Kind,
    scene::{Scene, LIMIT},
};
use std::collections::BTreeMap;

pub fn merge_actors(current: &Scene, source: Scene) -> Result<Scene, String> {
    if source.objects.is_empty() {
        return Err("The selected level has no actors to import.".into());
    }
    if current.objects.len() + source.objects.len() > LIMIT {
        return Err(format!(
            "Import would exceed the existing {LIMIT}-actor scene limit."
        ));
    }
    source.validate()?;
    let mut target = current.clone();
    let mut mapping = BTreeMap::new();
    let mut fracture_mapping = BTreeMap::new();
    for mut actor in source.objects.iter().cloned() {
        if let Some(old_id) = actor.blueprint {
            let new_id = if let Some(&id) = mapping.get(&old_id) {
                id
            } else {
                let class = source
                    .blueprints
                    .class(old_id)
                    .filter(|c| c.kind == Kind::Actor)
                    .ok_or("The source actor's Blueprint class is missing.")?;
                let mut name = class.name.clone();
                for n in 2_u32.. {
                    if !target
                        .blueprints
                        .classes
                        .iter()
                        .any(|c| c.name.to_lowercase() == name.to_lowercase())
                    {
                        break;
                    }
                    let suffix = format!(" ({n})");
                    name = class
                        .name
                        .chars()
                        .take(64 - suffix.len())
                        .collect::<String>()
                        + &suffix;
                }
                let id = target
                    .blueprints
                    .create(&name, class.kind, class.template.clone())?;
                target.blueprints.classes.last_mut().unwrap().graph = class.graph.clone();
                mapping.insert(old_id, id);
                id
            };
            actor.blueprint = Some(new_id);
        }
        if let Some(bond) = &mut actor.fracture_bond {
            bond.group = *fracture_mapping
                .entry(bond.group)
                .or_insert_with(|| target.next_fracture_group());
        }
        target.objects.push(actor);
    }
    target.validate()?;
    Ok(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Object, Shape};
    #[test]
    fn actor_import_remaps_blueprints_preserves_transforms_and_keeps_current_world() {
        let mut target = Scene::basic_template();
        let mut source = Scene::example();
        target
            .blueprints
            .create("Props", Kind::Actor, None)
            .unwrap();
        let old = source
            .blueprints
            .create("Props", Kind::Actor, None)
            .unwrap();
        let id = source.blueprints.classes[0].graph.add(
            crate::blueprint::Op::Print {
                text: "Imported graph".into(),
            },
            [180., 40.],
        );
        source.blueprints.classes[0].graph.connect(1, id).unwrap();
        let mut actor = Object::new(Shape::Sphere, 1, glam::vec3(3., 4., 5.));
        actor.blueprint = Some(old);
        source.objects = vec![actor.clone(), actor];
        let merged = merge_actors(&target, source).unwrap();
        let a = &merged.objects[target.objects.len()..];
        let new = a[0].blueprint.unwrap();
        assert_ne!(new, old);
        assert_eq!(a[1].blueprint, Some(new));
        assert_eq!(a[1].position, [3., 4., 5.]);
        assert_eq!(merged.blueprints.class(new).unwrap().name, "Props (2)");
        assert_eq!(merged.blueprints.class(new).unwrap().graph.links.len(), 1);
        assert_eq!(merged.landscape, target.landscape);
        assert_eq!(merged.blueprints.level, target.blueprints.level);
    }
    #[test]
    fn importing_bonded_chunks_does_not_weld_them_to_unrelated_target_chunks() {
        use crate::{fracture_mesh::Bond, mesh_ops::fracture_box};
        let mut level = Scene::example();
        let src = Object::new(Shape::Box, 1, glam::Vec3::Y * 4.);
        level.objects = fracture_box(&src, [2, 1, 1]).unwrap();
        for piece in &mut level.objects {
            piece.fracture_bond = Some(Bond { group: 1, break_impulse: 3. });
        }
        let merged = merge_actors(&level, level.clone()).unwrap();
        let ids: Vec<_> = merged.objects.iter().map(|o| o.fracture_bond.unwrap().group).collect();
        assert_eq!(ids, [1, 1, 2, 2]);
        assert_eq!(Scene::parse(&serde_json::to_string(&merged).unwrap()).unwrap(), merged);

        let mut invalid = level;
        invalid.objects[1].fracture_bond.as_mut().unwrap().break_impulse = 4.;
        assert!(invalid.validate().is_err());
    }

}
