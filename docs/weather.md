# Native Weather and Sun

Open **Window > Weather** to choose a preset: Clear, Overcast, Fog, Rain, Thunderstorm, Snow, Blizzard, Hailstorm, Sleet, Dust Storm or Tornado. Presets set initial weather, fog, cloud, and lighting values; all are editable after applying. Saving the scene persists them. Older scenes default to dry weather.

- **Precipitation & Surface** controls animated rain streaks, flakes, hail pellets, sleet, dust, intensity, particle size and surface darkening.
- **Wind & Storm** sets horizontal wind speed/direction and gusts, lightning flashes, and a movable decorative funnel. Wind moves the continuous cloud layer in the selected world direction, even while a shot preview is paused; zero wind stops the drift. Wind also affects precipitation; the funnel is not physical suction or a destruction simulation. Hail and snow do not accumulate, wetness does not model puddles, and lightning does not yet draw a bolt or play sound.
- Select **Outliner > Lighting > Directional Light** to edit its azimuth, elevation, intensity and disk in **Details**. Moving a directional light does not change where it shines. **Sun & Atmosphere** shares directional light, temperature, Sun Disk angle, cloud base, and sky controls with the Environment Light Mixer. **Ctrl + L + mouse movement** rotates the directional sun in the perspective viewport. Low sun warms the horizon; the night sky darkens. This is an artistic native sky, not Unreal's physical scattering model or a calibrated lux pipeline.
- Fixed simulation time for render-queue sequence frames uses frame/24. Still outputs use the current sequencer frame or time zero. The browser validates native weather fields on import but does not execute these native weather shaders.

The directional-light workflow was referenced against [Epic's Sky Atmosphere documentation](https://dev.epicgames.com/documentation/unreal-engine/sky-atmosphere-component-in-unreal-engine).
