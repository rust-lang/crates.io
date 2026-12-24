import { expect, test } from '@/e2e/helper';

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
  });

  test.describe('after the season', () => {
    test.use({ clockOptions: { now: '2027-01-11T00:00:00', shouldAdvanceTime: true } });

    test('leaves the page alone', async ({ page }) => {
      await page.goto('/');

      await expect(page.locator('[data-test-install-cargo-link]')).toBeVisible();
      await expect(page.locator('[data-test-christmas-header]')).toHaveCount(0);
      await expect(page.locator('[data-test-christmas-footer]')).toHaveCount(0);
      await expect(page.locator('[data-test-christmas-snow]')).toHaveCount(0);
    });
  });
});
