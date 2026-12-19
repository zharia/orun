import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { chromium } from 'playwright';

const base = process.env.ORUN_PREVIEW_URL ?? 'http://127.0.0.1:4321/orun/';
const output = 'artifacts/website-visual-qa';
await mkdir(output, { recursive: true });

const browser = await chromium.launch({ headless: true });
const pageErrors = [];
const page = await browser.newPage({ viewport: { width: 1440, height: 1000 }, deviceScaleFactor: 1 });
page.on('pageerror', error => pageErrors.push(error.message));

const url = path => new URL(path, base).toString();
const noHorizontalOverflow = async (target, label) => {
  const dimensions = await target.evaluate(() => ({
    viewport: document.documentElement.clientWidth,
    content: document.documentElement.scrollWidth,
  }));
  assert.ok(dimensions.content <= dimensions.viewport + 1,
    `${label} overflows horizontally: ${JSON.stringify(dimensions)}`);
};

try {
  await page.goto(base, { waitUntil: 'networkidle' });
  await page.locator('main h1').waitFor();
  assert.match(await page.locator('main h1').innerText(), /computer/i);
  await noHorizontalOverflow(page, 'desktop homepage');

  // Desktop navigation: native disclosure state, Escape, focus restoration,
  // and reinitialisation after Astro swaps the document body.
  const explore = page.locator('.nav-explore > summary');
  await explore.click();
  await page.waitForFunction(() => document.querySelector('.nav-explore > summary')?.getAttribute('aria-expanded') === 'true');
  assert.equal(await explore.getAttribute('aria-expanded'), 'true');
  assert.equal(await page.locator('#explore-menu').isVisible(), true);
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => document.querySelector('.nav-explore > summary')?.getAttribute('aria-expanded') === 'false');
  assert.equal(await explore.getAttribute('aria-expanded'), 'false');
  assert.equal(await explore.evaluate(el => el === document.activeElement), true);
  await explore.click();
  await page.locator('#explore-menu a[href=\"/orun/why/\"]').click();
  await page.waitForURL('**/orun/why/');
  await page.locator('main h1').waitFor();
  assert.match(await page.locator('main h1').innerText(), /fragile/i);
  assert.equal(await page.locator('.nav-explore').evaluate(el => el.open), false);
  await page.locator('.nav-explore > summary').click();
  await page.waitForFunction(() => document.querySelector('.nav-explore > summary')?.getAttribute('aria-expanded') === 'true');
  assert.equal(await page.locator('.nav-explore > summary').getAttribute('aria-expanded'), 'true');
  await page.keyboard.press('Escape');
  await page.locator('.brand').first().click();
  await page.waitForURL('**/orun/');
  await page.locator('[data-image-accordion]').waitFor();

  // The six image panels are mutually exclusive, and collapsed links are inert.
  const items = page.locator('[data-image-accordion] .image-accordion-item');
  assert.equal(await items.count(), 6);
  assert.equal(await page.locator('.image-accordion-item.is-open').count(), 1);
  const first = items.nth(0);
  const second = items.nth(1);
  await second.locator('.image-accordion-toggle').click();
  assert.equal(await page.locator('.image-accordion-item.is-open').count(), 1);
  assert.equal(await second.locator('.image-accordion-toggle').getAttribute('aria-expanded'), 'true');
  assert.equal(await second.locator('.image-accordion-panel').getAttribute('aria-hidden'), 'false');
  assert.equal(await second.locator('.image-accordion-panel').evaluate(el => el.inert), false);
  assert.equal(await first.locator('.image-accordion-panel').evaluate(el => el.inert), true);
  await second.locator('.image-accordion-toggle').click();
  assert.equal(await page.locator('.image-accordion-item.is-open').count(), 0);
  await first.locator('.image-accordion-toggle').click();
  assert.equal(await page.locator('.image-accordion-item.is-open').count(), 1);

  // Verify the actual remote image resources used by the homepage hero and
  // industry accordion, rather than merely checking that img elements exist.
  const imageNodes = page.locator('.home-hero-visual img, .image-accordion-image img');
  for (let index = 0; index < await imageNodes.count(); index += 1) {
    const image = imageNodes.nth(index);
    await image.scrollIntoViewIfNeeded();
    await image.evaluate(img => img.decode().catch(() => undefined));
  }
  const images = await imageNodes.evaluateAll(nodes =>
    nodes.map(img => ({ src: img.currentSrc || img.src, loaded: img.complete && img.naturalWidth > 0 })));
  assert.equal(images.length, 7);
  assert.ok(images.every(image => image.loaded),
    `One or more homepage/industry photographs failed to load: ${JSON.stringify(images)}`);

  assert.match(await page.locator('.home-hero-visual .photo-credit').innerText(), /Taylor Vick.*Unsplash/i);
  await page.screenshot({ path: `${output}/home-desktop.png`, fullPage: true });
  await page.goto(url('/orun/why/'), { waitUntil: 'networkidle' });
  assert.match(await page.locator('main h1').innerText(), /fragile/i);
  assert.match(await page.locator('.parallax-credit').innerText(), /Maxim Tolchinskiy.*Unsplash/i);
  const parallaxBackground = await page.locator('.parallax-section')
    .evaluate(el => getComputedStyle(el).backgroundImage);
  assert.ok(parallaxBackground.includes('photo-1757612568240-365fc4c4834f'),
    `Unexpected Why-page parallax source: ${parallaxBackground}`);
  await page.waitForFunction(() => performance.getEntriesByType('resource')
    .some(entry => entry.name.includes('photo-1757612568240-365fc4c4834f')));
  await page.screenshot({ path: `${output}/why-desktop.png`, fullPage: true });
  await page.locator('.parallax-section').scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${output}/why-parallax-viewport.png` });
  await page.goto(url('/orun/security-operations/'), { waitUntil: 'networkidle' });
  assert.match(await page.locator('.hero-visual figcaption').innerText(), /imgix.*Unsplash/i);
  await page.screenshot({ path: `${output}/security-operations-desktop.png`, fullPage: true });
  await page.goto(url('/orun/applications/'), { waitUntil: 'networkidle' });
  assert.match(await page.locator('main h1').innerText(), /industr/i);
  await page.screenshot({ path: `${output}/applications-desktop.png`, fullPage: true });
  await page.goto(url('/orun/roadmap/'), { waitUntil: 'networkidle' });
  assert.match(await page.locator('main h1').innerText(), /progress/i);
  await page.screenshot({ path: `${output}/roadmap-desktop.png`, fullPage: true });

  // A reduced-motion preference must disable fixed parallax and accordion motion.
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto(url('/orun/why/'), { waitUntil: 'networkidle' });
  const attachment = await page.locator('.parallax-section').evaluate(el => getComputedStyle(el).backgroundAttachment);
  assert.equal(attachment, 'scroll');
  const fadeDuration = await page.evaluate(() =>
    getComputedStyle(document.documentElement, '::view-transition-new(root)').animationDuration);
  const fadeMilliseconds = Number.parseFloat(fadeDuration) * (fadeDuration.includes('ms') ? 1 : 1000);
  assert.ok(fadeMilliseconds <= 1,
    `Site-wide page transition ignores reduced motion: ${fadeDuration}`);
  await page.goto(base, { waitUntil: 'networkidle' });
  const accordionTransition = await page.locator('.image-accordion-item').first()
    .evaluate(el => getComputedStyle(el).transitionDuration);
  assert.ok(accordionTransition.split(',').every(value => Number.parseFloat(value) === 0),
    `Accordion motion remains enabled under reduced motion: ${accordionTransition}`);

  // Mobile disclosure and layout checks.
  const mobile = await browser.newPage({
    viewport: { width: 390, height: 844 },
    deviceScaleFactor: 1,
    isMobile: true,
    hasTouch: true,
  });
  mobile.on('pageerror', error => pageErrors.push(error.message));
  await mobile.goto(base, { waitUntil: 'networkidle' });
  await noHorizontalOverflow(mobile, 'mobile homepage');
  await mobile.screenshot({ path: `${output}/home-mobile.png`, fullPage: true });
  const menu = mobile.locator('.mobile-nav > summary');
  await menu.click();
  await mobile.waitForFunction(() => document.querySelector('.mobile-nav > summary')?.getAttribute('aria-expanded') === 'true');
  assert.equal(await menu.getAttribute('aria-expanded'), 'true');
  assert.equal(await mobile.locator('#mobile-menu').isVisible(), true);
  await mobile.keyboard.press('Escape');
  await mobile.waitForFunction(() => document.querySelector('.mobile-nav > summary')?.getAttribute('aria-expanded') === 'false');
  assert.equal(await menu.getAttribute('aria-expanded'), 'false');
  assert.equal(await menu.evaluate(el => el === document.activeElement), true);
  await menu.click();
  await mobile.waitForFunction(() => document.querySelector('.mobile-nav > summary')?.getAttribute('aria-expanded') === 'true');
  await mobile.locator('#mobile-menu a[href="/orun/applications/"]').click();
  await mobile.waitForURL('**/orun/applications/');
  assert.equal(await mobile.locator('.mobile-nav').evaluate(el => el.open), false);

  await mobile.goto(url('/orun/applications/'), { waitUntil: 'networkidle' });
  await noHorizontalOverflow(mobile, 'mobile applications directory');
  await mobile.screenshot({ path: `${output}/applications-mobile.png`, fullPage: true });
  await mobile.goto(url('/orun/why/'), { waitUntil: 'networkidle' });
  const mobileParallax = await mobile.locator('.parallax-section')
    .evaluate(el => getComputedStyle(el).backgroundAttachment);
  assert.equal(mobileParallax, 'scroll');
  await mobile.screenshot({ path: `${output}/why-mobile.png`, fullPage: true });
  await mobile.goto(base, { waitUntil: 'networkidle' });
  const mobileItems = mobile.locator('[data-image-accordion] .image-accordion-item');
  await mobileItems.nth(1).locator('.image-accordion-toggle').click();
  assert.equal(await mobileItems.nth(1).locator('.image-accordion-toggle').getAttribute('aria-expanded'), 'true');
  assert.equal(await mobileItems.nth(0).locator('.image-accordion-panel').evaluate(el => el.inert), true);
  await mobile.screenshot({ path: `${output}/accordion-mobile.png`, fullPage: true });
  await mobile.close();

  assert.deepEqual(pageErrors, [], `Browser runtime errors: ${pageErrors.join('; ')}`);
  console.log(JSON.stringify({
    status: 'passed',
    checks: [
      'desktop navigation disclosure, Escape and focus restoration',
      'Astro page navigation and route rendering',
      'six-image accordion exclusivity, ARIA state and inert collapsed panels',
      'homepage and industry image loading',
      'desktop and mobile horizontal-overflow checks',
      'mobile navigation disclosure and Escape',
      'reduced-motion parallax and accordion behaviour',
      'browser runtime error collection',
    ],
    screenshots: 10,
  }, null, 2));
} finally {
  await browser.close();
}
