# Ọ̀run website visual implementation

> **The computer is no longer a place.**
>
> This document records how the approved Ọ̀run design identity is expressed on the public website. It is subordinate to [the design identity specification](IDENTITY.md); it does not establish a separate brand palette or visual doctrine.

- Website: https://zharia.github.io/orun/
- Source: `src/pages/`, `src/layouts/BaseLayout.astro`, `src/styles/global.css`
- Hosting: GitHub Pages; Astro static site
- Status: implemented on `main`; deployment must be verified from the Pages workflow before being described as live.

## 1. Editorial composition

The site uses an editorial hierarchy rather than a generic product-marketing template:

- A photographic homepage hero pairs the central proposition with a single infrastructure image.
- Dedicated industry pages use two-column photographic heroes, with explanatory copy and image credit kept together.
- The applications directory uses image-led entries, while the technical pages retain original diagrams where diagrams communicate architecture more accurately than photography.
- Wide breather sections, material-led breakouts, a project-history timeline and occasional Did You Know notes create deliberate changes in pace.
- The navigation uses a compact desktop exploration panel and a separate mobile disclosure menu.

Hero imagery is contextual, not a substitute for the technical proposition. The image should establish atmosphere or subject; the adjacent copy must explain what Ọ̀run actually is and distinguish current capability from intended capability.

## 2. Photography and illustration

Photography is supplementary editorial material. It must not replace a diagram where relationships, state boundaries, data flow or technical semantics need to be exact.

- Use real stock photography where it adds human, industrial or environmental context.
- Current stock photography is hotlinked from Unsplash's image CDN; do not silently mirror or redistribute the image binaries in this repository.
- Crop and colour-treat images to sit comfortably within the dark Azure composition, but do not falsify what a photograph depicts.
- Preserve descriptive alt text for informative images. Decorative background imagery and purely atmospheric panel images should not repeat nearby text in their alt attributes.
- Keep the image itself visually legible. Dark overlays may support text contrast, but should not erase the subject.
- Prefer image credits adjacent to dedicated editorial hero images. Link to the photographer and source page where those details are verified.

### Current photographic asset register

