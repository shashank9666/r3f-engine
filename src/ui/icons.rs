use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Icon {
    None,
    Save,
    Browse,
    Home,
    Add,
    Box,
    Sphere,
    Select,
    Move,
    Rotate,
    Scale,
    Grid,
    Globe,
    Camera,
    Sun,
    Landscape,
    Cloud,
    Haze,
    SkyFill,
    Eye,
    Hidden,
    Settings,
    More,
    Arrow,
    Down,
    Play,
    Pause,
    Step,
    Stop,
    Outliner,
    Layers,
    Details,
    World,
    Filter,
    Search,
    Folder,
    Content,
    Log,
    Cmd,
    Graph,
    Expand,
    Undo,
    Redo,
    Close,
    Min,
    Max,
    Restore,
    Plus,
    Check,
    Reset,
    Trash,
    Copy,
    Tree,
    Focus,
    Pin,
    Favorite,
}

pub(super) fn glyph(p: &Painter, c: Pos2, icon: Icon, col: Color32) {
    let at = |x: f32, y: f32| c + vec2(x, y);
    let s = Stroke::new(1.35_f32, col);
    let line = |a, b, d, e| {
        p.line_segment([at(a, b), at(d, e)], s);
    };
    let poly = |pts: &[(f32, f32)], color| {
        p.add(Shape::convex_polygon(
            pts.iter().map(|&(x, y)| at(x, y)).collect(),
            color,
            Stroke::NONE,
        ));
    };
    let rect = |x, y, w, h, color| {
        p.rect_filled(Rect::from_min_size(at(x, y), vec2(w, h)), 1, color);
    };
    let outline = |x, y, w, h| {
        p.rect_stroke(
            Rect::from_min_size(at(x, y), vec2(w, h)),
            1,
            s,
            StrokeKind::Inside,
        );
    };
    let circle = |x, y, r| {
        p.circle_stroke(at(x, y), r, s);
    };
    let arc = |r: f32, a: f32, b: f32| {
        p.add(Shape::line(
            (0..19)
                .map(|n| {
                    let v = a + (b - a) * (n as f32 / 18.);
                    at(r * v.cos(), r * v.sin())
                })
                .collect(),
            s,
        ));
    };
    use Icon::*;
    match icon {
        None => {}
        Save => {
            rect(-6., -6., 12., 12., col);
            rect(-3., -6., 6., 4., PANEL);
            rect(-4., 0., 8., 5., PANEL);
            rect(-3., 1., 6., 3., col);
        }
        Browse | Content | Folder => {
            rect(-7., -4., 14., 9., col);
            rect(-6., -6., 6., 4., col);
            if icon != Folder {
                p.circle_filled(at(2., 2.), 4.8, PANEL);
                circle(2., 2., 3.3);
                line(-0.4, 4.4, -3.5, 7.5);
            }
        }
        Home => {
            line(-5., 0., 0., -5.);
            line(0., -5., 5., 0.);
            line(-4., -1., -4., 5.);
            line(4., -1., 4., 5.);
            line(-4., 5., 4., 5.);
        }
        Box | Add | Details => {
            poly(&[(-6., -3.), (0., -6.5), (6., -3.), (0., 0.)], col);
            poly(
                &[(-6., -2.), (-0.5, 1.), (-0.5, 7.), (-6., 3.5)],
                col.gamma_multiply(0.72),
            );
            poly(
                &[(6., -2.), (0.5, 1.), (0.5, 7.), (6., 3.5)],
                col.gamma_multiply(0.5),
            );
            if icon == Add {
                p.circle_filled(at(5., 4.), 5., PANEL);
                glyph(p, at(5., 4.), Plus, GREEN);
            }
        }
        Sphere => {
            p.circle_filled(c, 6., col.gamma_multiply(0.68));
            p.circle_filled(at(-1., -1.), 4.5, col);
            p.circle_filled(at(-2., -2.), 1.6, Color32::from_white_alpha(145));
        }
        Select => {
            poly(&[(-4., -6.), (5., 1.), (-3., 5.)], col);
            line(-1., 0., 3., 6.);
        }
        Move => {
            line(-7., 0., 7., 0.);
            line(0., -7., 0., 7.);
            for t in [-1., 1.] {
                for u in [-1., 1.] {
                    line(7. * t, 0., 4. * t, 2.3 * u);
                    line(0., 7. * t, 2.3 * u, 4. * t);
                }
            }
        }
        Rotate | Reset | Undo | Redo => {
            let d = if icon == Redo { -1. } else { 1. };
            arc(
                5.,
                if d > 0. { -1.9 } else { -0.5 },
                if d > 0. { 3.7 } else { 5. },
            );
            poly(&[(-6. * d, -6.), (-6. * d, 0.), (0., -4.)], col);
        }
        Scale => {
            outline(-5., -5., 10., 10.);
            rect(-7., 1., 6., 6., col);
            line(1., -1., 6., -6.);
        }
        Grid => {
            outline(-6., -6., 12., 12.);
            for x in [-2., 2.] {
                line(-6., x, 6., x);
                line(x, -6., x, 6.);
            }
        }
        Globe | World => {
            circle(0., 0., 6.);
            line(-6., 0., 6., 0.);
            p.add(Shape::ellipse_stroke(c, vec2(2.4, 6.), s));
        }
        Camera => {
            rect(-7., -4., 9., 8., col);
            poly(&[(3., -2.), (7., -5.), (7., 5.), (3., 2.)], col);
        }
        Sun => {
            p.circle_filled(c, 4., col);
            for i in 0..8 {
                let v = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                p.line_segment([c + v * 5., c + v * 7.], s);
            }
        }
        Landscape => {
            poly(&[(-7., 5.), (-2., -5.), (2., 2.), (4., -2.), (7., 5.)], col.gamma_multiply(0.18));
            p.add(Shape::line(
                [(-7., 5.), (-2., -5.), (2., 2.), (4., -2.), (7., 5.), (-7., 5.)]
                    .into_iter().map(|(x, y)| at(x, y)).collect(), s));
            line(-4.4, 0., -1., 0.);
        }
        Cloud | Haze => {
            p.add(Shape::line(
                [(-5., 2.), (-7., 0.), (-6., -2.), (-3., -2.), (-2., -5.),
                    (1., -5.5), (3., -3.), (5.5, -3.), (7., -1.), (6.4, 1.), (4.7, 2.), (-5., 2.)]
                    .into_iter().map(|(x, y)| at(x, y)).collect(), s));
            if icon == Haze {
                line(-6., 4., 5., 4.);
                line(-3., 6., 7., 6.);
            }
        }
        SkyFill => {
            arc(5.5, std::f32::consts::PI, std::f32::consts::TAU);
            line(-7., 0., 7., 0.);
            for x in [-4., 0., 4.] {
                line(x, 2.5, x, 5.5);
            }
        }
        Eye | Hidden => {
            p.add(Shape::ellipse_stroke(c, vec2(6., 3.8), s));
            p.circle_filled(c, 2., col);
            if icon == Hidden {
                line(-6., 6., 6., -6.);
            }
        }
        Settings => {
            circle(0., 0., 4.5);
            circle(0., 0., 2.7);
            for i in 0..8 {
                let v = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
                p.line_segment([c + v * 4., c + v * 6.7], Stroke::new(2.3_f32, col));
            }
        }
        More => {
            for y in [-4., 0., 4.] {
                p.circle_filled(at(0., y), 1.1, col);
            }
        }
        Arrow => poly(&[(-2.5, -4.), (2.5, 0.), (-2.5, 4.)], col),
        Down => {
            line(-3.5, -1.5, 0., 1.8);
            line(0., 1.8, 3.5, -1.5);
        }
        Play | Step => {
            poly(&[(-5., -7.), (6.5, 0.), (-5., 7.)], col);
            if icon == Step {
                rect(6., -6., 2., 12., col);
            }
        }
        Stop => rect(-5.5, -5.5, 11., 11., col),
        Pause => {
            rect(-5., -6., 3.8, 12., col);
            rect(1., -6., 3.8, 12., col);
        }
        Outliner => {
            rect(-6., -6., 13., 2.5, col);
            rect(-6., -2., 3., 8., col);
            rect(-2., -2., 9., 3., col);
            rect(-2., 3., 9., 3., col);
        }
        Layers => {
            for y in [3., 0., -3.] {
                poly(&[(-7., y), (0., y - 3.5), (7., y), (0., y + 3.5)], col);
                line(-7., y + 1., 0., y + 4.3);
                line(0., y + 4.3, 7., y + 1.);
            }
        }
        Filter => {
            for n in 0..3 {
                let x = 6. - 2. * n as f32;
                let y = n as f32 * 4. - 4.;
                line(-x, y, x, y);
            }
        }
        Search => {
            circle(-1., -1., 4.6);
            line(2., 2., 6., 6.);
        }
        Log => {
            rect(-6., -6., 12., 12., col);
            for y in [-3., 0., 3.] {
                rect(-4., y, 8., 1., PANEL);
            }
        }
        Cmd => {
            outline(-7., -5.5, 14., 11.);
            line(-4., -2., -2., 0.);
            line(-2., 0., -4., 2.);
            line(0., 2., 4., 2.);
        }
        Graph => {
            outline(-7., -6., 14., 12.);
            line(-6., 2., -3., 2.);
            line(-3., 2., -1., -3.);
            line(-1., -3., 1., 3.);
            line(1., 3., 3., 0.);
            line(3., 0., 6., 0.);
        }
        Expand => {
            outline(-6., -5., 12., 10.);
            line(0., -5., 0., 5.);
            line(-6., 0., 6., 0.);
        }
        Close => {
            line(-4., -4., 4., 4.);
            line(-4., 4., 4., -4.);
        }
        Min => line(-4., 1., 4., 1.),
        Max => outline(-4.5, -4.5, 9., 9.),
        Restore | Copy => {
            outline(-2., -5., 8., 8.);
            rect(-5., -2., 8., 8., PANEL);
            outline(-5., -2., 8., 8.);
        }
        Plus => {
            rect(-1., -5., 2., 10., col);
            rect(-5., -1., 10., 2., col);
        }
        Check => {
            line(-5., 0., -1., 4.);
            line(-1., 4., 6., -4.);
        }
        Trash => {
            line(-5., -4., 5., -4.);
            line(-2., -6., 2., -6.);
            outline(-4., -2., 8., 8.);
        }
        Tree => {
            line(-4., -3., 4., 3.);
            line(4., -3., -4., 3.);
            for x in [-5., 5.] {
                for y in [-4., 4.] {
                    rect(x - 2., y - 2., 4., 4., col);
                }
            }
        }
        Focus => {
            circle(0., 0., 4.);
            line(-7., 0., -2., 0.);
            line(2., 0., 7., 0.);
            line(0., -7., 0., -2.);
            line(0., 2., 0., 7.);
        }
        Favorite => {
            let points = (0..10).map(|i| {
                let angle = i as f32 * std::f32::consts::PI / 5. - std::f32::consts::FRAC_PI_2;
                let radius = if i % 2 == 0 { 6. } else { 2.7 };
                at(angle.cos() * radius, angle.sin() * radius)
            }).collect::<Vec<_>>();
            p.add(Shape::closed_line(points, s));
        }
        Pin => {
            rect(-3., -6., 6., 6., col);
            line(-4., 0., 4., 0.);
            line(0., 0., 0., 6.);
        }
    }
}
