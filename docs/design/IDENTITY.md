# Ọ̀run Design Identity Specification

> **The computer is no longer a place.**
>
> **Design principle: Light-weight, elegant power.**
>
> **Visual doctrine: An instrument, not a toy. Craftsmanship without ornament.**

- Status: Approved design direction; implementation is not implied.
- Scope: Project identity, visual language, interface styling, material direction and design quality criteria.
- Canonical human-facing name: **Ọ̀run**.
- Technical identifier: `orun`.

This document is the authoritative design identity specification for Ọ̀run. Product interfaces, project websites, documentation illustrations, desktop presentation, wallpapers, icons and future branded artefacts should derive from it. It defines a coherent visual system without prescribing an unbuilt desktop shell or overriding the project's technical architecture.

---

## 1. Identity and proposition

Ọ̀run is a persistent computational entity whose identity, state and capabilities are not bound to one physical machine. Its physical execution substrate may change while the computer remains itself.

The identity must therefore communicate continuity, agency, precision and considered engineering. It should feel like a beautifully made instrument: capable, dependable, tactile in its material sensibility and exact in its operation.

The design is not an attempt to make computing look futuristic. Nor is it a nostalgic imitation of analogue equipment. It brings the quality of instrument-making into a contemporary computational environment.

### 1.1 Brand attributes

| Attribute | Meaning in the design |
|---|---|
| Precise | Deliberate geometry, alignment, spacing and interaction feedback |
| Crafted | Material quality, controlled transitions, consistent detail |
| Composed | Dark, quiet surfaces; no gratuitous visual noise |
| Capable | Information-dense when needed; functional hierarchy takes precedence |
| Individual | Figured wood and a distinctive deep-Azure identity |
| Enduring | Avoids transient visual fashions and fashionable effects |
| Approachable | Clear labels, legible typography and familiar interaction conventions |

### 1.2 The central metaphor: instrument

An instrument is made to be used. Its beauty emerges from the quality of its construction, the clarity of its controls and the confidence of its operation.

Apply this metaphor through:
- exact alignment and repeatable spacing;
- meaningful divisions between functional regions;
- restrained material changes;
- carefully differentiated active, inactive and disabled states;
- legible technical information;
- purposeful, immediate feedback.

Do not literalise the metaphor with decorative gauges, knobs, dials, cockpit layouts, faux calibration marks or engraved ornament. A control mark is justified by function, not by atmosphere.

### 1.3 Experience statement

The experience should feel composed and immediate. It should not demand attention merely to demonstrate that it has a visual identity. The system recedes when the user is working and becomes clear and informative when the user needs to act.

The target is not minimalism for its own sake. Information density is welcome when it improves capability and comprehension. Empty space is not a substitute for hierarchy.

---

## 2. Visual principles

These principles govern all visual decisions, in descending order of importance.

1. **Function before decoration.** Every visual element must support identity, comprehension, state or action.
2. **Precision before softness.** Geometry is predominantly rectilinear. Rounded corners are barely perceptible.
3. **Darkness with depth.** Applications and working surfaces are dark, not bright Azure canvases.
4. **Azure with restraint.** Deep Azure is the signature; light Azure is a controlled highlight.
5. **Material with purpose.** Wood introduces organic character in selected identity surfaces, not as a universal UI texture.
6. **Hierarchy through composition.** Prefer spacing, alignment, tonal separation and fine boundaries over piles of cards and shadows.
7. **Consistency without monotony.** Reuse tokens and patterns, but let the content and task determine layout.
8. **Legibility is non-negotiable.** Contrast, typography and state communication outrank decorative fidelity.
9. **Contemporary, not futuristic.** No sci-fi tropes, neon effects or gratuitous technical ornament.
10. **Respect the host environment.** The current desktop is COSMIC. Apply the identity through supported configuration, themes and assets; do not imply that Ọ̀run requires a replacement shell or window manager.

---

## 3. Colour system

### 3.1 Canonical palette

The following five colours are the supplied canonical palette. Their names and values must not be casually changed.

