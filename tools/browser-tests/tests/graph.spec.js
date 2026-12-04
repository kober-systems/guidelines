const path = require('path');
const { test, expect } = require('@playwright/test');

test.beforeEach(async ({ page }) => {
  // The exported document references the CDN. Supply the same pinned D3 locally
  // so CI does not depend on network access when the browser loads the page.
  await page.route('https://cdn.jsdelivr.net/npm/d3@7', route => route.fulfill({
    path: path.join(__dirname, '../node_modules/d3/dist/d3.min.js'),
    contentType: 'application/javascript',
  }));
});

test('connection filters hide and restore the edge', async ({ page }) => {
  await page.goto('/generated.html');
  const edge = page.locator('.connection');
  const filter = page.getByLabel('EncodedIn');
  await expect(edge).toBeVisible();
  await filter.uncheck();
  await expect(edge).toBeHidden();
  await expect(page.locator('.connection-hit')).toBeHidden();
  await filter.check();
  await expect(edge).toBeVisible();
});

test('hovering a connection highlights its endpoints and shows its kind', async ({ page }) => {
  await page.goto('/generated.html');
  const edge = page.locator('.connection');
  const label = page.locator('.connection-label');
  await expect(label).toBeHidden();
  await page.locator('.connection-hit').hover();
  await expect(edge).toHaveClass(/connection-highlight/);
  await expect(page.locator('.node-highlight')).toHaveCount(2);
  const highlightedNames = await page.locator('.node-highlight').evaluateAll(
    nodes => nodes.map(node => node.__data__.name).sort()
  );
  expect(highlightedNames).toEqual(['Widget', 'widget.cpp']);
  await expect(label).toBeVisible();
  await expect(label).toHaveText('EncodedIn');

  await page.getByRole('heading', { name: 'Code graph' }).hover();
  await expect(edge).not.toHaveClass(/connection-highlight/);
  await expect(page.locator('.node-highlight')).toHaveCount(0);
  await expect(label).toBeHidden();
});

