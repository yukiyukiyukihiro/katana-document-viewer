crop_dir="target/acceptance/text-regression-crops"
mkdir -p "$crop_dir"
"$MAGICK_BIN" target/kdv-storybook-window-hover-smoke.png -crop 740x180+500+45 +repage "$crop_dir/title-body.png"
"$MAGICK_BIN" target/kdv-storybook-window-table-smoke.png -crop 740x780+514+80 +repage "$crop_dir/table-section.png"
