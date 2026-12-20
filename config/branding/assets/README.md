# Branding assets

The desktop wallpaper is generated from the repository-owned deterministic source
`scripts/redox/generate-wallpaper.py`. It is original Ọ̀run artwork: one continuous field of Deep Azure-dyed figured timber, with near-black blue
recesses and richer Azure ridges. No third-party image, font
or icon licence is inherited.

The generator uses only the Python standard library and a fixed seed. Its output
is a lossless RGB PNG; it records the generator version and SHA-256 in the L1
bundle manifest. The generated image is a build output and is not checked in.

Run `python3 scripts/redox/branding.py build-assets --output <directory>`.
