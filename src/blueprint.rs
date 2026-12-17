use crate::scene::Object;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Actor,
    GameMode,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum Op {
    BeginPlay,
    Tick,
    BeginOverlap,
    EndOverlap,
    Print { text: String },
    SetGravity { y: f32 },
    Impulse { xyz: [f32; 3] },
}
impl Op {
    pub fn label(&self) -> &'static str {
        match self {
            Self::BeginPlay => "Event Begin Play",
            Self::Tick => "Event Tick",
            Self::BeginOverlap => "Event Begin Overlap",
            Self::EndOverlap => "Event End Overlap",
            Self::Print { .. } => "Print to Output Log",
            Self::SetGravity { .. } => "Set World Gravity",
            Self::Impulse { .. } => "Apply Impulse (Self)",
        }
    }
    pub fn event(&self) -> bool {
        matches!(
            self,
            Self::BeginPlay | Self::Tick | Self::BeginOverlap | Self::EndOverlap
        )
    }
    pub fn actor_only(&self) -> bool {
        matches!(
            self,
            Self::Impulse { .. } | Self::BeginOverlap | Self::EndOverlap
        )
    }
    pub fn protected_event(&self) -> bool {
        matches!(self, Self::BeginPlay | Self::Tick)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: u32,
    pub at: [f32; 2],
    pub op: Op,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub from: u32,
    pub to: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
}
impl Default for Graph {
    fn default() -> Self {
        Self {
            nodes: vec![
                Node {
                    id: 1,
                    at: [32., 50.],
                    op: Op::BeginPlay,
                },
                Node {
                    id: 2,
                    at: [32., 190.],
                    op: Op::Tick,
                },
            ],
            links: vec![],
        }
    }
}

