import { expect, test } from '@/e2e/helper';
import { http, HttpResponse } from 'msw';

test.describe('Acceptance | version switcher', { tag: '@acceptance' }, () => {
  test('loads the versions again on each tab of a crate', async ({ page, msw }) => {
    let foo = await msw.db.crate.create({ name: 'foo' });
    await msw.db.version.create({ crate: foo, num: '1.0.0' });
    let version = await msw.db.version.create({ crate: foo, num: '1.1.0' });
    let bar = await msw.db.crate.create({ name: 'bar' });
    await msw.db.version.create({ crate: bar, num: '2.0.0' });
    await msw.db.version.create({ crate: bar, num: '2.1.0' });
    await msw.db.dependency.create({ crate: bar, version, req: '^2.0.0' });

    let fooRequests: string[] = [];
    page.on('request', request => {
      if (new URL(request.url()).pathname === '/api/v1/crates/foo/versions') fooRequests.push(request.url());
    });

    let switcher = page.locator('[data-test-version-switcher]');
    let nums = page.locator('[data-test-row] .num');

    await page.goto('/crates/foo');
    await switcher.click();
    await expect(nums).toHaveText(['1.1.0', '1.0.0']);
    expect(fooRequests).toHaveLength(1);

    await page.locator('[data-test-deps-tab] a').click();
    await expect(page).toHaveURL('/crates/foo/1.1.0/dependencies');
    await switcher.click();
    await expect(nums).toHaveText(['1.1.0', '1.0.0']);
    expect(fooRequests).toHaveLength(2);

    // The link to a dependency opens another crate without leaving the crate layout.
    await page.keyboard.press('Escape');
    await page.locator('[data-test-dependency="bar"] [data-test-crate-name]').click();
    await expect(page).toHaveURL('/crates/bar/2.1.0');
    await switcher.click();
    await expect(nums).toHaveText(['2.1.0', '2.0.0']);
  });

  test('shows that a version was yanked on the "Versions" tab', async ({ page, msw }) => {
    let user = await msw.db.user.create({});
    await msw.authenticateAs(user);

    let crate = await msw.db.crate.create({ name: 'foo' });
    await msw.db.crateOwnership.create({ crate, user });
    await msw.db.version.create({ crate, num: '1.0.0' });
    await msw.db.version.create({ crate, num: '1.1.0' });

    let switcher = page.locator('[data-test-version-switcher]');
    let nums = page.locator('[data-test-row] .num');

    await page.goto('/crates/foo');
    await switcher.click();
    await expect(nums).toHaveText(['1.1.0', '1.0.0']);

    await page.locator('[data-test-versions-tab] a').click();
    await page.locator('[data-test-version="1.0.0"] [data-test-actions-toggle]').click();
    await page.locator('[data-test-version-yank-button="1.0.0"]').click();
    await expect(page.locator('[data-test-version="1.0.0"]')).toHaveClass(/yanked/);

    await page.locator('[data-test-readme-tab] a').click();
    await switcher.click();
    await expect(nums).toHaveText(['1.1.0']);
    await page.getByLabel('Show yanked').check();
    await expect(page.getByRole('link', { name: '1.0.0, yanked' })).toBeVisible();
  });

  test('loads the versions after a failed request on another tab', async ({ page, msw }) => {
    let crate = await msw.db.crate.create({ name: 'foo' });
    await msw.db.version.create({ crate, num: '1.0.0' });

    msw.worker.use(http.get('/api/v1/crates/foo/versions', () => HttpResponse.json({}, { status: 500 })));

    let switcher = page.locator('[data-test-version-switcher]');

    await page.goto('/crates/foo');
    await switcher.click();
    await expect(page.getByText('Failed to load versions.')).toBeVisible();

    await msw.worker.resetHandlers();
    await page.locator('[data-test-deps-tab] a').click();
    await expect(page).toHaveURL('/crates/foo/1.0.0/dependencies');
    await switcher.click();
    await expect(page.locator('[data-test-row] .num')).toHaveText(['1.0.0']);
  });
});
