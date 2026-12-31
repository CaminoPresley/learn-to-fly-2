#!/usr/bin/env bash
# Redraws the icons from the penguin art. Needs ImageMagick 7. Commit the results.
set -euo pipefail
cd "$(dirname "$0")"
art=(../../assets/art/player*/penguin.png)

# draw SIZE OUT: the penguin on a rounded sky tile
draw() {
  magick -size "$1x$1" gradient:'#bfe9ff-#3d9be0' \
    \( "${art[0]}" -trim +repage -resize "$(($1 * 78 / 100))x$(($1 * 78 / 100))" \) \
    -gravity center -composite \
    \( -size "$1x$1" xc:black -fill white \
      -draw "roundrectangle 0,0,$(($1 - 1)),$(($1 - 1)),$(($1 * 22 / 100)),$(($1 * 22 / 100))" \) \
    -alpha off -compose CopyOpacity -composite -strip "$2"
}

draw 1024 big.png
magick big.png -resize 512x512 icon.png
magick big.png -define icon:auto-resize=256,128,64,48,32,24,16 icon.ico
# macOS expects a transparent margin around the tile.
magick big.png -resize 824x824 -gravity center -background none -extent 1024x1024 icon-macos.png
rm big.png