impl Graph {
    pub fn add(&mut self, op: Op, at: [f32; 2]) -> u32 {
        let id = (1..)
            .find(|id| self.nodes.iter().all(|n| n.id != *id))
            .unwrap();
        self.nodes.push(Node { id, at, op });
        id
    }
    pub fn remove(&mut self, id: u32) {
        self.nodes.retain(|n| n.id != id || n.op.protected_event());
        if self.nodes.iter().all(|n| n.id != id) {
            self.links.retain(|l| l.from != id && l.to != id);
        }
    }
    pub fn connect(&mut self, from: u32, to: u32) -> Result<(), String> {
        let mut next = self.clone();
        next.links.retain(|l| l.from != from && l.to != to);
        next.links.push(Link { from, to });
        next.validate()?;
        self.links = next.links;
        Ok(())
    }
    fn validate(&self) -> Result<(), String> {
        let mut ids = HashSet::new();
        let mut begin = 0;
        let mut tick = 0;
        let (mut overlap_begin, mut overlap_end) = (0, 0);
        for n in &self.nodes {
            if n.id == 0
                || !ids.insert(n.id)
                || n.at.iter().any(|x| !(-10000. ..=10000.).contains(x))
            {
                return Err("Invalid graph node ID or position".into());
            }
            match &n.op {
                Op::BeginPlay => begin += 1,
                Op::Tick => tick += 1,
                Op::BeginOverlap => overlap_begin += 1,
                Op::EndOverlap => overlap_end += 1,
                Op::Print { text }
                    if text.chars().count() > 160 || text.chars().any(char::is_control) =>
                {
                    return Err("Print messages must be at most 160 characters, on one line".into())
                }
                Op::SetGravity { y } if !(-50. ..=50.).contains(y) => {
                    return Err("Gravity must be between -50 and 50 m/s²".into())
                }
                Op::Impulse { xyz } if xyz.iter().any(|v| !(-1000. ..=1000.).contains(v)) => {
                    return Err("Impulse components must be between -1000 and 1000".into())
                }
                _ => {}
            }
        }
        if begin != 1 || tick != 1 {
            return Err("Graphs need one Begin Play and one Tick event".into());
        }
        if overlap_begin > 1 || overlap_end > 1 {
            return Err("Graphs can have one event of each overlap kind".into());
        }
        let mut outgoing = HashMap::new();
        let mut incoming = HashSet::new();
        for l in &self.links {
            if !ids.contains(&l.from)
                || outgoing.insert(l.from, l.to).is_some()
                || !incoming.insert(l.to)
                || !self.nodes.iter().any(|n| n.id == l.to && !n.op.event())
            {
                return Err("Exec links need valid pins; events have no input".into());
            }
        }
        let mut checked = HashSet::new();
        for start in &self.nodes {
            let mut next = start.id;
            let mut visited = HashSet::new();
            while let Some(&target) = outgoing.get(&next) {
                if checked.contains(&next) {
                    break;
                }
                if !visited.insert(next) {
                    return Err("Exec links cannot form a loop".into());
                }
                next = target;
            }
            checked.extend(visited);
        }
        Ok(())
    }
    fn event_ops(&self, event: &Op) -> Vec<Op> {
        let Some(node) = self.nodes.iter().find(|n| &n.op == event) else {
            return Vec::new();
        };
        let mut next = node.id;
        let mut ops = Vec::new();
        while let Some(l) = self.links.iter().find(|l| l.from == next) {
            next = l.to;
            ops.push(self.nodes.iter().find(|n| n.id == next).unwrap().op.clone());
        }
        ops
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Class {
    pub id: u32,
    pub name: String,
    pub kind: Kind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<Object>,
    pub graph: Graph,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Library {
    pub classes: Vec<Class>,
    pub level: Graph,
    pub project_mode: Option<u32>,
    pub world_mode: Option<u32>,
}
impl Library {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }
    pub fn class(&self, id: u32) -> Option<&Class> {
        self.classes.iter().find(|c| c.id == id)
    }
    pub fn create(
        &mut self,
        name: &str,
        kind: Kind,
        mut template: Option<Object>,
    ) -> Result<u32, String> {
        let name = name.trim();
        if !valid_name(name)
            || self
                .classes
                .iter()
                .any(|c| c.name.to_lowercase() == name.to_lowercase())
        {
            return Err("Enter a unique class name (1–64 characters)".into());
        }
        if template.as_ref().is_some_and(|o| o.volume.is_some()) {
            return Err("A volume cannot become a Blueprint class.".into());
        }
        if let Some(o) = &mut template {
            o.blueprint = None;
            o.keys.clear();
            o.animate_in_physics = false;
        }
        let id = (1..).find(|id| self.class(*id).is_none()).unwrap();
        self.classes.push(Class {
            id,
            name: name.into(),
            kind,
            template,
            graph: Graph::default(),
        });
        Ok(id)
    }
    pub fn validate(&self, objects: &[Object]) -> Result<(), String> {
        self.level.validate()?;
        if self.level.nodes.iter().any(|n| n.op.actor_only()) {
            return Err("The Level Blueprint has no Self actor".into());
        }
        let mut ids = HashSet::new();
        let mut names = HashSet::new();
        for c in &self.classes {
            if c.id == 0
                || !ids.insert(c.id)
                || !valid_name(&c.name)
                || !names.insert(c.name.to_lowercase())
            {
                return Err("Invalid or duplicate Blueprint class".into());
            }
            if c.template.as_ref().is_some_and(|o| {
                o.blueprint.is_some()
                    || !o.keys.is_empty()
                    || o.animate_in_physics
                    || !crate::stage::transform_valid(
                        o.position,
                        o.rotation,
                        o.size,
                        o.shape == crate::scene::Shape::Sphere,
                    )
                    || !(0. ..=1.).contains(&o.friction)
                    || !(0. ..=1.).contains(&o.restitution)
                    || !valid_name(&o.name)
            }) || (c.kind == Kind::GameMode && c.template.is_some())
            {
                return Err(format!("Invalid actor template for {}", c.name));
            }
            if let Some(template) = &c.template {
                if template.volume.is_some() {
                    return Err(format!("{}: Blueprint templates cannot be volumes", c.name));
                }
                if let Some(material) = &template.material {
                    material
                        .surface(template.color)
                        .map_err(|err| format!("{} template: {err}", c.name))?;
                }
            }
            c.graph
                .validate()
                .map_err(|err| format!("{}: {err}", c.name))?;
            if c.kind == Kind::GameMode && c.graph.nodes.iter().any(|n| n.op.actor_only()) {
                return Err(format!("{}: a GameMode has no Self actor", c.name));
            }
        }
        for id in [self.project_mode, self.world_mode].into_iter().flatten() {
            if !self.class(id).is_some_and(|c| c.kind == Kind::GameMode) {
                return Err("Invalid GameMode reference".into());
            }
        }
        for o in objects {
            if let Some(id) = o.blueprint {
                if !self.class(id).is_some_and(|c| c.kind == Kind::Actor) {
                    return Err(format!("{}: missing actor Blueprint", o.name));
                }
            }
        }
        Ok(())
    }
    pub fn runtime(&self, objects: &[Object]) -> Runtime {
        let mut run = Runtime::default();
        let mut append = |graph: &Graph, label: &str, actor| {
            for (event, bucket) in [(Op::BeginPlay, &mut run.begin), (Op::Tick, &mut run.tick)] {
                for op in graph.event_ops(&event) {
                    bucket.push(Command {
                        label: label.to_owned(),
                        actor,
                        op,
                    });
                }
            }
        };
        append(&self.level, "Level", None);
        if let Some(mode) = self
            .world_mode
            .or(self.project_mode)
            .and_then(|id| self.class(id))
        {
            append(&mode.graph, &mode.name, None);
        }
        for (i, o) in objects.iter().enumerate() {
            if let Some(class) = o.blueprint.and_then(|id| self.class(id)) {
                append(&class.graph, &o.name, Some(i));
            }
        }
        for (i, o) in objects.iter().enumerate() {
            if let Some(class) = o.blueprint.and_then(|id| self.class(id)) {
                let for_event = |ev| {
                    class
                        .graph
                        .event_ops(&ev)
                        .into_iter()
                        .map(|op| Command {
                            label: o.name.clone(),
                            actor: Some(i),
                            op,
                        })
                        .collect()
                };
                let overlap = Overlap {
                    begin: for_event(Op::BeginOverlap),
                    end: for_event(Op::EndOverlap),
                };
                if !overlap.begin.is_empty() || !overlap.end.is_empty() {
                    run.overlap.insert(i, overlap);
                }
            }
        }
        run
    }
}

fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= 64 && !name.chars().any(char::is_control)
}
#[derive(Default)]
pub struct Runtime {
    pub begin: Vec<Command>,
    pub tick: Vec<Command>,
    pub overlap: HashMap<usize, Overlap>,
}
#[derive(Default)]
pub struct Overlap {
    pub begin: Vec<Command>,
    pub end: Vec<Command>,
}
#[derive(Clone)]
pub struct Command {
    pub label: String,
    pub actor: Option<usize>,
    pub op: Op,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        physics::Simulation,
        scene::{Scene, Shape},
    };
    use glam::Vec3;

