use serde::{Deserialize, Serialize};

pub const NODE_LIMIT: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Color,
    Scalar,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Node {
    Color {
        rgb: [u8; 3],
    },
    Scalar {
        value: f32,
    },
    Tint {
        color: Option<u32>,
        strength: Option<u32>,
    },
    Multiply {
        a: Option<u32>,
        b: Option<u32>,
    },
}

impl Node {
    pub fn kind(self) -> Kind {
        match self {
            Self::Color { .. } | Self::Tint { .. } => Kind::Color,
            Self::Scalar { .. } | Self::Multiply { .. } => Kind::Scalar,
        }
    }

    pub fn inputs(self) -> [Option<(Kind, Option<u32>)>; 2] {
        match self {
            Self::Tint { color, strength } => {
                [Some((Kind::Color, color)), Some((Kind::Scalar, strength))]
            }
            Self::Multiply { a, b } => [Some((Kind::Scalar, a)), Some((Kind::Scalar, b))],
            _ => [None; 2],
        }
    }

    fn write(&mut self, index: usize, source: Option<u32>) -> bool {
        let target = match (self, index) {
            (Self::Tint { color, .. }, 0) => color,
            (Self::Tint { strength, .. }, 1) => strength,
            (Self::Multiply { a, .. }, 0) => a,
            (Self::Multiply { b, .. }, 1) => b,
            _ => return false,
        };
        *target = source;
        true
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: u32,
    pub position: [f32; 2],
    pub node: Node,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pin {
    Surface(usize),
    Node(u32, usize),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Graph {
    pub nodes: Vec<Entry>,
    /// Base Color, Metallic, Roughness, Emissive Color, Emissive Strength.
    pub output: [Option<u32>; 5],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub color: [f32; 3],
    pub metallic: f32,
    pub roughness: f32,
    pub emission: [f32; 3],
}

#[derive(Clone, Copy)]
enum Value {
    Color([f32; 3]),
    Scalar(f32),
}

impl Value {
    fn color(self) -> Option<[f32; 3]> {
        match self {
            Self::Color(v) => Some(v),
            _ => None,
        }
    }
    fn scalar(self) -> Option<f32> {
        match self {
            Self::Scalar(v) => Some(v),
            _ => None,
        }
    }
}

impl Graph {
    pub fn new(color: [u8; 3]) -> Self {
        Self {
            nodes: vec![
                Entry {
                    id: 1,
                    position: [35., 55.],
                    node: Node::Color { rgb: color },
                },
                Entry {
                    id: 2,
                    position: [35., 150.],
                    node: Node::Scalar { value: 0.5 },
                },
            ],
            output: [Some(1), None, Some(2), None, None],
        }
    }

    pub fn add(&mut self, node: Node, position: [f32; 2]) -> Option<u32> {
        if self.nodes.len() >= NODE_LIMIT {
            return None;
        }
        let id = (1..=32).find(|id| !self.nodes.iter().any(|n| n.id == *id))?;
        self.nodes.push(Entry { id, position, node });
        Some(id)
    }

    pub fn link(&mut self, source: Option<u32>, target: Pin) -> Result<(), &'static str> {
        let mut edited = self.clone();
        match target {
            Pin::Surface(i) => *edited.output.get_mut(i).ok_or("Unknown surface input.")? = source,
            Pin::Node(id, i) => {
                let node = edited
                    .nodes
                    .iter_mut()
                    .find(|e| e.id == id)
                    .ok_or("Unknown node.")?;
                if !node.node.write(i, source) {
                    return Err("Unknown node input.");
                }
            }
        }
        edited.surface([0; 3])?;
        *self = edited;
        Ok(())
    }

    pub fn remove(&mut self, id: u32) {
        self.nodes.retain(|entry| entry.id != id);
        for source in &mut self.output {
            if *source == Some(id) {
                *source = None;
            }
        }
        for entry in &mut self.nodes {
            for (i, input) in entry.node.inputs().into_iter().enumerate() {
                if input.is_some_and(|(_, source)| source == Some(id)) {
                    entry.node.write(i, None);
                }
            }
        }
    }

    fn evaluate(
        &self,
        i: usize,
        active: &mut [bool],
        values: &mut [Option<Value>],
    ) -> Result<Value, &'static str> {
        if let Some(v) = values[i] {
            return Ok(v);
        }
        if active[i] {
            return Err("Material links cannot make a cycle.");
        }
        active[i] = true;
        let resolve = |id, active: &mut [bool], values: &mut [Option<Value>]| {
            let index = self
                .nodes
                .iter()
                .position(|n| n.id == id)
                .ok_or("Link references a missing node.")?;
            self.evaluate(index, active, values)
        };
        let val = match self.nodes[i].node {
            Node::Color { rgb } => Value::Color(rgb.map(|c| (c as f32 / 255.).powf(2.2))),
            Node::Scalar { value } => {
                if !(0. ..=16.).contains(&value) {
                    return Err("Scalar must be between 0 and 16.");
                }
                Value::Scalar(value)
            }
            Node::Tint { color, strength } => {
                let rgb = match color {
                    Some(id) => resolve(id, active, values)?
                        .color()
                        .ok_or("Pin type mismatch: expected Color.")?,
                    None => [1.; 3],
                };
                let scale = match strength {
                    Some(id) => resolve(id, active, values)?
                        .scalar()
                        .ok_or("Pin type mismatch: expected Scalar.")?,
                    None => 1.,
                };
                Value::Color(rgb.map(|c| (c * scale).min(16.)))
            }
            Node::Multiply { a, b } => {
                let mut result = 1.;
                for id in [a, b].into_iter().flatten() {
                    result *= resolve(id, active, values)?
                        .scalar()
                        .ok_or("Pin type mismatch: expected Scalar.")?;
                }
                Value::Scalar(result.min(16.))
            }
        };
        active[i] = false;
        values[i] = Some(val);
        Ok(val)
    }

    pub fn surface_kind(i: usize) -> Kind {
        if i == 0 || i == 3 {
            Kind::Color
        } else {
            Kind::Scalar
        }
    }

    pub fn surface(&self, base: [u8; 3]) -> Result<Surface, &'static str> {
        if self.nodes.len() > NODE_LIMIT {
            return Err("Too many material nodes.");
        }
        let mut seen = [false; NODE_LIMIT + 1];
        for e in &self.nodes {
            let id = e.id as usize;
            if !(1..=NODE_LIMIT).contains(&id) || seen[id] {
                return Err("Material node IDs must be unique and nonzero.");
            }
            seen[id] = true;
            if e.position.iter().any(|v| !(-4000. ..=4000.).contains(v)) {
                return Err("Invalid material graph position.");
            }
        }
        let mut active = [false; NODE_LIMIT];
        let mut values = [None; NODE_LIMIT];
        for n in 0..self.nodes.len() {
            self.evaluate(n, &mut active, &mut values)?;
        }
        let mut output = [None; 5];
        for (i, node) in self.output.iter().enumerate() {
            if let Some(id) = node {
                let at = self
                    .nodes
                    .iter()
                    .position(|n| n.id == *id)
                    .ok_or("Surface references a missing node.")?;
                let value = values[at].unwrap();
                if value.color().is_some() != (Self::surface_kind(i) == Kind::Color) {
                    return Err("Pin type mismatch at Surface output.");
                }
                output[i] = Some(value);
            }
        }
        let color = |i: usize, default| output[i].and_then(Value::color).unwrap_or(default);
        let scalar = |i: usize, default| output[i].and_then(Value::scalar).unwrap_or(default);
        Ok(Surface {
            color: color(0, base.map(|v| (v as f32 / 255.).powf(2.2))).map(|v| v.min(1.)),
            metallic: scalar(1, 0.).clamp(0., 1.),
            roughness: scalar(2, 0.5).clamp(0.06, 1.),
            emission: color(3, [0.; 3]).map(|v| (v * scalar(4, 1.)).min(16.)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_reject_wrong_types_and_cycles_without_changing_graph() {
        let mut g = Graph::new([255, 90, 0]);
        let a = g
            .add(
                Node::Multiply {
                    a: Some(2),
                    b: None,
                },
                [0., 0.],
            )
            .unwrap();
        let b = g
            .add(
                Node::Multiply {
                    a: Some(a),
                    b: None,
                },
                [0., 0.],
            )
            .unwrap();
        let saved = g.clone();
        assert!(g
            .link(Some(b), Pin::Node(a, 1))
            .unwrap_err()
            .contains("cycle"));
        assert!(g
            .link(Some(1), Pin::Surface(1))
            .unwrap_err()
            .contains("type"));
        assert_eq!(g, saved);
        g.link(Some(b), Pin::Surface(1)).unwrap();
        assert_eq!(0.5, g.surface([0; 3]).unwrap().metallic);
        g.remove(b);
        assert_eq!(0., g.surface([0; 3]).unwrap().metallic);
    }

    #[test]
    fn actor_material_survives_scene_round_trip() {
        let mut scene = crate::scene::Scene::example();
        let mut g = Graph::new([0, 70, 255]);
        let n = g.add(Node::Scalar { value: 7. }, [0., 0.]).unwrap();
        g.link(Some(1), Pin::Surface(3)).unwrap();
        g.link(Some(n), Pin::Surface(4)).unwrap();
        scene.objects[0].material = Some(g);
        let restored = crate::scene::Scene::parse(&serde_json::to_string(&scene).unwrap()).unwrap();
        assert_eq!(scene.objects[0].material, restored.objects[0].material);
        assert_eq!(
            restored.objects[0].material_surface().unwrap().emission[2],
            7.
        );
    }
}