| Token | Name | HEX | Intended role |
|---|---|---:|---|
| `--steel-azure` | Steel Azure | `#084386` | Signature Azure; identity, selected emphasis and structural accents |
| `--cool-horizon` | Cool Horizon | `#64A6F7` | Rare highlight; focus, key interaction and restrained illumination |
| `--steel-azure-2` | Steel Azure 2 | `#0B4587` | Original secondary Azure; legacy palette token pending formal palette decision |
| `--ink-black` | Ink Black | `#020A13` | Deepest working surface and dark foundation |
| `--white` | White | `#FFFFFF` | Primary high-contrast text and essential foreground detail |

Reference values supplied with the palette:
- Steel Azure: `hsla(212, 89%, 28%, 1)` / `rgba(8, 67, 134, 1)`.
- Cool Horizon: `hsla(213, 90%, 68%, 1)` / `rgba(100, 166, 247, 1)`.
- Steel Azure 2: `hsla(212, 85%, 29%, 1)` / `rgba(11, 69, 135, 1)`.
- Ink Black: `hsla(212, 81%, 4%, 1)` / `rgba(2, 10, 19, 1)`.
- White: `hsla(0, 0%, 100%, 1)` / `rgba(255, 255, 255, 1)`.

### 3.2 Proposed Navy direction

A deep Navy, `#071B2D`, has been proposed as the structural dark-blue surface colour, replacing the near-duplicate role currently occupied by Steel Azure 2. This better separates the identity accent from the application environment: Steel Azure remains the recognisable signature, while Navy provides a darker blue foundation for panels and application chrome.

**Decision status:** proposed design direction, not yet a formally ratified change to the canonical five-colour palette. Until that decision is recorded, treat `#071B2D` as a proposed derived surface token—not as a sixth canonical brand colour and not as permission to delete or rename Steel Azure 2.

Suggested semantic token if adopted:
- `--orun-navy: #071B2D` — dark structural surfaces, panel chrome and secondary dark fields.

### 3.3 Colour hierarchy and proportion

The overall environment is predominantly dark.

- Ink Black and, subject to validation, Navy form the majority of application and system surfaces.
- Steel Azure provides recognisable identity and selected structural emphasis. It is not a general-purpose background for large bright panels.
- Cool Horizon is scarce. Reserve it for focus, active selection, key affordances and small high-value highlights.
- White is used for legible content, not as a large surface colour.
- Wood tones belong to photographic/material assets and do not expand the brand palette.

Do not flood the interface with bright blue. Do not use Cool Horizon as a large-area background. Do not introduce amber, gold, purple, teal or arbitrary accent colours as competing brand colours.

### 3.4 Derived interface colours

Implementations may derive hover, pressed, disabled, subtle-border and translucent states from canonical colours. Such values are functional derivatives, not new brand colours. Document the derivation and use semantic tokens rather than scattering literal hex values through stylesheets.

Never assume that a visually pleasing combination is accessible. Validate text, icon, focus and state contrast against the actual rendered surface, including translucency. Use recognised contrast criteria as a baseline and test the real UI at normal and high-DPI scaling.

### 3.5 Gradients

Gradients are optional and subordinate. They may create restrained depth or a material transition between dark fields. They must not become the identity itself.

Avoid:
- large bright-blue gradients;
- ubiquitous gradient buttons;
- neon or bloom effects;
- gradients used to disguise weak hierarchy;
- multiple competing gradient directions in one view.

Prefer solid dark surfaces and subtle, intentional tonal transitions.

---

## 4. Material identity

### 4.1 Primary material: dark figured walnut

Dark figured walnut is the defining organic material. It introduces warmth, individuality and evidence of natural growth into an otherwise precise computational environment.

Desired characteristics:
- deep, almost-black walnut base;
- expressive, naturally varied figure and grain;
- dark satin finish rather than glossy lacquer;
- realistic grain scale and direction;
- restrained highlights that reveal the figure without making it look wet or metallic.

The grain must be genuine-looking and non-repetitive. Avoid obvious tiled textures, synthetic wood patterns, rustic planks, cabin aesthetics and generic brown wallpaper.

### 4.2 Secondary material explorations

Macassar ebony and deep Azure-dyed figured maple may be explored as secondary material references. They are not required materials and must not displace dark walnut as the principal organic expression without a deliberate identity revision.

### 4.3 Azure structural material