    #[test]
    fn pins_replace_existing_links_and_reject_cycles() {
        let mut graph = Graph::default();
        let a = graph.add(Op::SetGravity { y: 2. }, [0.; 2]);
        let b = graph.add(Op::SetGravity { y: 3. }, [0.; 2]);
        graph.connect(a, b).unwrap();
        assert!(graph.connect(b, a).is_err());
        assert!(graph.connect(a, 1).is_err());
        graph.connect(1, a).unwrap();
        assert_eq!(graph.event_ops(&Op::BeginPlay).len(), 2);
        graph.connect(2, a).unwrap();
        assert!(graph.event_ops(&Op::BeginPlay).is_empty());
        assert_eq!(graph.event_ops(&Op::Tick).len(), 2);
        graph.remove(a);
        assert!(graph.links.is_empty());
    }

    fn hook(graph: &mut Graph, event: u32, op: Op) {
        let id = graph.add(op, [250., 50.]);
        graph.connect(event, id).unwrap();
    }

    #[test]
    fn round_trip_and_run_level_mode_and_actor_without_mutating_scene() {
        let mut scene = Scene::example();
        scene.objects = vec![Object::new(Shape::Sphere, 1, Vec3::Y * 6.)];
        let l = &mut scene.blueprints;
        hook(
            &mut l.level,
            1,
            Op::Print {
                text: "level start".into(),
            },
        );
        l.project_mode = Some(l.create("Default", Kind::GameMode, None).unwrap());
        l.world_mode = Some(l.create("Low Gravity", Kind::GameMode, None).unwrap());
        hook(&mut l.classes[0].graph, 1, Op::SetGravity { y: -15. });
        hook(&mut l.classes[1].graph, 1, Op::SetGravity { y: 0. });
        let actor = l.create("Mover", Kind::Actor, None).unwrap();
        hook(
            &mut l.classes[2].graph,
            1,
            Op::Impulse { xyz: [1., 0., 0.] },
        );
        hook(
            &mut l.classes[2].graph,
            2,
            Op::Impulse { xyz: [0.1, 0., 0.] },
        );
        scene.objects[0].blueprint = Some(actor);
        let saved = serde_json::to_string(&scene).unwrap();
        let reopened = Scene::parse(&saved).unwrap();
        let mut sim = Simulation::new(&reopened);
        assert!(sim.take_blueprint_logs().any(|s| s.contains("level start")));
        for _ in 0..15 {
            sim.tick();
        }
        let pos = sim.model(0).w_axis.truncate();
        assert!(pos.x > 0.5 && (pos.y - 6.).abs() < 1e-4);
        let mut no_override = reopened.clone();
        no_override.blueprints.world_mode = None;
        let mut sim = Simulation::new(&no_override);
        for _ in 0..15 {
            sim.tick();
        }
        assert!(sim.model(0).w_axis.y < 5.8);
        assert_eq!(saved, serde_json::to_string(&reopened).unwrap());
    }
}
