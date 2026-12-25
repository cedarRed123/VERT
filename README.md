<p align="center">
  <img src="static/brand/chrysalis-mark.svg" alt="Chrysalis mark" height="100">
</p>
<h1 align="center">Chrysalis</h1>

Chrysalis is a private copy of [VERT](https://github.com/VERT-sh/VERT), the open-source file converter. A chrysalis is the stage where one thing becomes another, which is what this app does to files. Most files are converted on your device with WebAssembly; office documents, PDFs and videos to a target size go to this copy's own conversion worker.

It is built in Svelte and TypeScript. The name lives in `APP_NAME` in `src/lib/util/consts.ts` (plus `static/manifest.json` and the social card, see `scripts/brand/`).

## What is different from VERT

- New name, mark and jade and gold colours.
- No donation, sponsor or Discord prompts, and no analytics.
- No calls to VERT's public servers: there is no default vertd server (set your own in settings) and no GitHub contributor fetch.
- A conversion worker for office documents, PDFs and target-size video (`worker/`).

## Features

- Convert files directly on your device using WebAssembly\*
- No file or file size limits
- Convert images, audio, documents, and video\*
- Supports over **250+** file formats
- Conversion settings
- User-friendly interface built with Svelte

<sup>\* Local video conversion in-browser is supported, but some conversions need server-side processing, through the worker or your own [vertd](https://github.com/VERT-sh/vertd) daemon.</sup>

## Documentation

The upstream docs still apply:

- [FAQ](./docs/FAQ.md)
- [Getting Started](./docs/GETTING_STARTED.md)
- [Using Docker](./docs/DOCKER.md)
- [Video Conversion](./docs/VIDEO_CONVERSION.md)

## Source and licence

Source of this copy: [github.com/cedarRed123/VERT](https://github.com/cedarRed123/VERT).

Based on [VERT](https://github.com/VERT-sh/VERT) by the VERT developers. Like VERT, it is licensed under the AGPL-3.0 License; please see the [LICENSE](LICENSE) file for details.
