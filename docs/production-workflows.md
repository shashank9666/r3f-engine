# Production Studio

Open **Production → Production Studio** in the web editor.

- **AnyScene:** add one editable starter set (floor, backdrop, camera and key light) or import an existing GLB/glTF set. Keep the brief and reviewed asset sources alongside the project.
- **Make the Film:** select the 24 fps full-viewport workprint, check the opening, cut boundaries and ending, then export at the desired bitrate.
- **Blender Animation Rigging:** import a VRM or use Animation and Rig. Blender-specific drivers and constraints must be baked before interchange; validate the imported action.
- **Real Sound:** select a local finished audio master and enter credits. The master starts with capture, is trimmed if recording ends first, and goes silent if it ends before the video. Source recording, rights checks, mixing and cue editing happen before import.
- **Instagram Agent Skill and YouTube Agent Skill:** draft the hook/caption/description and select the target profile. Exports are a centered 9:16 crop of the current Rendered viewport, not a new camera composition or fixed 1080p. Keep the subject inside the center of frame. Drafts go into a local JSON plan; there is no automatic publishing.

Project-agent orchestration: [.agents/skills/r3f-production](../.agents/skills/r3f-production/SKILL.md). The application implements local adaptations, not arbitrary execution of external SKILL.md instructions. Use the full external pipelines only when installed and authorized.

Social workflow references: [Instagram Agent Skill](https://github.com/Jakeschincariol/instagram-agent-skill) and [YouTube Agent Skill](https://github.com/Jakeschincariol/youtube-agent-skill).
