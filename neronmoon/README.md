# neronmoon's RSCode fork

Branch `neronmoon`, on top of the upstream release tag it says in its first commit.

- The status bar is 22px in `window.density.layout: compact` (upstream 26px), with no gap under it.
- The grid takes the height the title bar and menu rows really take (a fixed 35px left a gap above the status bar
  under `window.titleBarStyle: native`).
- `window.zoomLevel` zooms the whole UI as in VS Code (each level 20%, fractions allowed), or `GPUI_UI_ZOOM=0.85`.
  It is done in GPUI (`gpui/src/ui_zoom.rs`): the window renders at the platform's scale times the zoom, and sizes,
  pointer positions and popups are converted between the two. A window takes the zoom it opens with.

`build.sh` builds the app quickly (no LTO) into `~/.local/opt/rscode-dev`, a copy of the installed `/usr/lib/rscode`.
`shot.sh OUT.png '{"window.zoomLevel":-1}'` screenshots that build with the user's settings on a headless Hyprland
output, so nothing shows on screen.