Deep Azure may be rendered with the visual character of finely finished, anodised or machined metal. This is a material reference, not a requirement to add metallic gradients or reflective chrome to UI components.

The finish should be composed, dark and precise. Avoid bright chrome, brushed-metal clichés and excessive specular highlights.

### 4.4 Material transitions

A recurring identity motif is the meeting of figured wood and deep Azure through a precise boundary: a clean seam, a narrow inset, or a controlled change of plane.

Use this motif selectively in:
- desktop wallpaper and identity artwork;
- brand presentation and launch imagery;
- selected product surfaces where a material expression is appropriate.

Do not apply woodgrain to every panel, button, menu, terminal or content canvas. The working interface remains a dark, quiet instrument; the wood is an expressive counterpoint.

---

## 5. Geometry, shape and corner policy

**Near-square geometry is a defining requirement, not a minor preference.**

Rounded corners must be barely perceptible. The visual language is rectilinear, controlled and exact.

| Component | Corner treatment |
|---|---|
| Application windows | Square or 1–2 px radius; never visibly pillowed |
| Menus and popovers | Square or 1–2 px radius |
| Dialogs | Match application windows |
| Buttons | Square by default; 0–2 px maximum |
| Text inputs and search fields | Square or 1–2 px |
| Tooltips | Square or 1–2 px |
| Selection regions | Square-edged |
| Dock and launcher items | Native icon silhouette; avoid enclosing rounded tiles |
| Progress bars and indicators | Rectilinear geometry |
| Large cards, if genuinely needed | Square or 1–2 px; do not use cards as a default layout primitive |

These are maximum visual targets, not a mandate to round every element by two pixels. A zero-radius edge is preferred where the platform permits it and the result remains visually sound. Native application artwork and inherently circular status indicators retain their natural geometry.

Avoid:
- large-radius cards;
- pill-shaped buttons and selection backgrounds;
- rounded window frames;
- soft bubbly controls;
- excessive nested containers.

Do not fight platform accessibility or usability requirements merely to force square corners. Where the host toolkit imposes a radius, use its smallest supported value and record the limitation.

---

## 6. Layout and composition

### 6.1 Structural hierarchy

Use clear layers with distinct jobs:
1. desktop/environment;
2. system chrome and persistent controls;
3. application frame and title region;
4. task/content surface;
5. transient menus, dialogs and notifications.

Layering should be legible without excessive elevation. Separate regions through tonal contrast, spacing, alignment and fine boundaries before resorting to shadows.

### 6.2 Density

The design must support serious work. Do not make interfaces artificially sparse to appear premium. Use compact, consistent spacing where information density is appropriate, while preserving readable line length, clear grouping and adequate target sizes.

### 6.3 Alignment

- Align related controls and text to consistent edges.
- Use a repeatable spacing scale.
- Keep title bars, content insets, labels and control baselines deliberate.
- Avoid arbitrary offsets and inconsistent icon/text alignment.
- Prefer stable columns and clear grouping in settings and technical interfaces.

### 6.4 Borders and separators

Use fine, low-contrast boundaries to distinguish adjacent dark surfaces. Azure boundaries may be used for active or important edges, but should not outline every component in bright blue.

Borders should clarify structure, not create a wireframe effect.

### 6.5 Shadows and elevation

Use elevation sparingly and only when it communicates overlap or transient priority. Avoid large soft shadows, floating-card stacks and decorative depth. Dark tonal separation and precise edge treatment are preferred.

---

## 7. Interface surfaces and components

### 7.1 Applications

Applications are predominantly dark. The working canvas should be Ink Black, Navy (if ratified), or a restrained derived dark surface.

Content areas should be calm and readable. Do not place wood textures behind code, documents, data, settings or other working content.

### 7.2 System panel and top bar

The persistent system panel should be dark, compact and carefully aligned. Use Steel Azure for identity or selected emphasis, not as a broad luminous band. Status indicators should be legible at a glance and should not compete with application content.

### 7.3 Launcher and application menu

The launcher should be fast to scan and structurally clear:
- dark surface;
- restrained dividers;
- compact category and application rows;
- consistent icon sizing and alignment;
- clear selected/focused state;
- no unnecessary card grid or rounded tile treatment.

