use super::*;
use crate::weather::{Precipitation, Preset};

impl Editor {
    pub(super) fn weather_window(&mut self,ctx:&Context) {
        if !self.workspace.weather_open { return; }
        let mut open=true;
        Window::new("Weather").open(&mut open).default_width(390.).show(ctx,|ui|{
            let light=&mut self.doc.scene.lighting;
            ui.add_enabled_ui(self.sim.is_none(),|ui| {
                ui.strong("Presets");
                ui.horizontal_wrapped(|ui| {
                    for preset in Preset::ALL {
                        if ui.small_button(preset.label()).clicked() { preset.apply(light); }
                    }
                });
                ui.separator();
                CollapsingHeader::new("Precipitation & Surface").default_open(true).show(ui,|ui|{
                    let w=&mut light.weather;
                    ComboBox::from_id_salt("precipitation")
                        .selected_text(w.precipitation.label())
                        .show_ui(ui,|ui| {
                            for p in Precipitation::ALL { ui.selectable_value(&mut w.precipitation,p,p.label()); }
                        });
                    ui.add(Slider::new(&mut w.rate,0. ..=1.).text("Intensity"));
                    ui.add(Slider::new(&mut w.particle_scale,0.25..=3.).text("Particle Size"));
                    ui.add(Slider::new(&mut w.wetness,0. ..=1.).text("Surface Wetness"));
                });
                CollapsingHeader::new("Wind & Storm").default_open(true).show(ui,|ui|{
                    let w=&mut light.weather;
                    ui.add(Slider::new(&mut w.wind_mps,0. ..=45.).text("Wind Speed").suffix(" m/s"));
                    ui.add(Slider::new(&mut w.wind_azimuth,-180. ..=180.).text("Wind Direction").suffix("°"));
                    ui.add(Slider::new(&mut w.gust,0. ..=1.).text("Gusts"));
                    ui.add(Slider::new(&mut w.lightning,0. ..=1.).text("Lightning Flash"));
                    ui.add(Slider::new(&mut w.tornado,0. ..=1.).text("Tornado Funnel"));
                    ui.horizontal(|ui| {
                        ui.label("Funnel Center");
                        ui.add(DragValue::new(&mut w.tornado_x).range(-512. ..=512.).prefix("X ").suffix(" m"));
                        ui.add(DragValue::new(&mut w.tornado_z).range(-512. ..=512.).prefix("Z ").suffix(" m"));
                    });
                    ui.weak("Weather changes the render, not actor physics.");
                });
                CollapsingHeader::new("Sun & Atmosphere").default_open(true).show(ui,|ui|{
                    ui.add(Slider::new(&mut light.sun_azimuth,-180. ..=180.).text("Sun Azimuth").suffix("°"));
                    ui.add(Slider::new(&mut light.sun_elevation,-90. ..=90.).text("Sun Elevation").suffix("°"));
                    ui.add(Slider::new(&mut light.sun_strength,0. ..=8.).text("Sun Intensity"));
                    ui.checkbox(&mut light.use_sun_temperature,"Use Sun Temperature");
                    ui.add_enabled(light.use_sun_temperature,Slider::new(&mut light.sun_temperature_k,1700. ..=12000.)
                        .text("Temperature").suffix(" K"));
                    ui.checkbox(&mut light.sun_disk,"Show Sun Disk");
                    ui.add_enabled(light.sun_disk,Slider::new(&mut light.sun_source_angle_deg,0.1..=5.).text("Sun Disk Angle").suffix("°"));
                    ui.add(Slider::new(&mut light.sky_brightness,0. ..=4.).text("Sky Light"));
                    ui.add(Slider::new(&mut light.cloud_cover,0. ..=1.).text("Cloud Cover"));
                    ui.add(Slider::new(&mut light.cloud_base_m,45. ..=650.).text("Cloud Base").suffix(" m"));
                    ui.add(Slider::new(&mut light.fog_density,0. ..=0.08).text("Height Fog"));
                    ui.weak("Hold Ctrl + L and move the mouse over the viewport to aim the sun.");
                });
            });
        });
        self.workspace.weather_open=open;
    }
}
