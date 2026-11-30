# Performance Report — Screen Notes

No trustworthy performance measurements were collected in this pass. The capture method was full-screen `.NET` `CopyFromScreen`, which is too slow to establish 60 fps frame-time distributions; the Genie contact sheet proves trajectory and state transition, not timing.

Targets from the supplied directive (not yet measured):
- Dock hover response <150 ms
- Dock expansion 220–280 ms
- Note creation feedback <200 ms
- Selection toolbar <200 ms
- Genie transition 320–450 ms (current constant 520 ms — above target)
- Standard expansion 220–320 ms

Current implementation facts: `GenieAnimation::MINIMIZE_MS = RESTORE_MS = 520`; `EXPAND_MS = 280`. Animation frames are requested through `Window::request_animation_frame()` while running.

Do not treat these constants as measured performance. A real 60 fps capture/tracing pass remains open.
