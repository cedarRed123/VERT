# Brand images

`static/brand/chrysalis-mark.svg` is the source of the app mark. The pages in this
folder lay it out for each raster image; `render.sh` turns them into the files in
`static/` with headless Chrome (software rendering) and ffmpeg:

| page              | output                          | size     |
| ----------------- | ------------------------------- | -------- |
| `favicon.html`    | `static/favicon.png`            | 128×128  |
| `icon.html`       | `static/lettermark.jpg`         | 512×512  |
| `maskable.html`   | `static/lettermark_maskable.png`| 512×512  |
| `social.html`     | `static/social-card.webp`       | 1000×500 |

The social card has the app name written into it. If the name in
`src/lib/util/consts.ts` changes, change it in `social.html` too and run
`bash scripts/brand/render.sh`.
