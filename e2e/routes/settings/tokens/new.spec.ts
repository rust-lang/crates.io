import { expect, test } from '@/e2e/helper';
import { http, HttpResponse } from 'msw';

test.describe('/settings/tokens/new', { tag: '@routes' }, () => {
  async function prepare(msw) {
    let user = await msw.db.user.create({
      login: 'johnnydee',
      name: 'John Doe',
      email: 'john@doe.com',
      avatar: 'https://avatars2.githubusercontent.com/u/1234567?v=4',
    });

    await msw.authenticateAs(user);

    return { user };
  }

  test('can navigate to the route', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/');
    await expect(page).toHaveURL('/');

    await page.click('[data-test-user-menu-toggle]');
    await page.click('[data-test-user-menu] [data-test-settings]');
    await expect(page).toHaveURL('/settings/profile');

    await page.click('[data-test-settings-menu] [data-test-tokens] a');
    await expect(page).toHaveURL('/settings/tokens');

    await page.click('[data-test-new-token-button]');
    await expect(page).toHaveURL('/settings/tokens/new');
  });

  test('happy path', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');

    await page.fill('[data-test-name]', 'token-name');
    await page.locator('[data-test-expiry]').selectOption('none');
    await page.click('[data-test-scope="publish-update"]');
    await page.click('[data-test-generate]');

    await expect
      .poll(() => msw.db.apiToken.findFirst(q => q.where({ name: 'token-name' })))
      .toMatchObject({
        name: 'token-name',
        expiredAt: null,
        crateScopes: null,
        endpointScopes: ['publish-update'],
      });

    let token = msw.db.apiToken.findFirst(q => q.where({ name: 'token-name' }));

    await expect(page).toHaveURL('/settings/tokens');
    await expect(page.locator('[data-test-api-token="1"] [data-test-name]')).toHaveText('token-name');
    await expect(page.locator('[data-test-api-token="1"] [data-test-token]')).toHaveText(token.token);
    await expect(page.locator('[data-test-api-token="1"] [data-test-endpoint-scopes]')).toHaveText(
      'Scopes: publish-update',
    );
    await expect(page.locator('[data-test-api-token="1"] [data-test-crate-scopes]')).toHaveCount(0);
    await expect(page.locator('[data-test-api-token="1"] [data-test-expired-at]')).toHaveCount(0);
  });

  test('crate scopes', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');

    await page.fill('[data-test-name]', 'token-name');
    await page.locator('[data-test-expiry]').selectOption('none');
    await page.click('[data-test-scope="publish-update"]');
    await page.click('[data-test-scope="yank"]');

    await expect(page.locator('[data-test-crates-unrestricted]')).toBeVisible();
    await expect(page.locator('[data-test-crate-pattern]')).toHaveCount(0);

    await page.click('[data-test-add-crate-pattern]');
    await expect(page.locator('[data-test-crates-unrestricted]')).toHaveCount(0);
    await expect(page.locator('[data-test-crate-pattern]')).toHaveCount(1);
    await expect(page.locator('[data-test-crate-pattern="0"] [data-test-description]')).toHaveText(
      'Please enter a crate name pattern',
    );

    await page.fill('[data-test-crate-pattern="0"] input', 'serde');
    await expect(page.locator('[data-test-crate-pattern="0"] [data-test-description]')).toHaveText(
      'Matches only the serde crate',
    );

    await page.click('[data-test-crate-pattern="0"] [data-test-remove]');
    await expect(page.locator('[data-test-crates-unrestricted]')).toBeVisible();
    await expect(page.locator('[data-test-crate-pattern]')).toHaveCount(0);

    await page.click('[data-test-add-crate-pattern]');
    await expect(page.locator('[data-test-crates-unrestricted]')).toHaveCount(0);
    await expect(page.locator('[data-test-crate-pattern]')).toHaveCount(1);
    await expect(page.locator('[data-test-crate-pattern="0"] [data-test-description]')).toHaveText(
      'Please enter a crate name pattern',
    );

    await page.fill('[data-test-crate-pattern="0"] input', 'serde-*');
    await expect(page.locator('[data-test-crate-pattern="0"] [data-test-description]')).toHaveText(
      'Matches all crates starting with serde-',
    );

    await page.click('[data-test-add-crate-pattern]');
    await expect(page.locator('[data-test-crates-unrestricted]')).toHaveCount(0);
    await expect(page.locator('[data-test-crate-pattern]')).toHaveCount(2);
    await expect(page.locator('[data-test-crate-pattern="1"] [data-test-description]')).toHaveText(
      'Please enter a crate name pattern',
    );

    await page.fill('[data-test-crate-pattern="1"] input', 'inv@lid');
    await expect(page.locator('[data-test-crate-pattern="1"] [data-test-description]')).toHaveText(
      'Invalid crate name pattern',
    );

    await page.click('[data-test-add-crate-pattern]');
    await expect(page.locator('[data-test-crates-unrestricted]')).toHaveCount(0);
    await expect(page.locator('[data-test-crate-pattern]')).toHaveCount(3);
    await expect(page.locator('[data-test-crate-pattern="2"] [data-test-description]')).toHaveText(
      'Please enter a crate name pattern',
    );

    await page.fill('[data-test-crate-pattern="2"] input', 'serde');
    await expect(page.locator('[data-test-crate-pattern="2"] [data-test-description]')).toHaveText(
      'Matches only the serde crate',
    );

    await page.click('[data-test-crate-pattern="1"] [data-test-remove]');
    await expect(page.locator('[data-test-crates-unrestricted]')).toHaveCount(0);
    await expect(page.locator('[data-test-crate-pattern]')).toHaveCount(2);

    await page.click('[data-test-generate]');

    await expect
      .poll(() => msw.db.apiToken.findFirst(q => q.where({ name: 'token-name' })))
      .toMatchObject({
        name: 'token-name',
        crateScopes: ['serde-*', 'serde'],
        endpointScopes: ['publish-update', 'yank'],
      });

    let token = msw.db.apiToken.findFirst(q => q.where({ name: 'token-name' }));

    await expect(page).toHaveURL('/settings/tokens');
    await expect(page.locator('[data-test-api-token="1"] [data-test-name]')).toHaveText('token-name');
    await expect(page.locator('[data-test-api-token="1"] [data-test-token]')).toHaveText(token.token);
    await expect(page.locator('[data-test-api-token="1"] [data-test-endpoint-scopes]')).toHaveText(
      'Scopes: publish-update and yank',
    );
    await expect(page.locator('[data-test-api-token="1"] [data-test-crate-scopes]')).toHaveText(
      'Crates: serde-* and serde',
    );
    await expect(page.locator('[data-test-api-token="1"] [data-test-expired-at]')).toHaveCount(0);
  });

  test('shows the newly created token after preloading the token list', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new');
    await page.fill('[data-test-name]', 'preloaded-token');
    await page.click('[data-test-scope="publish-update"]');

    // Hovering Cancel preloads the token list before the new token exists.
    let preload = page.waitForResponse(
      response => response.url().includes('/api/v1/me/tokens?') && response.request().method() === 'GET',
    );
    await page.locator('[data-test-cancel]').hover();
    await preload;

    await page.click('[data-test-generate]');
    await expect(page).toHaveURL('/settings/tokens');

    let token = msw.db.apiToken.findFirst(q => q.where({ name: 'preloaded-token' }));
    await expect(page.locator('[data-test-api-token="1"] [data-test-name]')).toHaveText('preloaded-token');
    await expect(page.locator('[data-test-token]')).toHaveText(token.token);
  });

  test('token expiry', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');
    await expect(page.locator('[data-test-name]')).toHaveValue('');
    await expect(page.locator('[data-test-expiry]')).toHaveValue('90');
    let expectedDescription = `The token will expire on February 18, 2018`;
    await expect(page.locator('[data-test-expiry-description]')).toHaveText(expectedDescription);

    await page.fill('[data-test-name]', 'token-name');
    await page.locator('[data-test-expiry]').selectOption('none');
    await expect(page.locator('[data-test-expiry-description]')).toHaveText('The token will never expire');

    await page.locator('[data-test-expiry]').selectOption('30');
    expectedDescription = `The token will expire on December 20, 2017`;
    await expect(page.locator('[data-test-expiry-description]')).toHaveText(expectedDescription);

    await page.click('[data-test-scope="publish-update"]');
    await page.click('[data-test-generate]');

    await expect
      .poll(() => msw.db.apiToken.findFirst(q => q.where({ name: 'token-name' })))
      .toMatchObject({
        name: 'token-name',
        expiredAt: expect.stringMatching(/^2017-12-20/),
        crateScopes: null,
        endpointScopes: ['publish-update'],
      });

    let token = msw.db.apiToken.findFirst(q => q.where({ name: 'token-name' }));

    await expect(page).toHaveURL('/settings/tokens');
    await expect(page.locator('[data-test-api-token="1"] [data-test-name]')).toHaveText('token-name');
    await expect(page.locator('[data-test-api-token="1"] [data-test-token]')).toHaveText(token.token);
    await expect(page.locator('[data-test-api-token="1"] [data-test-endpoint-scopes]')).toHaveText(
      'Scopes: publish-update',
    );
    await expect(page.locator('[data-test-api-token="1"] [data-test-crate-scopes]')).toHaveCount(0);
    await expect(page.locator('[data-test-api-token="1"] [data-test-expired-at]')).toHaveText(
      'Expires in about 1 month',
    );
  });

  test('token expiry with custom date', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');

    await page.fill('[data-test-name]', 'token-name');
    await page.locator('[data-test-expiry]').selectOption('none');
    await expect(page.locator('[data-test-expiry-description]')).toHaveText('The token will never expire');
    await page.locator('[data-test-expiry]').selectOption('custom');
    await expect(page.locator('[data-test-expiry-description]')).toHaveCount(0);

    await page.click('[data-test-scope="publish-update"]');
    await page.click('[data-test-generate]');
    await expect(page.locator('[data-test-expiry-date]')).toHaveAttribute('aria-invalid', 'true');

    await page.fill('[data-test-expiry-date]', '2024-05-04');
    await expect(page.locator('[data-test-expiry-description]')).toHaveCount(0);

    await page.click('[data-test-generate]');

    await expect
      .poll(() => msw.db.apiToken.findFirst(q => q.where({ name: 'token-name' })))
      .toMatchObject({
        name: 'token-name',
        expiredAt: expect.stringMatching(/^2024-05-04/),
        crateScopes: null,
        endpointScopes: ['publish-update'],
      });

    let token = msw.db.apiToken.findFirst(q => q.where({ name: 'token-name' }));

    await expect(page).toHaveURL('/settings/tokens');
    await expect(page.locator('[data-test-api-token="1"] [data-test-name]')).toHaveText('token-name');
    await expect(page.locator('[data-test-api-token="1"] [data-test-token]')).toHaveText(token.token);
    await expect(page.locator('[data-test-api-token="1"] [data-test-endpoint-scopes]')).toHaveText(
      'Scopes: publish-update',
    );
    await expect(page.locator('[data-test-api-token="1"] [data-test-crate-scopes]')).toHaveCount(0);
    await expect(page.locator('[data-test-api-token="1"] [data-test-expired-at]')).toHaveText(
      'Expires in over 6 years',
    );
  });

  test('custom expiry date more than 10 years away', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');

    await page.fill('[data-test-name]', 'token-name');
    await page.locator('[data-test-expiry]').selectOption('custom');
    await page.click('[data-test-scope="publish-update"]');

    let expiryDate = page.locator('[data-test-expiry-date]');
    await expiryDate.fill('2027-11-21');
    await page.click('[data-test-generate]');
    await expect(expiryDate).toBeFocused();
    expect(await expiryDate.evaluate((el: HTMLInputElement) => el.validity.rangeOverflow)).toBe(true);
    await expect(page).toHaveURL('/settings/tokens/new');
    expect(msw.db.apiToken.findFirst(q => q.where({ name: 'token-name' }))).toBeUndefined();

    await expiryDate.fill('2027-11-20');
    await page.click('[data-test-generate]');
    await expect(page).toHaveURL('/settings/tokens');
    expect(msw.db.apiToken.findFirst(q => q.where({ name: 'token-name' }))).toMatchObject({
      expiredAt: expect.stringMatching(/^2027-11-20/),
    });
  });

  test('loading and error state', async ({ page, msw }) => {
    await prepare(msw);

    let deferred = Promise.withResolvers<Response>();
    msw.worker.use(http.put('/api/v1/me/tokens', () => deferred.promise));

    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');

    await page.fill('[data-test-name]', 'token-name');
    await page.click('[data-test-scope="publish-update"]');
    await page.click('[data-test-generate]');
    await expect(page.locator('[data-test-generate] [data-test-spinner]')).toBeVisible();
    await expect(page.locator('[data-test-name]')).toBeDisabled();
    await expect(page.locator('[data-test-generate]')).toBeDisabled();

    deferred.resolve(HttpResponse.json({}, { status: 500 }));

    let message = 'An error has occurred while generating your API token. Please try again later!';
    await expect(page.locator('[data-test-notification-message="error"]')).toHaveText(message);
    await expect(page.locator('[data-test-name]')).toBeEnabled();
    await expect(page.locator('[data-test-generate]')).toBeEnabled();
  });

  test('cancel button navigates back to the token list', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');

    await page.click('[data-test-cancel]');
    await expect(page).toHaveURL('/settings/tokens');
  });

  test('empty name shows an error', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');

    await page.click('[data-test-scope="publish-update"]');
    await page.click('[data-test-generate]');
    await expect(page).toHaveURL('/settings/tokens/new');
    await expect(page.locator('[data-test-name]')).toHaveAttribute('aria-invalid', 'true');
    await expect(page.locator('[data-test-name-group] [data-test-error]')).toBeVisible();
    await expect(page.locator('[data-test-scopes-group] [data-test-error]')).toHaveCount(0);
  });

  test('no scopes selected shows an error', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');

    await page.fill('[data-test-name]', 'token-name');
    await page.click('[data-test-generate]');
    await expect(page).toHaveURL('/settings/tokens/new');
    await expect(page.locator('[data-test-name-group] [data-test-error]')).toHaveCount(0);
    await expect(page.locator('[data-test-scopes-group] [data-test-error]')).toBeVisible();
  });

  test('prefill with the exist token', async ({ page, msw }) => {
    let { user } = await prepare(msw);

    await msw.db.apiToken.create({
      user: user,
      id: 1,
      name: 'foo',
      token: 'test',
      createdAt: '2017-08-01T12:34:56',
      lastUsedAt: '2017-11-02T01:45:14',
      endpointScopes: ['publish-update'],
    });

    await page.goto('/settings/tokens/new?from=1');
    await expect(page).toHaveURL('/settings/tokens/new?from=1');
    await expect(page.locator('[data-test-crates-unrestricted]')).toBeVisible();
    await expect(page.locator('[data-test-crate-pattern]')).toHaveCount(0);

    await page.click('[data-test-add-crate-pattern]');
    await expect(page.locator('[data-test-crates-unrestricted]')).toHaveCount(0);
    await expect(page.locator('[data-test-crate-pattern]')).toHaveCount(1);

    await page.fill('[data-test-crate-pattern="0"] input', 'serde');
    await expect(page.locator('[data-test-crate-pattern="0"] [data-test-description]')).toHaveText(
      'Matches only the serde crate',
    );
    await page.click('[data-test-generate]');

    await expect.poll(() => msw.db.apiToken.findFirst(q => q.where({ name: 'foo' }))).toBeTruthy();

    await expect(page).toHaveURL('/settings/tokens');
    await page.click('[data-test-new-token-button]');
    // It should reset the token ID query parameter.
    await expect(page).toHaveURL('/settings/tokens/new');
  });

  test('token not found', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new?from=1');
    await expect(page).toHaveURL('/settings/tokens/new?from=1');
    await expect(page.locator('[data-test-title]')).toHaveText('Token not found');
  });

  test('trusted-publishing scope', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');

    await page.fill('[data-test-name]', 'trusted-publishing-token');
    await page.locator('[data-test-expiry]').selectOption('none');
    await page.click('[data-test-scope="trusted-publishing"]');
    await page.click('[data-test-generate]');

    await expect
      .poll(() => msw.db.apiToken.findFirst(q => q.where({ name: 'trusted-publishing-token' })))
      .toMatchObject({
        name: 'trusted-publishing-token',
        expiredAt: null,
        crateScopes: null,
        endpointScopes: ['trusted-publishing'],
      });

    let token = msw.db.apiToken.findFirst(q => q.where({ name: 'trusted-publishing-token' }));

    await expect(page).toHaveURL('/settings/tokens');
    await expect(page.locator('[data-test-api-token="1"] [data-test-name]')).toHaveText('trusted-publishing-token');
    await expect(page.locator('[data-test-api-token="1"] [data-test-token]')).toHaveText(token.token);
    await expect(page.locator('[data-test-api-token="1"] [data-test-endpoint-scopes]')).toHaveText(
      'Scopes: trusted-publishing',
    );
    await expect(page.locator('[data-test-api-token="1"] [data-test-crate-scopes]')).toHaveCount(0);
    await expect(page.locator('[data-test-api-token="1"] [data-test-expired-at]')).toHaveCount(0);
  });

  test('crate-owner-invitations scope', async ({ page, msw }) => {
    await prepare(msw);

    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');

    await page.fill('[data-test-name]', 'invitations-token');
    await page.locator('[data-test-expiry]').selectOption('none');
    await page.click('[data-test-scope="crate-owner-invitations"]');
    await page.click('[data-test-generate]');

    await expect
      .poll(() => msw.db.apiToken.findFirst(q => q.where({ name: 'invitations-token' })))
      .toMatchObject({
        name: 'invitations-token',
        expiredAt: null,
        crateScopes: null,
        endpointScopes: ['crate-owner-invitations'],
      });

    let token = msw.db.apiToken.findFirst(q => q.where({ name: 'invitations-token' }));

    await expect(page).toHaveURL('/settings/tokens');
    await expect(page.locator('[data-test-api-token="1"] [data-test-name]')).toHaveText('invitations-token');
    await expect(page.locator('[data-test-api-token="1"] [data-test-token]')).toHaveText(token.token);
    await expect(page.locator('[data-test-api-token="1"] [data-test-endpoint-scopes]')).toHaveText(
      'Scopes: crate-owner-invitations',
    );
    await expect(page.locator('[data-test-api-token="1"] [data-test-crate-scopes]')).toHaveCount(0);
    await expect(page.locator('[data-test-api-token="1"] [data-test-expired-at]')).toHaveCount(0);
  });

  test('access is blocked if unauthenticated', async ({ page }) => {
    await page.goto('/settings/tokens/new');
    await expect(page).toHaveURL('/settings/tokens/new');
    await expect(page.locator('[data-test-title]')).toHaveText('This page requires authentication');
    await expect(page.locator('[data-test-login]')).toBeVisible();
  });
});
