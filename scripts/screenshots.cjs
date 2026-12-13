// Development-only Playwright checks; no client framework is shipped.
const { chromium } = require('@playwright/test');
const fs = require('node:fs');
const assert = require('node:assert/strict');
(async () => {
  const base = (process.env.NIX_TRIX_PREVIEW || 'http://localhost:3187').replace(/\/$/, '');
  fs.mkdirSync('artifacts', { recursive: true });
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({ viewport: { width: 1280, height: 1000 } });
    const errors = [];
    let staticMode = false;
    page.on('pageerror', e => errors.push(e.message));
    await page.goto(base, { waitUntil: 'networkidle' });
    await page.screenshot({ path: 'artifacts/home-dark.png', fullPage: true });
    assert.ok(await page.locator('.card').count() > 0);
    staticMode = await page.locator('[data-static-search]').count() > 0;
    await page.locator('#q').fill('SQLite');
    await page.getByRole('button', { name: 'Search' }).click();
    await page.waitForFunction(() => document.querySelector('#results').textContent.includes('Results for'));
    assert.match(await page.locator('#results').innerText(), /Snapshot SQLite/);
    await page.goto(`${base}/trix/sandbox-writable-state`, { waitUntil: 'networkidle' });
    assert.match(await page.locator('#example-code').innerText(), /StateDirectory/);
    await page.screenshot({ path: 'artifacts/recipe-dark.png', fullPage: true });
    await page.locator('#theme').click();
    await page.reload({ waitUntil: 'networkidle' });
    assert.equal(await page.locator('html').getAttribute('data-theme'), 'light');
    await page.screenshot({ path: 'artifacts/recipe-light.png', fullPage: true });
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto(base, { waitUntil: 'networkidle' });
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    await page.screenshot({ path: 'artifacts/home-mobile-light.png', fullPage: true });
    await page.locator('#theme').click();
    await page.screenshot({ path: 'artifacts/home-mobile-dark.png', fullPage: true });
    await page.goto(`${base}/?q=zzzz-no-such-technique`);
    assert.ok(await page.getByText('No tricks found. Yet.').isVisible());
    await page.screenshot({ path: 'artifacts/empty-mobile.png', fullPage: true });
    const plain = await browser.newContext({ javaScriptEnabled: false });
    const nojs = await plain.newPage();
    await nojs.goto(`${base}/?q=SQLite`);
    assert.ok(await nojs.getByText('Snapshot SQLite before your backup runs', { exact: false }).isVisible());
    if (staticMode) { await nojs.locator('noscript p').waitFor({ state: 'visible' }); assert.match(await nojs.locator('noscript p').innerText(), /Search and filters need JavaScript/); }
    await plain.close();
    assert.deepEqual(errors, []);
    console.log('PASS: search, detail, theme persistence, mobile overflow, empty state, no-JS search. Captures in artifacts/.');
  } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exit(1); });
