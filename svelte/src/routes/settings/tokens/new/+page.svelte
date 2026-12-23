<script lang="ts">
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { createClient } from '@crates-io/api-client';

  import Icon from '#lib/components/Icon.svelte';
  import LoadingSpinner from '#lib/components/LoadingSpinner.svelte';
  import PageHeader from '#lib/components/PageHeader.svelte';
  import PageTitle from '#lib/components/PageTitle.svelte';
  import PatternDescription from '#lib/components/PatternDescription.svelte';
  import SettingsPage from '#lib/components/SettingsPage.svelte';
  import { getNotifications } from '#lib/notifications.svelte.ts';
  import { scopeDescription } from '#lib/utils/token-scopes.ts';
  import { getTokenPageState } from '../+layout.svelte';

  const ENDPOINT_SCOPES = [
    'change-owners',
    'crate-owner-invitations',
    'publish-new',
    'publish-update',
    'trusted-publishing',
    'yank',
  ];

  let notifications = getNotifications();
  let client = createClient({ fetch });
  let id = $props.id();
  let { data } = $props();
  let tokenPageState = getTokenPageState();

  class CratePattern {
    pattern = $state('');
    showAsInvalid = $state(false);

    constructor(pattern: string) {
      this.pattern = pattern;
    }

    get isValid(): boolean {
      return isValidPattern(this.pattern);
    }
  }

  function isValidPattern(pattern: string): boolean {
    if (!pattern) return false;
    if (pattern === '*') return true;

    if (pattern.endsWith('*')) {
      pattern = pattern.slice(0, -1);
    }

    return isValidIdent(pattern);
  }

  function isValidIdent(pattern: string): boolean {
    return (
      [...pattern].every(c => isAsciiAlphanumeric(c) || c === '_' || c === '-') &&
      pattern[0] !== '_' &&
      pattern[0] !== '-'
    );
  }

  function isAsciiAlphanumeric(c: string): boolean {
    return (c >= '0' && c <= '9') || (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z');
  }

  // svelte-ignore state_referenced_locally
  let existingToken = data.existingToken;

  let name = $state(existingToken?.name ?? '');
  let nameInvalid = $state(false);
  let expirySelection = $state('90');
  let expiryDateInput = $state('');
  let expiryDateInvalid = $state(false);
  let scopes = $state<string[]>(existingToken?.endpoint_scopes ?? []);
  let scopesInvalid = $state(false);
  let crateScopes = $state<CratePattern[]>(existingToken?.crate_scopes?.map(p => new CratePattern(p)) ?? []);
  let isSaving = $state(false);

  let today = $derived(new Date().toISOString().slice(0, 10));

  let maxExpiryDate = $derived.by(() => {
    let date = new Date(today);
    let time = Date.UTC(date.getUTCFullYear() + 10, date.getUTCMonth(), date.getUTCDate());
    return new Date(time).toISOString().slice(0, 10);
  });

  let expiryDate = $derived.by(() => {
    if (expirySelection === 'none') return null;

    let now = new Date();

    if (expirySelection === 'custom') {
      if (!expiryDateInput) return null;

      let timeSuffix = now.toISOString().slice(10);
      return new Date(expiryDateInput + timeSuffix);
    }

    return new Date(
      now.getFullYear(),
      now.getMonth(),
      now.getDate() + Number(expirySelection),
      now.getHours(),
      now.getMinutes(),
      now.getSeconds(),
    );
  });

  let expiryDescription = $derived(
    expirySelection === 'none'
      ? 'The token will never expire'
      : `The token will expire on ${expiryDate?.toLocaleDateString(undefined, { dateStyle: 'long' })}`,
  );

  function toggleScope(scope: string): void {
    scopes = scopes.includes(scope) ? scopes.filter(it => it !== scope) : [...scopes, scope];
    scopesInvalid = false;
  }

  function updateExpirySelection(event: Event): void {
    expiryDateInput = expiryDate?.toISOString().slice(0, 10) ?? '';
    expirySelection = (event.target as HTMLSelectElement).value;
  }

  function addCratePattern(): void {
    crateScopes = [...crateScopes, new CratePattern('')];
  }

  function removeCrateScope(index: number): void {
    crateScopes = crateScopes.filter((_, i) => i !== index);
  }

  function validate(): boolean {
    nameInvalid = !name;
    expiryDateInvalid = expirySelection === 'custom' && !expiryDateInput;
    scopesInvalid = scopes.length === 0;
    let crateScopesValid = crateScopes
      .map(pattern => {
        let valid = isValidPattern(pattern.pattern);
        pattern.showAsInvalid = !valid;
        return valid;
      })
      .every(Boolean);

    return !nameInvalid && !expiryDateInvalid && !scopesInvalid && crateScopesValid;
  }

  async function handleSubmit(event: SubmitEvent): Promise<void> {
    event.preventDefault();

    if (!validate()) return;

    isSaving = true;

    let crateScopePatterns: string[] | null = crateScopes.map(it => it.pattern);
    if (crateScopePatterns.length === 0) {
      crateScopePatterns = null;
    }

    try {
      let result = await client.PUT('/api/v1/me/tokens', {
        body: {
          api_token: {
            name,
            endpoint_scopes: scopes,
            crate_scopes: crateScopePatterns,
            expired_at: expiryDate?.toISOString() ?? null,
          },
        },
      });

      if (result.error) {
        throw new Error('Failed to create API token');
      }

      let apiToken = result.data.api_token;
      tokenPageState.pendingToken = { id: apiToken.id, token: apiToken.token };

      await goto(resolve('/settings/tokens'), { refreshAll: true });
    } catch {
      notifications.error('An error has occurred while generating your API token. Please try again later!');
    } finally {
      isSaving = false;
    }
  }
</script>

<PageTitle title="Settings" />

<PageHeader title="Account Settings" />

<SettingsPage>
  <h2>New API Token</h2>

  <form class="form" onsubmit={handleSubmit}>
    <div class="form-group" data-test-name-group>
      <label for="{id}-name" class="form-group-name">Name</label>

      <!-- svelte-ignore a11y_autofocus -->
      <input
        id="{id}-name"
        type="text"
        bind:value={name}
        disabled={isSaving}
        autocomplete="off"
        aria-required="true"
        aria-invalid={nameInvalid}
        class="name-input base-input"
        data-test-name
        autofocus
        oninput={() => (nameInvalid = false)}
      />

      {#if nameInvalid}
        <div class="form-group-error" data-test-error>Please enter a name for this token.</div>
      {/if}
    </div>

    <div class="form-group" data-test-expiry-group>
      <label for="{id}-expiry" class="form-group-name">Expiration</label>

      <div class="select-group">
        <select
          id="{id}-expiry"
          disabled={isSaving}
          class="expiry-select base-input"
          data-test-expiry
          onchange={updateExpirySelection}
        >
          <option value="none">No expiration</option>
          <option value="7">7 days</option>
          <option value="30">30 days</option>
          <option value="60">60 days</option>
          <option value="90" selected>90 days</option>
          <option value="365">365 days</option>
          <option value="custom">Custom...</option>
        </select>

        {#if expirySelection === 'custom'}
          <input
            type="date"
            bind:value={expiryDateInput}
            min={today}
            max={maxExpiryDate}
            disabled={isSaving}
            aria-invalid={expiryDateInvalid}
            aria-label="Custom expiration date"
            class="expiry-date-input base-input"
            data-test-expiry-date
            oninput={() => (expiryDateInvalid = false)}
          />
        {:else}
          <span class="expiry-description" data-test-expiry-description>
            {expiryDescription}
          </span>
        {/if}
      </div>
    </div>

    <div class="form-group" data-test-scopes-group>
      <div class="form-group-name">
        Scopes

        <a
          href="https://rust-lang.github.io/rfcs/2947-crates-io-token-scopes.html"
          target="_blank"
          rel="noopener noreferrer"
          class="help-link"
        >
          <span class="sr-only">Help</span>
          <Icon class="i-mdi:help-circle-outline" />
        </a>
      </div>

      <ul role="list" class={['scopes-list', { invalid: scopesInvalid }]}>
        {#each ENDPOINT_SCOPES as scope (scope)}
          <li>
            <label data-test-scope={scope}>
              <input
                type="checkbox"
                checked={scopes.includes(scope)}
                disabled={isSaving}
                onchange={() => toggleScope(scope)}
              />

              <span class="scope-id">{scope}</span>
              <span class="scope-description">{scopeDescription(scope)}</span>
            </label>
          </li>
        {/each}
      </ul>

      {#if scopesInvalid}
        <div class="form-group-error" data-test-error>Please select at least one token scope.</div>
      {/if}
    </div>

    <div class="form-group" data-test-scopes-group>
      <div class="form-group-name">
        Crates

        <a
          href="https://rust-lang.github.io/rfcs/2947-crates-io-token-scopes.html"
          target="_blank"
          rel="noopener noreferrer"
          class="help-link"
        >
          <span class="sr-only">Help</span>
          <Icon class="i-mdi:help-circle-outline" />
        </a>
      </div>

      <ul role="list" class="crates-list">
        {#each crateScopes as pattern, index (pattern)}
          <li class={['crates-scope', { invalid: pattern.showAsInvalid }]} data-test-crate-pattern={index}>
            <div>
              <input
                bind:value={pattern.pattern}
                aria-label="Crate name pattern"
                oninput={() => (pattern.showAsInvalid = false)}
                onblur={() => {
                  let valid = pattern.isValid || pattern.pattern === '';
                  pattern.showAsInvalid = !valid;
                }}
              />

              <span class="pattern-description" data-test-description>
                {#if !pattern.pattern}
                  Please enter a crate name pattern
                {:else if pattern.isValid}
                  <PatternDescription pattern={pattern.pattern} />
                {:else}
                  Invalid crate name pattern
                {/if}
              </span>
            </div>

            <button type="button" data-test-remove onclick={() => removeCrateScope(index)}>
              <span class="sr-only">Remove pattern</span>
              <Icon class="i-mdi:trash-can-outline" />
            </button>
          </li>
        {:else}
          <li class="crates-unrestricted" data-test-crates-unrestricted>
            <strong>Unrestricted</strong>
            – This token can be used for all of your crates.
          </li>
        {/each}

        <li class="crates-pattern-button">
          <button type="button" data-test-add-crate-pattern onclick={addCratePattern}> Add pattern </button>
        </li>
      </ul>
    </div>

    <div class="buttons">
      <button type="submit" class="generate-button button button--small" disabled={isSaving} data-test-generate>
        Generate Token

        {#if isSaving}
          <LoadingSpinner theme="light" class="spinner" />
        {/if}
      </button>

      <a href={resolve('/settings/tokens')} class="cancel-button button button--tan button--small" data-test-cancel>
        Cancel
      </a>
    </div>
  </form>
</SettingsPage>

<style>
  .form-group,
  .buttons {
    position: relative;
    margin: var(--space-m) 0;
  }

  .select-group {
    display: flex;
    align-content: center;
    align-items: center;
  }

  .help-link {
    flex-shrink: 0;
    color: light-dark(var(--grey600), var(--grey700));
    padding: var(--space-3xs);
    margin: calc(-1 * var(--space-3xs));
    --icon-size: 1.25em;

    &:hover {
      color: light-dark(var(--grey700), var(--grey600));
    }

    :global(.icon) {
      margin: -0.125em;
    }
  }

  .buttons {
    display: flex;
    gap: var(--space-2xs);
    flex-wrap: wrap;
  }

  .name-input {
    max-width: var(--input-max-width-compact);
    width: 100%;
  }

  .expiry-select {
    --dropdown-icon-light: icon('i-mdi:menu-down', 'black');
    --dropdown-icon-dark: icon('i-mdi:menu-down', 'white');

    padding-right: var(--space-m);
    background-image: var(--dropdown-icon-light);
    background-repeat: no-repeat;
    background-position: calc(100% - var(--space-3xs)) center;
    background-size: 20px;
    appearance: none;

    :global([data-color-scheme='system']) & {
      @media (prefers-color-scheme: dark) {
        background-image: var(--dropdown-icon-dark);
      }
    }

    :global([data-color-scheme='dark']) & {
      background-image: var(--dropdown-icon-dark);
    }
  }

  .expiry-date-input {
    margin-left: var(--space-2xs);
  }

  .expiry-description {
    margin-left: var(--space-2xs);
    font-size: 0.9em;
  }

  .scopes-list {
    list-style: none;
    padding: 0;
    margin: 0;
    background-color: var(--surface);
    border: 1px solid var(--gray-border);
    border-radius: var(--border-radius-small);

    &.invalid {
      background: var(--input-background-error);
      border-color: var(--border-color-error);
    }

    > li + li {
      border-top: inherit;
    }

    label {
      padding: var(--space-xs) var(--space-s);
      display: flex;
      flex-wrap: wrap;
      gap: var(--space-xs);
      font-size: 0.9em;
    }
  }

  .scope-id {
    display: inline-block;
    max-width: 170px;
    flex-grow: 1;
    font-weight: bold;
  }

  .scope-description {
    display: inline-block;
  }

  .crates-list {
    list-style: none;
    padding: 0;
    margin: 0;
    background-color: var(--surface);
    border: 1px solid var(--gray-border);
    border-radius: var(--border-radius-small);

    > li + li {
      border-top: inherit;
    }
  }

  .crates-unrestricted {
    padding: var(--space-xs) var(--space-s);
    font-size: 0.9em;
  }

  .crates-scope {
    display: flex;

    > div {
      padding: var(--space-xs) var(--space-s);
      display: flex;
      flex-wrap: wrap;
      gap: var(--space-xs);
      font-size: 0.9em;
      flex-grow: 1;
    }

    input {
      margin: calc(-1 * var(--space-4xs)) 0;
      padding: var(--space-3xs) var(--space-2xs);
      border: 1px solid var(--gray-border);
      border-radius: var(--border-radius-small);
    }

    &.invalid input {
      background: var(--input-background-error);
      border-color: var(--border-color-error);
    }

    > button {
      margin: 0;
      padding: 0 var(--space-xs);
      border: none;
      background: none;
      cursor: pointer;
      color: var(--grey700);
      flex-shrink: 0;
      display: flex;
      align-items: center;
      --icon-size: 1.5em;

      &:hover {
        background: light-dark(var(--grey200), #333333);
        color: light-dark(var(--grey900), white);
      }
    }

    &:first-child button {
      border-top-right-radius: var(--space-3xs);
    }
  }

  .pattern-description {
    flex-grow: 1;
    align-self: center;

    .invalid & {
      color: var(--text-error);
    }
  }

  .crates-pattern-button button {
    padding: var(--space-xs) var(--space-s);
    font-size: 0.9em;
    width: 100%;
    border: none;
    background: none;
    border-bottom-left-radius: var(--space-3xs);
    border-bottom-right-radius: var(--space-3xs);
    cursor: pointer;
    font-weight: bold;

    &:hover {
      background: light-dark(var(--grey200), #333333);
    }
  }

  .generate-button {
    border-radius: 4px;

    :global(.spinner) {
      margin-left: var(--space-2xs);
    }
  }

  .cancel-button {
    border-radius: 4px;
  }
</style>
