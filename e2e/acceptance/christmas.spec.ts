import { expect, test } from '@/e2e/helper';
import { loadFixtures } from '@crates-io/msw/fixtures';
import { Page } from '@playwright/test';

/** Asserts whether snow lies on the first element that matches the selector. */
async function expectSnowOn(page: Page, selector: string, expected: boolean) {
  let element = page.locator(selector).first();
  let hasSnow = () =>
    element.evaluate(it => getComputedStyle(it, '::before').backgroundImage.includes('image/svg+xml'));
  await expect.poll(hasSnow, { message: `snow on ${selector}` }).toBe(expected);
}

test.describe('Acceptance | Christmas theme', { tag: '@acceptance' }, () => {
  test.describe('in season', () => {
    test.use({ clockOptions: { now: '2026-12-24T12:00:00', shouldAdvanceTime: true } });

    test('decorates the front page', async ({ page, a11y }) => {
      await page.goto('/');

      await expect(page.locator('[data-test-christmas-header]')).toBeVisible();
      await expect(page.locator('[data-test-christmas-hills]')).toBeVisible();
      await expect(page.locator('[data-test-christmas-footer]')).toBeVisible();
      await expect(page.locator('[data-test-christmas-snow]')).toBeVisible();
      await a11y.audit();
    });

    test('decorates other pages without the hills', async ({ page }) => {
      await page.goto('/policies');

      await expect(page.locator('[data-test-christmas-header]')).toBeVisible();
      await expect(page.locator('[data-test-christmas-hills]')).toHaveCount(0);
      await expect(page.locator('[data-test-christmas-footer]')).toBeVisible();
      await expect(page.locator('[data-test-christmas-snow]')).toBeVisible();
    });

    for (let colorScheme of ['light', 'dark'] as const) {
      test(`puts snow on the edges in ${colorScheme} mode`, async ({ page, msw }) => {
        await loadFixtures(msw.db);
        await page.emulateMedia({ colorScheme });
        // White snow is hard to see on white cards.
        let isDark = colorScheme === 'dark';

        await page.goto('/');
        await expectSnowOn(page, '[data-test-search-form]', true);
        await expectSnowOn(page, '[data-test-install-cargo-link]', true);
        await expectSnowOn(page, '[data-test-new-crates] li', isDark);
        await expectSnowOn(page, '[data-test-blog-posts] > .panel', isDark);

        await page.goto('/search?q=serde');
        await expectSnowOn(page, '[data-test-crate-row]', isDark);

        await page.goto('/crates/nanomsg');
        await expectSnowOn(page, '[data-test-docs]', isDark);
      });
    }

    test('can be disabled and enabled in the theme menu', async ({ page }) => {
      let menu = page.locator('[data-test-color-scheme-menu] button:visible');
      let toggle = page.locator('[data-test-christmas-toggle]');
      let header = page.locator('[data-test-christmas-header]');
      let footer = page.locator('[data-test-christmas-footer]');
      let snow = page.locator('[data-test-christmas-snow]');

      await page.goto('/');
      await expect(snow).toBeVisible();

      await menu.click();
      await expect(toggle).toHaveText('Disable Christmas theme');
      await toggle.click();
      await expect(toggle).toHaveText('Enable Christmas theme');
      await expect(header).toHaveCount(0);
      await expect(footer).toHaveCount(0);
      await expect(snow).toHaveCount(0);
      await expectSnowOn(page, '[data-test-search-form]', false);

      await page.reload();
      await menu.click();
      await expect(toggle).toHaveText('Enable Christmas theme');
      await expect(header).toHaveCount(0);

      // The art is only downloaded now, because the theme was off when the page loaded.
      let artRequest = page.waitForRequest(request => request.resourceType() === 'script');
      await toggle.click();
      await artRequest;
      await expect(toggle).toHaveText('Disable Christmas theme');
      await expect(header).toBeVisible();
      await expect(footer).toBeVisible();
      await expect(snow).toBeVisible();
      await expectSnowOn(page, '[data-test-search-form]', true);

      await page.reload();
      await expect(snow).toBeVisible();
    });
  });

  test.describe('after the season', () => {
    test.use({ clockOptions: { now: '2027-01-11T00:00:00', shouldAdvanceTime: true } });

    test('leaves the page alone', async ({ page }) => {
      await page.goto('/');

      await expect(page.locator('[data-test-install-cargo-link]')).toBeVisible();
      await expect(page.locator('[data-test-christmas-header]')).toHaveCount(0);
      await expect(page.locator('[data-test-christmas-footer]')).toHaveCount(0);
      await expect(page.locator('[data-test-christmas-snow]')).toHaveCount(0);

      await page.locator('[data-test-color-scheme-menu] button:visible').click();
      await expect(page.getByRole('button', { name: 'system', exact: true })).toBeVisible();
      await expect(page.locator('[data-test-christmas-toggle]')).toHaveCount(0);
    });
  });
});