### 7.4 Dock and task switching

Use native application icon silhouettes. Avoid decorative containers around every icon. Active, running and focused states must be distinguishable without relying on colour alone.

### 7.5 Dialogs, menus and popovers

Transient surfaces should feel like precise extensions of the underlying application, not floating consumer widgets. Keep their geometry square, hierarchy clear and shadows restrained. Their visual priority must reflect their actual interaction priority.

### 7.6 Inputs and controls

Controls should be compact, legible and predictable. Use consistent heights, baselines, focus indication and disabled states. Focus must be unmistakable, but should not become a large luminous halo.

### 7.7 Notifications and status

Use clear severity and state distinctions. Communicate important changes with text or iconography as well as colour. Avoid decorative notification cards, excessive animation and ambiguous glowing dots.

### 7.8 Terminals and technical applications

Technical applications may use monospaced typography and denser information layouts. Keep chrome subordinate to the work. Terminal content should not be stylised into a fictional command interface; actual status and commands must remain truthful.

---

## 8. Typography

Typography should be contemporary, highly legible and unselfconscious. The interface is not a science-fiction prop.

### 8.1 Roles

- **Display/identity:** a restrained, well-drawn sans-serif with enough character to carry the wordmark.
- **Interface:** a highly legible sans-serif suitable for sustained use.
- **Technical:** a readable monospaced face for terminals, code, identifiers and structured values.
- **Numerical/status:** tabular numerals where alignment or comparison matters.

### 8.2 Rules

- Prefer clarity and consistent metrics over novelty.
- Use a small, coherent type scale.
- Distinguish hierarchy with weight, size and spacing rather than excessive colour.
- Keep labels concise and sentence case by default.
- Use uppercase sparingly for short technical section labels, not whole paragraphs.
- Avoid ultra-light weights on dark surfaces.
- Avoid futuristic, stencil, pseudo-industrial and overly geometric novelty typefaces.
- Verify support for Ọ̀, ̀ and all required diacritics; the canonical name must render correctly.

No single typeface is mandated by this specification. Typeface selection must consider availability, licensing, hinting, language coverage and rendering quality on the supported platform.

---

## 9. Iconography and marks

### 9.1 Icon system

Icons should be recognisable, consistent and functional. Prefer a coherent family with consistent stroke weight, optical sizing and corner construction.

- Use filled forms where they improve recognition at small sizes.
- Avoid mixing unrelated icon families.
- Do not use glow, gradients or elaborate outlines to make ordinary icons appear branded.
- Preserve native application identity where appropriate.
- Use Cool Horizon or Steel Azure selectively for active or important states.

### 9.2 Ọ̀run wordmark

The canonical spelling is **Ọ̀run**. The diacritics are part of the name and must not be omitted in human-facing brand material.

Use `orun` for technical identifiers, paths, package names and contexts where Unicode support is unreliable. Do not silently substitute the ASCII spelling in the wordmark.

The wordmark should be clean, confident and legible. Do not invent an official logo geometry, clear-space measurement or trademark treatment in the absence of an approved master artwork file.

### 9.3 Symbol development

Any future symbol should express continuity of identity across changing embodiment, or the instrument/material language, without defaulting to generic orbit rings, planets, circuit traces, neural networks or stock “AI” motifs. A symbol must work at small sizes and in monochrome before decorative treatments are considered.

---

## 10. Desktop environment and wallpaper

### 10.1 Current platform constraint

The current desktop environment is COSMIC. The design identity is to be applied through supported COSMIC configuration, themes, wallpaper, icons and application-level styling. This specification does not authorise replacing COSMIC, introducing a custom shell, changing window-manager architecture or building a new desktop framework.

Platform capabilities must be inspected before implementation. Do not document unsupported theme variables or claim a component is themed when the host does not expose that surface.

### 10.2 Wallpaper direction

The primary desktop wallpaper should use expressive dark figured walnut as its organic field, with a composed deep-Azure/Navy material transition. The transition may be asymmetric and architectural rather than a centred gradient.

Wallpaper requirements:
- high-quality, realistic material rendering;
- dark overall value range;
- natural, non-repeating wood figure;
- sufficient quiet regions for desktop icons and window placement;
- no text, slogans, logos, interface mock-ups or decorative circuitry;
- no bright Azure expanse;
- no competing ornamental pattern.

