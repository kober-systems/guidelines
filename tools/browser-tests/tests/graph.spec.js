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

test('hover highlights outgoing impact and direction changes it', async ({ page }) => {
  await page.goto('/generated.html');
  const widget = page.locator('rect.node').filter({ has: page.locator('title', { hasText: 'Name: Widget' }) });
  const box = await widget.boundingBox();
  const position = { x: box.width * 0.15, y: box.height * 0.15 };
  await widget.hover({ position });
  await expect(page.locator('.connection')).toHaveClass(/connection-highlight/);
  await expect(page.locator('.node-highlight')).toHaveCount(3);
  await page.selectOption('#impact-direction', 'used-by');
  // The mouse may move to the select; return to the node before asserting.
  await widget.hover({ position });
  await expect(page.locator('.connection')).not.toHaveClass(/connection-highlight/);
});

test('impact depth limits how far connections are highlighted', async ({ page }) => {
  // Use a chain long enough to distinguish one hop, two hops and all hops.
  // Keep the generated HTML and renderer; replace only its graph data.
  const graph = {
    nodes: [
      { name: 'Code', kind: 'root', parent: null, x: 0, y: 0, width: 500, height: 100 },
      ...['A', 'B', 'C', 'D'].map((name, i) => ({
        name, kind: 'class', parent: 0, x: i * 120, y: 20, width: 60, height: 60,
      })),
    ],
    edges: [1, 2, 3].map(source => ({ source, target: source + 1, kind: 'usage', problematic: [] })),
  };
  await page.route('**/generated.html', async route => {
    const response = await route.fetch();
    const html = await response.text();
    const replaced = html.replace(/(<script id="graph-data"[^>]*>)[\s\S]*?(<\/script>)/, `$1${JSON.stringify(graph)}$2`);
    expect(replaced).not.toBe(html);
    await route.fulfill({ response, body: replaced });
  });
  await page.goto('/generated.html');
  const depth = page.getByLabel('Impact depth:');
  const first = page.locator('ellipse.node').first();
  const highlightedNames = () => page.locator('.node-highlight').evaluateAll(
    nodes => nodes.map(node => node.__data__.name).sort()
  );
  const checkImpact = async (value, names, edgeCount) => {
    await depth.selectOption(value);
    const box = await first.boundingBox();
    await first.hover({ position: { x: box.width / 2, y: box.height * 0.2 } });
    await expect.poll(highlightedNames).toEqual(names);
    await expect(page.locator('.connection-highlight')).toHaveCount(edgeCount);
  };
  await checkImpact('1', ['A', 'B'], 1);
  await checkImpact('2', ['A', 'B', 'C'], 2);
  await checkImpact('all', ['A', 'B', 'C', 'D'], 3);
  await checkImpact('1', ['A', 'B'], 1);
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

