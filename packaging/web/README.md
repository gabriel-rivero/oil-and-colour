# Hosting the browser build

`packaging/web/package.sh` writes `dist/photocraft-web-<version>.zip`: a self-contained static site
that runs from any URL path and inside an `<iframe>`. This file ships inside the zip as
`HOSTING.md`; it is also the reference for what a host must serve.

## What is in the zip

```
photocraft-web-<version>/
  index.html            the page that ships
  *.js, *.wasm-bindgen  the boot module
  app/
    photocraft-web.js   the app's wasm-bindgen glue
    <stem>.part-*       the app's wasm, gzipped and split into parts
    parts.txt           "photocraft-parts 1" then one part file name per line
  _headers              Cloudflare Pages / Netlify header sample
  .htaccess             Apache header sample
  nginx.conf            nginx header sample
  HOSTING.md            this file
```

The boot module inflates and joins the parts in the browser, so no single file is over 20 MiB
(Cloudflare Pages and Workers reject files over 25 MiB; other hosts and CDNs have similar caps).
The app's wasm is compressed in the zip; the parts have an extension no server recognises on
purpose, because a server that decoded gzip would corrupt them.

## MIME types

| Path | Type |
|---|---|
| `*.js` | `text/javascript` |
| `*.wasm` | `application/wasm` |
| `*.part-*` | `application/octet-stream` |
| `*.txt` | `text/plain; charset=utf-8` |
| `*.html` | `text/html; charset=utf-8` |
| `*.woff2` (served fonts) | `font/woff2` |

Do not enable `Content-Encoding: gzip` for `*.part-*`: they are already gzip streams that the page
inflates itself.

## Caching

- `index.html`: `no-cache` (it names the boot module).
- `*.js` and `*.wasm` outside `app/`: short-lived, or the same `no-cache` as the page.
- `app/*.part-*`: immutable, `max-age=31536000`. Their names carry the wasm content hash, so a new
  build never reuses a name.
- `app/photocraft-web.js`: short-lived; it is replaced on every build.

The sample `_headers`, `.htaccess` and `nginx.conf` set these.

## Sub-paths and iframes

Every URL in the site is relative (Trunk builds with `public_url = "./"`), so the same zip works at
`https://example.com/`, `https://example.com/tools/paint/`, or inside an `<iframe>`. Nothing
requires a dedicated host name.

## GPU and CPU rendering

- WebGPU is used when the browser offers it.
- `?webgl` forces the WebGL2 backend instead of WebGPU.
- `?cpu` forces the CPU canvas path (the same as `PHOTOCRAFT_CPU_CANVAS=1`).

## Served fonts

Fonts are optional. A build made with `PHOTOCRAFT_WEB_FONTS_DIR=<craft-fonts checkout>` copies the
manifest and the fonts it lists into `fonts/`, at the same paths, and the app fetches them on
demand. The wasm is unchanged. Without it, the app uses the browser's fonts and the families the
build embeds.

## Building

```sh
cargo install trunk --locked
rustup target add wasm32-unknown-unknown
packaging/web/package.sh                 # build both Trunk projects and zip
packaging/web/package.sh --skip-build    # zip what is already in dist/web and dist/web-boot
```

The script fails if a file exceeds the per-file cap (`PHOTOCRAFT_WEB_MAX_FILE_BYTES`, 24 MiB by
default) or if the page has root-absolute URLs. `PHOTOCRAFT_WEB_PART_BYTES` changes the part size
(20 MiB by default); it must not exceed the file cap.