The wallpaper must support the interface rather than compete with it. Applications remain visually dominant when open.

### 10.3 Panel and launcher

Keep the COSMIC panel and launcher dark, compact and precise. Use the smallest supported corner radii. Avoid bright blue pills, oversized selection capsules and excessive rounded tiles.

---

## 11. Motion and interaction

Motion is functional feedback, not spectacle.

- Prefer short, purposeful transitions.
- Use motion to communicate focus, opening, closing, selection and state change.
- Avoid pulsing, breathing, perpetual movement, parallax and theatrical easing.
- Avoid delaying an interaction merely to show an animation.
- Respect system reduced-motion preferences.
- Ensure state changes remain understandable without animation.

Interaction feedback should be immediate and precise. Hover, focus, pressed, selected, disabled, loading and error states must be distinguishable. Keyboard focus must remain visible and accessible.

---

## 12. Accessibility and usability

The instrument metaphor must never become an excuse for poor usability.

- Meet recognised text and non-text contrast guidance.
- Do not encode meaning through colour alone.
- Preserve keyboard navigation and visible focus.
- Respect text scaling and high-DPI display settings.
- Maintain sufficient target sizes even when visual chrome is compact.
- Support reduced motion.
- Test diacritics and Unicode rendering.
- Ensure icons have accessible names where they are interactive or convey information.
- Validate real rendered surfaces, not merely palette swatches.

Where a stylistic choice conflicts with accessibility or platform usability, preserve usability and adapt the styling.

---

## 13. Photography, illustration and image direction

Use material photography and illustration that feel tactile, exact and composed.

Preferred subjects:
- close, expressive views of dark figured walnut;
- deep Azure finished surfaces;
- the junction between organic wood and precise machined material;
- carefully lit material studies with controlled reflections.

Avoid:
- generic technology stock photography;
- glowing circuit boards and blue data tunnels;
- abstract network spheres and particle fields;
- generic folded-space or interference patterns;
- rustic timber and cabin interiors;
- gratuitous retro hi-fi or aircraft cockpit imagery;
- fake grain overlays and repetitive texture tiles.

Image compositions should leave room for interface content where they serve as wallpaper or backgrounds.

---

## 14. Voice and written identity

The visual identity is complemented by a clear, composed written voice.

- Be direct, precise and technically honest.
- Prefer concrete statements to inflated claims.
- Distinguish current capability from aspiration.
- Avoid breathless futurism, marketing superlatives and pseudo-mystical technical language.
- Use the canonical name and spelling consistently.
- Preserve the project tagline: **“The computer is no longer a place.”**

The project's conceptual ambition may be bold; its claims must remain evidence-based.

---

## 15. Design tokens and implementation guidance

Implementations should centralise semantic tokens. The following is a conceptual token map, not a claim that a particular toolkit or theme format already supports these names.

| Semantic token | Source / intended use |
|---|---|
| `color.brand.azure` | Steel Azure `#084386` |
| `color.brand.azure-highlight` | Cool Horizon `#64A6F7` |
| `color.surface.deep` | Ink Black `#020A13` |
| `color.surface.navy-proposed` | Proposed Navy `#071B2D`, pending ratification |
| `color.text.primary` | White `#FFFFFF` or accessible derived foreground |
| `color.border.subtle` | Derived low-contrast boundary |
| `color.border.active` | Steel Azure or derived accessible active boundary |
| `color.focus` | Cool Horizon, adjusted only where contrast requires |
| `radius.default` | 0–2 px; square preferred |
| `shadow.transient` | Restrained, functional elevation only |
| `material.wallpaper.primary` | Dark figured walnut |
| `material.structure.primary` | Deep Azure; Navy if ratified |

Implementation rules:
1. Keep tokens centralised and named by semantic role.
2. Do not duplicate literal colours or radii across unrelated stylesheets.
3. Record any platform-specific mapping between semantic tokens and actual theme variables.
4. Do not create unsupported COSMIC configuration keys.
5. Do not modify the host desktop architecture to satisfy a cosmetic preference.
6. Keep wallpaper and brand assets separate from application content surfaces.
7. Validate contrast, scaling and corner treatment on the actual supported display stack.

