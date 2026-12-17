# Native startup and Basic project reference

The supplied screenshots and the locally available UE 5.9 source were used as workflow references. No UE source, logos, rendered splash artwork or engine content is distributed with R3F.

- Game Project Generation / SProjectBrowser and the launch loop: choose a template or reopen a saved project, and separate renderer setup from project selection. R3F uses its own versioned scene and a per-user recent-project list.
- LandscapeRender and WorldPartition HLOD components: organize terrain into pieces and switch render detail independently of collision. R3F uses 16 in-memory pieces and generated near/far geometry, not UE world partition, streaming, or GPU-instanced HLOD actors.
- EditorViewportClient: reference for distinct orbit, pan, and free-fly inputs. R3F smooths translation in time and preserves the eye while looking.
- PostProcessMotionBlur: reference for separating blur from base shading. R3F has a smaller depth-reprojection camera-only viewport pass. It is off by default and not a substitute for an authored velocity buffer or shutter sampling for skinned meshes, particles and independent movers.
