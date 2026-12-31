# Chunk 16px Thick Interface Icons

Glide's interface icons come from the [Chunk 16px Thick Interface Icons](https://www.svgrepo.com/collection/chunk-16px-thick-interface-icons/) collection on SVG Repo (uploaded by Noah Jacobus, public domain).

Each PNG here is a 64×64 white alpha mask rasterized from the 16×16 SVG for tinting at runtime in egui and AppKit. The same SVGs supply `site/src/lib/ui/icons.ts` for the download page demo.

`flashlight.png` is an original Glide mask for the interactive Shadow preview.

The navigation rail additionally uses these SVG Repo assets (public domain):

- `align-text-justify.png` — https://www.svgrepo.com/show/535128/align-text-justify.svg
- `camera.png` — https://www.svgrepo.com/show/535246/camera.svg
- `bolt.png` — https://www.svgrepo.com/show/535218/bolt.svg
- `card-stack.png` — https://www.svgrepo.com/show/535248/card-stack.svg
- `cursor.png` — https://www.svgrepo.com/show/535338/cursor.svg
- `volume-high.png` — https://www.svgrepo.com/show/535722/volume-high.svg
- `video.png`: https://www.svgrepo.com/svg/535719/video

The native `angle-down`, `angle-left` and `angle-right` masks use a 2-unit stroke on the original 16-unit grid, with square-cut ends and a miter join. The down chevron follows `(2,5) → (8,11) → (14,5)`; rotate it 90° clockwise for left and counterclockwise for right.
