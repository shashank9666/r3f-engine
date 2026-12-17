use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default)]
pub(crate) struct CloudDrift {
    last_time: Option<f64>,
    offset_m: [f32; 2],
}

impl CloudDrift {
    pub fn advance(&mut self, time: f64, wind_mps: [f32; 2]) -> [f32; 2] {
        // Continue the trajectory when controls change, rather than moving the
        // field by the new speed multiplied by all elapsed editor time.
        let dt = self.last_time.replace(time)
            .map_or(0., |last| (time - last).clamp(0., 0.25) as f32);
        for (offset, speed) in self.offset_m.iter_mut().zip(wind_mps) {
            *offset += speed * dt;
        }
        self.offset_m
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[repr(i32)]
pub(crate) enum Precipitation {
    #[default]
    Off,
    Rain,
    Snow,
    Hail,
    Dust,
    Sleet,
}
impl Precipitation {
    pub const ALL: [Self; 6] = [Self::Off, Self::Rain, Self::Snow, Self::Hail, Self::Dust, Self::Sleet];
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off", Self::Rain => "Rain", Self::Snow => "Snow",
            Self::Hail => "Hail", Self::Dust => "Dust", Self::Sleet => "Sleet",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Weather {
    pub precipitation: Precipitation,
    pub rate: f32,
    pub particle_scale: f32,
    pub wind_mps: f32,
    pub wind_azimuth: f32,
    pub gust: f32,
    pub lightning: f32,
    pub wetness: f32,
    pub tornado: f32,
    pub tornado_x: f32,
    pub tornado_z: f32,
}
impl Default for Weather {
    fn default() -> Self {
        Self { precipitation: Precipitation::Off, rate: 0.7, particle_scale: 1.,
            wind_mps: 0., wind_azimuth: 32., gust: 0., lightning: 0.,
            wetness: 0., tornado: 0., tornado_x: -12., tornado_z: -26. }
    }
}
impl Weather {
    pub fn is_default(&self) -> bool { *self == Self::default() }
    pub fn valid(self) -> bool {
        (0. ..=1.).contains(&self.rate) && (0.25..=3.).contains(&self.particle_scale)
            && (0. ..=45.).contains(&self.wind_mps) && (-180. ..=180.).contains(&self.wind_azimuth)
            && (0. ..=1.).contains(&self.gust) && (0. ..=1.).contains(&self.lightning)
            && (0. ..=1.).contains(&self.wetness) && (0. ..=1.).contains(&self.tornado)
            && (-512. ..=512.).contains(&self.tornado_x) && (-512. ..=512.).contains(&self.tornado_z)
    }
    pub fn animates(self) -> bool {
        (self.precipitation != Precipitation::Off && self.rate>0.) || self.lightning>0.
            || self.tornado>0. || self.wind_mps>0.
    }
    pub fn wind(self) -> [f32; 2] {
        let (x,z)=self.wind_azimuth.to_radians().sin_cos();
        [x*self.wind_mps,z*self.wind_mps]
    }
    pub fn flash(self, t: f32) -> f32 {
        let cycle=t.rem_euclid(7.3);
        let envelope=|at:f32, width:f32| (1.-(cycle-at).abs()/width).clamp(0.,1.);
        self.lightning * (envelope(2.18,0.105) + 0.48*envelope(2.36,0.075))
    }
}
#[derive(Clone, Copy)]
pub(crate) enum Preset { Clear, Overcast, Fog, Rain, Thunder, Snow, Blizzard, Hail, Sleet, Dust, Tornado }
impl Preset {
    pub const ALL:[Self; 11]=[Self::Clear,Self::Overcast,Self::Fog,Self::Rain,Self::Thunder,Self::Snow,Self::Blizzard,Self::Hail,Self::Sleet,Self::Dust,Self::Tornado];
    pub fn label(self)->&'static str {
        match self {Self::Clear=>"Clear",Self::Overcast=>"Overcast",Self::Fog=>"Fog",Self::Rain=>"Rain",
        Self::Thunder=>"Thunderstorm",Self::Snow=>"Snow",Self::Blizzard=>"Blizzard",Self::Hail=>"Hailstorm",
        Self::Sleet=>"Sleet",Self::Dust=>"Dust storm",Self::Tornado=>"Tornado"}
    }
    pub fn apply(self, light:&mut crate::stage::Lighting) {
        use Precipitation::*;
        let (precipitation,rate,wind_mps,gust,lightning,wetness,tornado,cloud,fog,sky,strength)=match self{
            Self::Clear => (Off,0.7,0.,0.,0.,0.,0.,0.,0.002,1.,1.2),
            Self::Overcast => (Off,0.7,4.,0.2,0.,0.,0.,0.98,0.006,0.84,0.52),
            Self::Fog => (Off,0.7,0.,0.,0.,0.,0.,0.48,0.055,0.88,0.60),
            Self::Rain => (Rain,0.8,7.,0.35,0.,0.78,0.,0.93,0.018,0.80,0.49),
            Self::Thunder => (Rain,0.95,16.,0.72,1.,0.94,0.,0.99,0.027,0.65,0.27),
            Self::Snow => (Snow,0.57,2.5,0.17,0.,0.,0.,0.87,0.012,0.95,0.66),
            Self::Blizzard => (Snow,1.,20.,0.8,0.,0.,0.,0.99,0.038,0.92,0.37),
            Self::Hail => (Hail,0.78,10.,0.57,0.3,0.82,0.,0.91,0.016,0.81,0.49),
            Self::Sleet => (Sleet,0.75,8.,0.38,0.,0.63,0.,0.86,0.021,0.86,0.52),
            Self::Dust => (Dust,0.84,21.,0.88,0.,0.,0.,0.34,0.017,0.85,0.76),
            Self::Tornado => (Dust,0.54,15.,0.86,0.45,0.08,0.88,0.91,0.023,0.76,0.48),
        };
        light.weather = Weather {precipitation,rate,wind_mps,gust,lightning,wetness,tornado,..Weather::default()};
        light.cloud_cover=cloud;
        light.fog_density=fog;
        light.sky_brightness=sky;
        light.sun_strength=strength;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cloud_wind_advects_at_world_speed_without_jumping_when_edited() {
        let mut drift = CloudDrift::default();
        let east = Weather { wind_mps: 12., wind_azimuth: 90., ..Weather::default() }.wind();
        assert_eq!(drift.advance(9., east), [0., 0.]);
        let moved = drift.advance(9.25, east);
        assert!((moved[0] - 3.).abs() < 1e-6 && moved[1].abs() < 1e-6);
        assert_eq!(drift.advance(9.50, [0., 0.]), moved);
        assert_eq!(drift.advance(9.50, [-7., 0.]), moved);
        assert!((drift.advance(9.625, [-8., 0.])[0] - 2.).abs() < 1e-6);
    }
    #[test]
    fn every_preset_round_trips_and_flash_is_repeatable() {
        for p in Preset::ALL {
            let mut l=crate::stage::Lighting::default(); p.apply(&mut l);
            assert!(l.valid(), "{}", p.label());
            let encoded=serde_json::to_string(&l).unwrap();
            assert_eq!(l,serde_json::from_str(&encoded).unwrap());
        }
        let mut light=crate::stage::Lighting::default();
        Preset::Thunder.apply(&mut light);
        assert_eq!(light.weather.flash(0.),0.);
        assert!((light.weather.flash(2.18)-light.weather.flash(9.48)).abs()<1e-4);
        assert!(light.weather.flash(2.18)>0.98);
        assert_eq!(serde_json::from_str::<crate::stage::Lighting>("{}").unwrap().weather,Weather::default());
    }
}
