# Browser tests

The GitHub Actions browser workflow generates an HTML page with the Rust exporter and exercises it in headless Chromium. It serves the pinned D3 package locally in place of the CDN request. Failure traces and screenshots are uploaded as CI artifacts.

These tests are separate from `cargo test`. To run them manually from `tools`:

```sh
cargo run --quiet -p ravioli-core --example browser_fixture > browser-tests/generated.html
cd browser-tests
npm install --no-package-lock
npx playwright install chromium
npm test
```

On Linux, Playwright may also require system dependencies (`npx playwright install --with-deps chromium`).
