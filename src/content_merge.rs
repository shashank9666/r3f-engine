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
}
