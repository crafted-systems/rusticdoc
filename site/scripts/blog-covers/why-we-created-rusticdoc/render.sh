#!/bin/sh
# Renders the cover and the four pictures of "Why we created rusticdoc" into src/assets/blog/,
# each at twice its size. Run it from site/: sh scripts/blog-covers/why-we-created-rusticdoc/render.sh
set -e
chrome="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
src="$PWD/scripts/blog-covers/why-we-created-rusticdoc"
out="$PWD/src/assets/blog"

render() { # file, width, height, name of the picture
  "$chrome" --headless=new --hide-scrollbars --allow-file-access-from-files --force-device-scale-factor=2 \
    --window-size="$2,$3" --screenshot="$out/$4" "file://$src/$1"
}

render cover.html 1200 630 why-we-created-rusticdoc.png
render 1-blade.html 880 440 why-we-created-rusticdoc-1.png
render 2-gotenberg.html 880 372 why-we-created-rusticdoc-2.png
render 3-carbone.html 880 396 why-we-created-rusticdoc-3.png
render 4-rusticdoc.html 880 560 why-we-created-rusticdoc-4.png