---

## 16. Design review checklist

A design is conformant when the following can be answered affirmatively:

### Identity
- [ ] Uses the canonical human-facing name Ọ̀run with correct diacritics.
- [ ] Expresses precision, craftsmanship, composure and capability.
- [ ] Feels like a contemporary instrument, not a toy or a fictional cockpit.
- [ ] Avoids generic technology and sci-fi visual tropes.

### Colour
- [ ] Preserves the canonical palette values and names.
- [ ] Uses dark surfaces as the dominant application environment.
- [ ] Keeps Cool Horizon scarce and purposeful.
- [ ] Does not introduce unapproved competing brand colours.
- [ ] Treats Navy `#071B2D` as proposed until formally ratified.

### Geometry and layout
- [ ] Uses square or barely rounded corners (0–2 px target).
- [ ] Avoids pills, bubbly controls and rounded-card layouts.
- [ ] Uses alignment, spacing and fine boundaries to establish hierarchy.
- [ ] Keeps information density appropriate to the task.
- [ ] Uses shadows only where they communicate real elevation.

### Material
- [ ] Uses dark figured walnut as the primary organic material expression.
- [ ] Keeps wood textures out of ordinary working canvases.
- [ ] Uses deep Azure structural details with restraint.
- [ ] Avoids rustic, repetitive or synthetic material treatments.

### Interaction and accessibility
- [ ] Provides clear focus and state feedback.
- [ ] Remains usable without colour or motion cues alone.
- [ ] Respects keyboard access, scaling and reduced motion.
- [ ] Maintains readable contrast on actual surfaces.

### Platform integrity
- [ ] Works with the current COSMIC desktop and supported theme mechanisms.
- [ ] Does not imply that a visual concept is implemented when it is not.
- [ ] Does not introduce a replacement shell or window manager as a styling shortcut.

---

## 17. Non-goals and prohibited shortcuts

The following are explicitly outside the identity:

- bright-blue application canvases;
- pervasive Cool Horizon backgrounds;
- large rounded corners, pills and soft card-heavy layouts;
- woodgrain on every UI surface;
- rustic or cabin-inspired visual styling;
- generic neon cyberpunk, glowing circuitry or sci-fi dashboards;
- decorative dials, knobs, gauges and cockpit instrumentation;
- excessive gradients, bloom, blur and shadow;
- arbitrary accent colours and unratified palette expansions;
- novelty typefaces that compromise legibility;
- visual minimalism that removes useful information;
- a custom shell or window manager justified solely by the design direction.

---

## 18. Governance and evolution

This document is the design authority until superseded by an explicit revision.

A proposed change to the canonical palette, material hierarchy, corner policy, typography direction or core visual metaphor must:
1. state the reason for change;
2. show the effect on the whole identity, not one isolated screen;
3. check accessibility and implementation feasibility;
4. distinguish a proposed direction from an approved decision;
5. update this document and any implementation tokens together.

The Navy proposal is deliberately recorded as proposed, preserving the original five-colour palette until a formal decision is made. Likewise, no typeface, logo master, COSMIC theme implementation or asset bundle is declared complete merely by this specification.

**The final test:** Ọ̀run should look and feel like a carefully made instrument—dark, precise, individual and quietly capable. Its craft should be evident in the details, never announced by ornament.


---

## 19. Redox guest application

The host desktop and the Redox guest desktop are separate implementation targets. COSMIC is the current host desktop; the Redox x86-64 desktop image uses Orbital and OrbUtils. COSMIC theme configuration does not style Orbital. The Redox-specific implementation and acceptance contract is maintained in [Redox guest visual identity implementation](REDOX_GUEST_BRANDING.md).

Apply the same semantic palette and material direction to the guest through supported Orbital/OrbUtils source configuration, image assets and application-specific theme mechanisms. Do not claim a global theme exists where the upstream component hard-codes its own colours. Any such component must be patched against a pinned upstream source revision or left explicitly identified as not yet themed. The desktop wallpaper must be a real, lossless Ọ̀run asset installed at the path consumed by OrbUtils; a palette manifest alone is not a wallpaper implementation.