| Use | Unsplash photo ID | Credit recorded on the site |
|---|---|---|
| Financial services | `photo-1655962871684-edeea5193f1c` | Livia Miron |
| Scientific research | `photo-1748281296151-b3209b37e1cb` | Nathan Rimoux |
| Security operations | `photo-1506399558188-acca6f8cbf41` | imgix (@imgix), verified — [source](https://unsplash.com/photos/server-racks-in-data-center-klWUhr-wPJ8) |
| Robotics and autonomy | `photo-1752614671052-92e18f534db1` | Oso-rio |
| Industrial digital twins | `photo-1723410695390-771e2dcd6e1b` | Arno Senoner |
| Game hosting | `photo-1636487658609-28282bb5a3a0` | ELLA DON |
| Homepage hero | `photo-1558494949-ef010cbdcc31` | Taylor Vick (@tvick), verified — [source](https://unsplash.com/photos/ef010cbdcc31) |
| Why-page parallax | `photo-1757612568240-365fc4c4834f` | Maxim Tolchinskiy (@shaikhulud), verified — [source](https://unsplash.com/photos/power-lines-and-towers-in-a-field-at-sunset-rZJCZeVntQI) |

The six industry photographs are reused consistently between the homepage accordion, industry directory and corresponding industry pages. Do not introduce a second, conflicting image for the same industry without updating all three placements and this register.

Original SVG assets in `public/industries/` remain the source of truth for technical illustrations. They include the six industry concepts and the Redox, network-scheme and technology-stack diagrams. Keep these assets distinct from stock photography.

## 3. Colour and material

The website uses the canonical dark palette defined in `IDENTITY.md`:

- Ink Black `#020A13` for the deepest surfaces.
- Deep Navy `#071B2D` as a derived structural surface, not a newly ratified canonical palette colour.
- Steel Azure `#084386` for identity and structural emphasis.
- Cool Horizon `#64A6F7` for restrained highlights, links and focus.
- White for essential high-contrast content.

Photography may introduce natural colour and tonal variation. That colour belongs to the photograph; it does not authorise a new set of interface accent colours. Industry directory markers and links therefore use the canonical Cool Horizon token rather than a different arbitrary hue for each industry.

The Azure-figured material artwork is reserved for selected identity surfaces and editorial interruptions. Do not turn ordinary text or technical working surfaces into textured canvases.

## 4. Motion and interaction

Motion is used to explain hierarchy and create editorial pacing, not to decorate every section.

### Site-wide page transitions

Astro's native client-side router is enabled in the shared layout. Internal page navigation swaps the page without a full document reload and applies a short, low-contrast fade: approximately 180 ms on exit and 240 ms on entry. The header and footer participate in the same root transition; external links retain normal browser navigation. The effect is intentionally quiet and must not delay navigation or obscure content. Reduced-motion preferences collapse view-transition animation to an effectively instantaneous change. Scripts that bind to replaced page content must initialise on Astro's `astro:page-load` lifecycle event; do not assume a full reload occurs.

### Homepage image accordion

The six-industry accordion has one expanded item at a time. Selecting the open item closes it; selecting another transfers the expanded state. The transition combines:

- flex-width change on desktop and height change on narrow screens;
- restrained image scale and saturation/brightness adjustment;
- opacity and vertical-position transitions for explanatory copy;
- a visible active marker and an explicit expanded state.

Each trigger is a native button. The associated panel synchronises `aria-expanded`, `aria-hidden` and the HTML `inert` state. Closed panel links must not remain in the keyboard tab order. Do not replace native buttons with clickable generic containers.

### Parallax

Parallax is deliberately limited to a single full-width editorial section on the Why page. It uses a fixed background attachment on capable desktop layouts and falls back to normal scrolling on mobile and when reduced motion is requested. Do not apply parallax indiscriminately to every page or content block.

### Reduced motion

All meaningful transitions must respect `prefers-reduced-motion: reduce`. Parallax must become ordinary scrolling, and accordion transitions must be removed or reduced to an effectively instantaneous state change. Motion must never be the only indication of selection or state.

## 5. Responsive and accessibility requirements

- The homepage hero changes from two columns to a single column at narrow widths.
- The image accordion changes from a horizontal expansion model to a vertically stacked disclosure model on mobile.
- Industry directory entries collapse from three columns to two and then to a single-column/mobile image-and-copy layout.
- All interactive elements must be keyboard operable and have visible focus.
- Disclosure controls must expose their state through ARIA and keep hidden content out of keyboard navigation.
- Informative images need useful alt text; decorative images use empty alt text.
- Text contrast must remain legible over photographs at all supported breakpoints.
- Avoid relying on colour alone to communicate state.

## 6. Verification and release discipline

The Pages workflow is the release gate for the public website. It must run Astro validation, build the static site, upload the Pages artifact and complete deployment successfully. A successful source commit or an unrelated repository CI workflow is not proof of website deployment.

Browser-level visual review is a separate task from CI. Do not claim visual QA unless the rendered site has actually been inspected at desktop and mobile widths, with keyboard navigation and reduced-motion behaviour checked.

### Automated browser acceptance

The Pages workflow now runs `tests/website/visual-smoke.mjs` against Astro's built static preview before deployment. It installs the pinned Playwright 1.66.1 runtime and Chromium, then checks:

- desktop and mobile layout overflow on the homepage and applications directory;
- desktop Explore and mobile Menu disclosures, ARIA state, Escape dismissal and focus restoration;
- internal Astro navigation and reinitialisation of navigation/accordion behaviour after page swaps;
- the six-item homepage accordion's exclusive state, `aria-expanded`, `aria-hidden` and `inert` behaviour;
- actual loading of the homepage hero and six industry photographs, plus the verified Why-page parallax background;
- reduced-motion behaviour for parallax, accordion transitions and the site-wide page fade;
- mobile parallax fallback and mobile-menu route navigation;
- visible photographer/source credits for the homepage hero, Why-page parallax and security-operations hero;
- uncaught browser runtime errors.

The workflow uploads desktop/mobile screenshots as `website-browser-qa-<run-id>`, including desktop/mobile home, Why, Applications, Roadmap, Security Operations and mobile accordion states (ten screenshots). A failed browser assertion blocks the Pages deployment. This automated suite is not a substitute for human visual judgement of typography, composition, crop quality or subtle rendering defects; screenshot inspection remains a separately recorded review.


The latest verified deployment before this documentation update was Pages workflow run `50042243958`, associated with commit `16ce6a3a67a2cbc65c648200a2117c4c7fb0109d`. That run completed Astro validation, static build, artifact upload and deployment successfully. Subsequent commits require their own deployment verification.

## 7. Change checklist

Before committing a website visual change:

- [ ] Confirm the change follows `IDENTITY.md` and does not create a competing palette.
- [ ] Update this asset register when stock photography is added, replaced or removed.
- [ ] Keep technical diagrams as diagrams; do not substitute decorative photography for precise models.
- [ ] Check responsive layouts and content overflow.
- [ ] Check keyboard operation, ARIA state, inert/hidden content and focus visibility.
- [ ] Check reduced-motion behaviour, including the site-wide page fade.
- [ ] Navigate between internal pages and verify that page scripts and navigation controls reinitialise after client-side swaps.
- [ ] Run `npm run check` and `npm run build` through the Pages workflow.
- [ ] Verify the latest Pages run before claiming deployment.
- [ ] Record browser visual QA separately and only when it has actually been performed.


## Browser acceptance implementation — 2026-12-19

Responsive, navigation, accessibility-state, reduced-motion, image-loading and runtime checks are automated in `tests/website/visual-smoke.mjs` and enforced before Pages deployment. Screenshot artifacts are retained for review. The previous browser artifact from #50419376475 has been inspected at desktop and mobile sizes; the overall hierarchy, contrast, typography, responsive composition and image-led industry layout are coherent. The refreshed ten-image artifact from Pages run [#50420799641](https://github.com/zharia/orun/actions/runs/50420799641) has been inspected. The desktop parallax viewport shows the verified transmission-tower photograph clearly; the homepage credit is legible; mobile Why and Applications layouts fit without horizontal overflow; the security-operations image credit is visible. The overall composition, hierarchy, contrast, crop and typography are coherent. Manual visual review is complete.


All three previously incomplete image-credit entries are now resolved. The homepage hero credits Taylor Vick, the security operations photograph credits imgix (the photographer account shown on its Unsplash source page), and the Why-page parallax image was replaced with a verified power-grid photograph by Maxim Tolchinskiy. Credits link to both photographer profiles and exact source pages. The image register and rendered pages are aligned.
