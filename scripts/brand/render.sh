#!/usr/bin/env bash
# Renders the brand images into static/. Needs Chrome (or set CHROME) and ffmpeg.
# Chrome runs headless with --disable-gpu, so this uses the CPU only.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
chrome="${CHROME:-/c/Program Files/Google/Chrome/Application/chrome.exe}"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
to_url() { if command -v cygpath >/dev/null; then echo "file:///$(cygpath -m "$1")"; else echo "file://$1"; fi; }
to_path() { if command -v cygpath >/dev/null; then cygpath -m "$1"; else echo "$1"; fi; }
shot() { # page width height out.png
	"$chrome" --headless=new --disable-gpu --hide-scrollbars --default-background-color=00000000 \
		--user-data-dir="$(to_path "$tmp/profile")" --window-size="$2,$3" \
		--screenshot="$(to_path "$4")" "$(to_url "$here/$1")" >/dev/null 2>&1
}
shot favicon.html 128 128 "$tmp/favicon.png"
shot icon.html 512 512 "$tmp/icon.png"
shot maskable.html 512 512 "$tmp/maskable.png"
shot social.html 1000 500 "$tmp/social.png"
cp "$tmp/favicon.png" "$root/static/favicon.png"
cp "$tmp/maskable.png" "$root/static/lettermark_maskable.png"
ffmpeg -v error -y -i "$tmp/icon.png" -q:v 2 "$root/static/lettermark.jpg"
ffmpeg -v error -y -i "$tmp/social.png" -c:v libwebp -quality 90 "$root/static/social-card.webp"
echo "brand images written to $root/static"
