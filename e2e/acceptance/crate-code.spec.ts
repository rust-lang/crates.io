import { expect, test } from '@/e2e/helper';
import { http, HttpResponse } from 'msw';

const SOURCE_FILES = {
  'Cargo.toml': '[package]\nname = "serde"\n',
  'src/lib.rs': '// serde crate root\npub fn answer() -> u32 { 42 }\n',
  'src/de.rs': '// serde deserializer\npub struct Deserializer;\n',
  'docs/guide.md': '# Guide\n\nWelcome.\n',
  'examples/icon.png': `PNG${String.fromCodePoint(0)}binary data`,
};

test.describe('Acceptance | crate code viewer', { tag: '@acceptance' }, () => {
  test('redirects `/code` to the default file and renders it', async ({ page, msw, percy }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: SOURCE_FILES });

    await page.goto('/crates/serde/1.0.0/code');
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/lib.rs');
    await expect(page.locator('[data-test-code-viewer]')).toContainText('// serde crate root');
    await expect(page.getByRole('treeitem', { name: 'lib.rs', selected: true })).toBeVisible();

    // The viewer shows plain text until the highlighting worker is ready
    let highlightedToken = page.locator('[data-test-code-viewer] span').filter({ hasText: /^\s*answer\s*$/ });
    await expect(highlightedToken).toBeVisible();

    // If the worker fails, the viewer stops it and highlights on the main thread instead
    expect(page.workers()).toHaveLength(1);

    await percy.snapshot();
    await expect(page).toMatchAriaSnapshot({ name: 'aria.yml' });
  });

  test('redirects `/code` without a version to the default version', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: SOURCE_FILES });

    await page.goto('/crates/serde/code');
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/lib.rs');
    await expect(page.locator('[data-test-code-viewer]')).toContainText('// serde crate root');
  });

  test('forwards the requested path when redirecting to the default version', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: SOURCE_FILES });

    await page.goto('/crates/serde/code/src/de.rs');
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/de.rs');
    await expect(page.locator('[data-test-code-viewer]')).toContainText('// serde deserializer');
  });

  test('redirects a directory to its first file', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: SOURCE_FILES });

    await page.goto('/crates/serde/1.0.0/code/docs');
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/docs/guide.md');
    await expect(page.locator('[data-test-code-viewer]')).toContainText('Welcome.');
  });

  test('navigates between files via the tree and browser history', async ({ page, msw }) => {
    let longBody = Array.from({ length: 300 }, (_, i) => `// line ${i}`).join('\n');
    let sourceFiles = {
      ...SOURCE_FILES,
      'src/long-a.rs': `// long file a\n${longBody}\n`,
      'src/long-b.rs': `// long file b\n${longBody}\n`,
    };

    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: sourceFiles });

    let viewer = page.locator('[data-test-code-viewer]');

    await page.goto('/crates/serde/1.0.0/code/src/lib.rs');
    await expect(viewer).toContainText('// serde crate root');

    await page.getByRole('treeitem', { name: 'de.rs' }).click();
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/de.rs');
    await expect(viewer).toContainText('// serde deserializer');

    await page.goBack();
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/lib.rs');
    await expect(viewer).toContainText('// serde crate root');

    await page.getByRole('treeitem', { name: 'long-a.rs' }).click();
    await expect(viewer).toContainText('// long file a');
    await viewer.evaluate(el => {
      el.scrollTop = el.scrollHeight;
    });
    await expect.poll(() => viewer.evaluate(el => el.scrollTop)).toBeGreaterThan(0);

    await page.getByRole('treeitem', { name: 'long-b.rs' }).click();
    await expect(viewer).toContainText('// long file b');
    await expect.poll(() => viewer.evaluate(el => el.scrollTop)).toBe(0);
  });

  test('supports special characters in file names', async ({ page, msw }) => {
    let sourceFiles = { ...SOURCE_FILES, 'src/a#b.rs': '// number sign', 'i18n/日本.rs': '// non-latin' };
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: sourceFiles });

    let viewer = page.locator('[data-test-code-viewer]');

    // Open a file from the tree and select a line.
    await page.goto('/crates/serde/1.0.0/code/src/lib.rs');
    await page.getByRole('treeitem', { name: 'a#b.rs' }).click();
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/a%23b.rs');
    await expect(viewer).toContainText('// number sign');
    await page.locator('[data-column-number="1"]').first().click();
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/a%23b.rs#L1');

    // Follow the redirects to the default version and to the first file of the directory.
    await page.goto('/crates/serde/code/i18n/');
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/i18n/%E6%97%A5%E6%9C%AC.rs');
    await expect(viewer).toContainText('// non-latin');
  });

  test('shows the file of the new version after switching versions', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: SOURCE_FILES });
    await msw.db.version.create({ crate, num: '2.0.0', source_files: { 'src/lib.rs': '// serde v2' } });

    let viewer = page.locator('[data-test-code-viewer]');
    await page.goto('/crates/serde/1.0.0/code/src/lib.rs');
    await expect(viewer).toContainText('// serde crate root');

    await page.locator('[data-test-version-switcher]').click();
    await page.getByRole('link', { name: '2.0.0' }).click();

    await expect(page).toHaveURL('/crates/serde/2.0.0/code/src/lib.rs');
    await expect(viewer).toContainText('// serde v2');
  });

  test('shows the file tree of the new version after switching versions', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: SOURCE_FILES });
    await msw.db.version.create({
      crate,
      num: '2.0.0',
      source_files: { 'src/lib.rs': '// serde v2', 'src/ser.rs': '// serde serializer' },
    });

    await page.goto('/crates/serde/1.0.0/code/src/lib.rs');
    await expect(page.getByRole('treeitem', { name: 'de.rs' })).toBeVisible();

    await page.locator('[data-test-version-switcher]').click();
    await page.getByRole('link', { name: '2.0.0' }).click();

    await expect(page).toHaveURL('/crates/serde/2.0.0/code/src/lib.rs');
    await expect(page.getByRole('treeitem', { name: 'ser.rs' })).toBeVisible();
    await expect(page.getByRole('treeitem', { name: 'de.rs' })).toHaveCount(0);
    await expect(page.getByRole('treeitem', { name: 'lib.rs', selected: true })).toBeVisible();
  });

  test('shows the file name for identical contents at another path', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    let sourceFiles = { 'LICENSE-APACHE': 'license text', 'LICENSE-MIT': 'license text' };
    await msw.db.version.create({ crate, num: '1.0.0', source_files: sourceFiles });

    let viewer = page.locator('[data-test-code-viewer]');
    await page.goto('/crates/serde/1.0.0/code/LICENSE-APACHE');
    await expect(viewer).toContainText('LICENSE-APACHE');

    await page.getByRole('treeitem', { name: 'LICENSE-MIT' }).click();
    await expect(viewer).toContainText('LICENSE-MIT');
  });

  test('ignores a pending file load after switching versions', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: SOURCE_FILES });
    await msw.db.version.create({ crate, num: '2.0.0', source_files: { 'src/lib.rs': '// serde v2' } });

    let staleUrl = 'https://static.crates.io/crates/serde/serde-1.0.0.zip';
    let staleResponse = Promise.withResolvers<Response>();
    msw.worker.use(http.get(staleUrl, () => staleResponse.promise));

    let staleRequestPromise = page.waitForRequest(staleUrl);
    await page.goto('/crates/serde/1.0.0/code/src/lib.rs');
    let staleRequest = await staleRequestPromise;

    await page.locator('[data-test-version-switcher]').click();
    await page.getByRole('link', { name: '2.0.0' }).click();

    let viewer = page.locator('[data-test-code-viewer]');
    await expect(page).toHaveURL('/crates/serde/2.0.0/code/src/lib.rs');
    await expect(viewer).toContainText('// serde v2');

    staleResponse.resolve(new HttpResponse(null, { status: 500 }));
    await staleRequest.response();
    // Give the page a frame to process the stale response before asserting.
    await page.evaluate(() => new Promise(requestAnimationFrame));

    await expect(page.locator('[data-test-load-error]')).toHaveCount(0);
    await expect(viewer).toContainText('// serde v2');
  });

  test('selects code lines from GitHub-style URL hashes', async ({ page, msw }) => {
    let sourceFiles = {
      ...SOURCE_FILES,
      'src/lib.rs': ['// line 1', '// line 2', '// line 3', '// line 4', '// line 5'].join('\n'),
    };

    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: sourceFiles });

    await page.goto('/crates/serde/1.0.0/code/src/lib.rs#L2-L4');
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/lib.rs#L2-L4');
    await expect.poll(() => page.evaluate(() => globalThis.history.length)).toBe(2);

    let line = (number: number) => page.locator(`[data-line="${number}"]`).first();
    let expectSelectedLines = async (selectedLines: number[]) => {
      let selected = new Set(selectedLines);

      for (let number of [1, 2, 3, 4, 5]) {
        let expectation = expect(line(number));

        if (selected.has(number)) {
          await expectation.toHaveAttribute('data-selected-line');
        } else {
          await expectation.not.toHaveAttribute('data-selected-line');
        }
      }
    };

    // Assert that lines 2-4 are selected.
    await expectSelectedLines([2, 3, 4]);

    // Mouse down on line 1 selects it.
    await page.locator('[data-column-number="1"]').first().hover();
    await page.mouse.down();
    await expectSelectedLines([1]);
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/lib.rs#L2-L4');
    await expect.poll(() => page.evaluate(() => globalThis.history.length)).toBe(2);

    // Moving the mouse to line 5 selects the 1-5 range.
    await page.locator('[data-column-number="5"]').first().hover();
    await expectSelectedLines([1, 2, 3, 4, 5]);
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/lib.rs#L2-L4');
    await expect.poll(() => page.evaluate(() => globalThis.history.length)).toBe(2);

    // Mouse up updates the URL hash.
    await page.mouse.up();
    await expectSelectedLines([1, 2, 3, 4, 5]);
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/lib.rs#L1-L5');
    await expect.poll(() => page.evaluate(() => globalThis.history.length)).toBe(2);

    // Navigate to a different file.
    await page.getByRole('treeitem', { name: 'de.rs' }).click();
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/de.rs');
    await expect.poll(() => page.evaluate(() => globalThis.history.length)).toBe(3);
    await expect(page.locator('[data-test-code-viewer]')).toContainText('// serde deserializer');

    // Navigate back to the previous file and ensure that line 1-5 is selected.
    await page.goBack();
    await expect(page).toHaveURL('/crates/serde/1.0.0/code/src/lib.rs#L1-L5');
    await expectSelectedLines([1, 2, 3, 4, 5]);
    await expect(page.locator('[data-test-code-viewer]')).toContainText('// line 1');
  });

  test('opens the code search panel with the find shortcut from anywhere on the page', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: SOURCE_FILES });

    let viewer = page.locator('[data-test-code-viewer]');

    await page.goto('/crates/serde/1.0.0/code/src/lib.rs');
    await expect(viewer).toContainText('// serde crate root');

    await page.keyboard.press('ControlOrMeta+f');
    let searchInput = viewer.getByPlaceholder('Search');
    await expect(searchInput).toBeFocused();

    await searchInput.fill('answer');
    await expect(viewer).toContainText('1/1');
  });

  test('shows a message for binary files', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: SOURCE_FILES });

    await page.goto('/crates/serde/1.0.0/code/examples/icon.png');
    await expect(page.locator('[data-test-binary-file]')).toBeVisible();
  });

  test('shows a not-available message when the archive is missing', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0' });

    await page.goto('/crates/serde/1.0.0/code');
    await expect(page.locator('[data-test-archive-unavailable]')).toBeVisible();
  });

  test('shows a "Try Again" button when the manifest fails to load', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: SOURCE_FILES });

    let manifestUrl = 'https://static.crates.io/crates/serde/serde-1.0.0.zip.json';
    msw.worker.use(http.get(manifestUrl, () => new HttpResponse(null, { status: 503 })));

    await page.goto('/crates/serde/1.0.0/code/src/lib.rs');
    await expect(page.locator('[data-test-title]')).toHaveText('serde: Failed to load source files');

    await msw.worker.resetHandlers();
    await page.locator('[data-test-try-again]').click();
    await expect(page.locator('[data-test-code-viewer]')).toContainText('// serde crate root');
  });

  test('shows an error for an unknown file path', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'serde' });
    await msw.db.version.create({ crate, num: '1.0.0', source_files: SOURCE_FILES });

    await page.goto('/crates/serde/1.0.0/code/src/missing.rs');
    await expect(page.locator('[data-test-load-error]')).toBeVisible();
  });
});
