# Redox guest visual identity implementation

**Status:** implementation specification; the accepted baseline image remains unchanged.  
**Authority:** [docs/design/IDENTITY.md](IDENTITY.md).  
**Target:** the Redox x86-64 desktop guest produced by the pinned Ọ̀run build.

## Platform boundary

The Redox guest desktop is **Orbital**, not COSMIC. COSMIC is the current host desktop used to run the guest and remains governed by the host-environment provisions in the identity specification. Do not describe the Redox guest as COSMIC or attempt to install COSMIC's host themes into Orbital.

The Redox desktop image includes Orbital, OrbUtils and COSMIC application ports. These are distinct layers: Orbital owns display/composition, OrbUtils supplies launcher/background/login applications, and individual applications may have their own toolkit styling. A single GTK/COSMIC theme cannot style all of them.

## Required visual result

The Redox guest must inherit the Ọ̀run identity:

- Ink Black #020A13 as the deepest working surface.
- Derived Navy #071B2D for structural dark surfaces; it remains a derived token, not a newly ratified canonical brand colour.
- Steel Azure #084386 for selected structural emphasis.
- Cool Horizon #64A6F7 only for focus and rare high-value highlights.
- White #FFFFFF for essential foreground text.
- Near-square geometry, restrained separators, compact hierarchy and no gratuitous glow.
- Dark figured walnut as the desktop's organic material, with a precise Azure/Navy transition. It belongs in the desktop background, not behind working content.

## Implementation layers

1. **Image composition:** use a repository-owned Redox filesystem configuration derived from the pinned upstream desktop profile. Keep the upstream profile and package set intact unless a deliberate package change is justified.
2. **Orbital and OrbUtils:** theme the actual supported surfaces. The OrbUtils launcher currently defines its bar and highlight colours in source constants; login colours and login artwork are also source-defined. These require pinned, reviewable upstream patches or a maintained Ọ̀run fork—not unsupported theme variables.
3. **Wallpaper:** OrbUtils' background application loads a user's background.png/background.jpg, falling back to /usr/share/ui/background.jpg. The current L1 generator produces an original lossless 1920×1080 RGB PNG. The L2 overlay stages it at `/usr/share/ui/background.png`, but the pinned system fallback is `/usr/share/ui/background.jpg`; this PNG is not yet activated as the system default. A pinned OrbUtils package change must add a PNG system fallback or provide a correctly encoded JPEG at the existing path. Do not claim the wallpaper is visible until QEMU guest acceptance proves it.
4. **Applications:** apply styling only through each application's supported toolkit/theme mechanism. Record unsupported surfaces rather than claiming a global theme covers them.
5. **Brand assets and provenance:** ship the palette/token manifest and wallpaper as image inputs; record their hashes and source revisions in build evidence.

## Acceptance

A branded image is not accepted merely because the build succeeds.

- The custom filesystem configuration is selected by the build, and its effective package/file manifest is captured.
- The guest boots through the existing QEMU golden path and reaches the graphical Orbital desktop.
- The installed wallpaper is the Ọ̀run asset and is actually displayed by OrbUtils' background process.
- Launcher and login colours match the approved palette and preserve readable contrast.
- No unsupported COSMIC theme settings are represented as active Orbital styling.
- Existing QEMU userspace/persistence and WS-10 guest acceptance remain green against the new image.
- The old accepted image remains available for rollback until the branded image passes all applicable gates.

## Build discipline

A visual change that alters the guest filesystem or bundled desktop binaries is an OS-image change. It must use the manual Build Redox workflow with a task-specific reason. Package-only, documentation-only and host-side tests must not trigger a full OS image build. Do not rebuild the image repeatedly for unrelated acceptance failures.

The cacheable, staged build and promotion contract is defined by [M8](../plan/M8_INCREMENTAL_REDOX_BRANDING.md).
