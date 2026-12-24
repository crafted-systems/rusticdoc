#!/usr/bin/env bash
# Makes the demo at the top of the README again: site/scripts/demo/demo.sh <image>
#
# It renders the sample invoice with the image, so the pages shown are what
# that version of the engine really makes, draws demo.html frame by frame and
# writes .github/assets/demo.gif and site/public/demo.mp4. Needs Docker,
# Chrome, Node.js 22+, pdftoppm (poppler) and ffmpeg. If the size
# in demo.html no longer matches what this prints, or a render takes a second,
# change its last line.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
image="${1:?usage: demo.sh <image>, such as ghcr.io/crafted-systems/rusticdoc:0.10.3}"
samples="$root/site/public/samples"
work="$(mktemp -d)"
name="rusticdoc-demo-$$"
port="${RUSTICDOC_DEMO_PORT:-9038}"
cleanup() { docker rm -f "$name" > /dev/null 2>&1 || true; rm -rf "$work"; }
trap cleanup EXIT

docker run -d --name "$name" -p "127.0.0.1:$port:9027" "$image" > /dev/null
for _ in $(seq 1 60); do curl -sf "localhost:$port/health" > /dev/null && break; sleep 1; done
# The template as Word shows it, tags and all, then the same file filled.
curl -sf -F "files=@$samples/invoice-template.docx" "localhost:$port/v1/convert" -o "$work/template.pdf"
curl -sf -F "template=@$samples/invoice-template.docx" -F "data=<$samples/invoice.json" -F steps=convert \
  "localhost:$port/v1/render" -o "$work/invoice.pdf" -w 'rendered %{size_download} bytes in %{time_total} s\n'
pdftoppm -r 150 -png -singlefile "$work/template.pdf" "$here/template"
pdftoppm -r 150 -png -singlefile "$work/invoice.pdf" "$here/invoice"

node "$here/capture.mjs" "$work/frames" 15
# The GIF holds its last frame for three seconds before it starts again.
ffmpeg -v error -y -framerate 15 -i "$work/frames/%04d.png" \
  -vf "tpad=stop_mode=clone:stop_duration=3,scale=960:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" \
  "$root/.github/assets/demo.gif"
ffmpeg -v error -y -framerate 15 -i "$work/frames/%04d.png" \
  -vf "tpad=stop_mode=clone:stop_duration=3,scale=1280:-2:flags=lanczos" -c:v libx264 -pix_fmt yuv420p -crf 24 -preset slow -movflags +faststart \
  "$root/site/public/demo.mp4"
ls -l "$root/.github/assets/demo.gif" "$root/site/public/demo.mp4"
