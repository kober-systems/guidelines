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

test('generated page renders the graph without script errors', async ({ page }) => {
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.goto('/generated.html');
  await expect(page.locator('svg[aria-label="Zoomable code graph"]')).toBeVisible();
  await expect(page.locator('svg text', { hasText: /^Widget$/ })).toHaveCount(1);
  await expect(page.locator('svg text', { hasText: 'run' })).toHaveCount(1);
  await expect(page.locator('.connection')).toHaveCount(1);
  await expect.poll(() => page.locator('rect.node').first().evaluate(node => node.__data__.name)).toBe('Widget');
  expect(errors).toEqual([]);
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

test('node hover info includes name, kind and connection counts', async ({ page }) => {
  await page.goto('/generated.html');
  const widget = page.locator('rect.node').first();
  await expect.poll(() => widget.evaluate(node => node.__data__.name)).toBe('Widget');
  const box = await widget.boundingBox();
  await widget.hover({ position: { x: box.width * 0.15, y: box.height * 0.15 } });
  // SVG title elements provide the browser's native hover tooltip.
  await expect(widget.locator('title')).toHaveText('Name: Widget\nKind: class\nIncoming connections: 0\nOutgoing connections: 1');

  const file = page.locator('ellipse.node').filter({ has: page.locator('title', { hasText: 'Name: widget.cpp' }) });
  const fileBox = await file.boundingBox();
  await file.hover({ position: { x: fileBox.width / 2, y: fileBox.height * 0.25 } });
  await expect(file.locator('title')).toHaveText('Name: widget.cpp\nKind: file\nIncoming connections: 1\nOutgoing connections: 0');
});

test('hover highlights outgoing impact and direction changes it', async ({ page }) => {
  await page.goto('/generated.html');
  const widget = page.locator('rect.node').first();
  await expect.poll(() => widget.evaluate(node => node.__data__.name)).toBe('Widget');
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

test('impact direction highlights outgoing or incoming connections', async ({ page }) => {
  const graph = {
    nodes: [
      { name: 'Code', kind: 'root', parent: null, x: 0, y: 0, width: 400, height: 100 },
      ...['A', 'B', 'C'].map((name, i) => ({
        name, kind: 'class', parent: 0, x: i * 120, y: 20, width: 60, height: 60,
      })),
    ],
    edges: [1, 2].map(source => ({ source, target: source + 1, kind: 'usage', problematic: [] })),
  };
  await page.route('**/generated.html', async route => {
    const response = await route.fetch();
    const html = await response.text();
    const replaced = html.replace(/(<script id="graph-data"[^>]*>)[\s\S]*?(<\/script>)/, `$1${JSON.stringify(graph)}$2`);
    expect(replaced).not.toBe(html);
    await route.fulfill({ response, body: replaced });
  });
  await page.goto('/generated.html');
  const direction = page.getByLabel('Impact direction:');
  const middle = page.locator('ellipse.node').nth(1);
  await expect.poll(() => middle.evaluate(node => node.__data__.name)).toBe('B');
  const highlightedNames = () => page.locator('.node-highlight').evaluateAll(
    nodes => nodes.map(node => node.__data__.name).sort()
  );
  const highlightedSources = () => page.locator('.connection-highlight').evaluateAll(
    edges => edges.map(edge => edge.__data__.source).sort()
  );
  const checkImpact = async (names, sources) => {
    const box = await middle.boundingBox();
    await middle.hover({ position: { x: box.width / 2, y: box.height * 0.2 } });
    await expect.poll(highlightedNames).toEqual(names);
    await expect.poll(highlightedSources).toEqual(sources);
  };
  await expect(direction).toHaveValue('using');
  await checkImpact(['B', 'C'], [2]);
  await direction.selectOption('used-by');
  await checkImpact(['A', 'B'], [1]);
  await direction.selectOption('using');
  await checkImpact(['B', 'C'], [2]);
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

test('child depth limits highlighted descendants and their connections', async ({ page }) => {
  const graph = {
    nodes: [
      { name: 'Code', kind: 'root', parent: null, x: 0, y: 0, width: 800, height: 400 },
      { name: 'Group', kind: 'class', parent: 0, x: 20, y: 20, width: 350, height: 350 },
      { name: 'Child', kind: 'class', parent: 1, x: 60, y: 60, width: 250, height: 250 },
      { name: 'Grandchild', kind: 'function', parent: 2, x: 110, y: 110, width: 80, height: 80 },
      ...['Target 0', 'Target 1', 'Target 2'].map((name, i) => ({
        name, kind: 'file', parent: 0, x: 500 + i * 90, y: 200, width: 60, height: 60,
      })),
    ],
    edges: [1, 2, 3].map((source, i) => ({ source, target: i + 4, kind: 'usage', problematic: [] })),
  };
  await page.route('**/generated.html', async route => {
    const response = await route.fetch();
    const html = await response.text();
    const replaced = html.replace(/(<script id="graph-data"[^>]*>)[\s\S]*?(<\/script>)/, `$1${JSON.stringify(graph)}$2`);
    expect(replaced).not.toBe(html);
    await route.fulfill({ response, body: replaced });
  });
  await page.goto('/generated.html');
  const depth = page.getByLabel('Child depth:');
  // The fixture puts Group first among the nodes with children.
  const group = page.locator('rect.node').first();
  await expect.poll(() => group.evaluate(node => node.__data__.name)).toBe('Group');
  const highlightedNames = () => page.locator('.node-highlight').evaluateAll(
    nodes => nodes.map(node => node.__data__.name).sort()
  );
  const highlightedSources = () => page.locator('.connection-highlight').evaluateAll(
    edges => edges.map(edge => edge.__data__.source).sort()
  );
  const checkDepth = async (value, names, sources) => {
    await depth.selectOption(value);
    const box = await group.boundingBox();
    await group.hover({ position: { x: box.width * 0.05, y: box.height * 0.05 } });
    await expect.poll(highlightedNames).toEqual(names);
    await expect.poll(highlightedSources).toEqual(sources);
  };
  await checkDepth('0', ['Group', 'Target 0'], [1]);
  await checkDepth('1', ['Child', 'Group', 'Target 0', 'Target 1'], [1, 2]);
  await checkDepth('2', ['Child', 'Grandchild', 'Group', 'Target 0', 'Target 1', 'Target 2'], [1, 2, 3]);
  await checkDepth('all', ['Child', 'Grandchild', 'Group', 'Target 0', 'Target 1', 'Target 2'], [1, 2, 3]);
  await checkDepth('0', ['Group', 'Target 0'], [1]);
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

test('click zooms into a group and wheel zoom changes the view', async ({ page }) => {
  await page.goto('/generated.html');
  const svg = page.locator('#chart svg');
  const original = await svg.getAttribute('viewBox');
  const widget = page.locator('rect.node').first();
  await expect.poll(() => widget.evaluate(node => node.__data__.name)).toBe('Widget');
  const box = await widget.boundingBox();
  await widget.click({ position: { x: box.width * 0.15, y: box.height * 0.15 } });
  await expect.poll(async () => svg.getAttribute('viewBox')).not.toBe(original);
  // Wait for the D3 transition to reach the group bounds before scrolling.
  const expected = await widget.evaluate(n => [Number(n.getAttribute('x')) - 30, Number(n.getAttribute('y')) - 30, Number(n.getAttribute('width')) + 60, Number(n.getAttribute('height')) + 60]);
  await expect.poll(async () => (await svg.getAttribute('viewBox')).split(/[ ,]+/).map(Number).every((v, i) => Math.abs(v - expected[i]) < 0.01)).toBe(true);
  const zoomed = await svg.getAttribute('viewBox');
  await svg.hover({ position: { x: 2, y: 2 } });
  await page.mouse.wheel(0, -100);
  await expect.poll(async () => svg.getAttribute('viewBox')).not.toBe(zoomed);
});

