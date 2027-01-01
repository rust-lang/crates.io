<script lang="ts">
  import type { components } from '@crates-io/api-client';

  import { resolve } from '$app/paths';
  import { page } from '$app/state';

  import CrateFollowButton from '#lib/components/CrateFollowButton.svelte';
  import KeywordPill from '#lib/components/KeywordPill.svelte';
  import * as NavTabs from '#lib/components/nav-tabs/index.ts';
  import Tooltip from '#lib/components/Tooltip.svelte';
  import { getSharedVersionStore } from '#lib/components/version-switcher/shared-version-store.svelte.ts';
  import { versionHref } from '#lib/components/version-switcher/version-href.ts';
  import VersionSwitcher from '#lib/components/version-switcher/VersionSwitcher.svelte';
  import { getSession } from '#lib/utils/session.svelte.ts';

  type Crate = components['schemas']['Crate'];
  type Version = components['schemas']['Version'];
  type Keyword = components['schemas']['Keyword'];
  type Owner = components['schemas']['Owner'];

  interface Props {
    /** The crate to display in the header. */
    crate: Crate;

    /** The version to display in the header (shows version number and yanked badge). */
    version?: Version;

    /**
     * The version number used for building navigation links (Readme, Dependencies tabs).
     *
     * This is separate from `version.num` because on the default crate details page we
     * display version info but want navigation links to point to the default routes,
     * while on version-specific pages we set both to make links point to that version.
     */
    versionNum?: string;

    /** The keywords associated with this crate. */
    keywords?: Keyword[];

    /** The owners of this crate, used to determine if the Settings tab should be shown. */
    ownersPromise?: Promise<Owner[]>;
  }

  let { crate, version, versionNum: version_num, keywords = [], ownersPromise }: Props = $props();
  let crate_id = $derived(crate.id);

  let versionStore = getSharedVersionStore();

  let session = getSession();

  let readmeHref = $derived(
    version_num
      ? resolve('/crates/[crate_id]/[version_num]', { crate_id, version_num })
      : resolve('/crates/[crate_id]', { crate_id }),
  );

  let codeHref = $derived(
    version_num
      ? resolve('/crates/[crate_id]/[version_num]/code/[...path]', { crate_id, version_num, path: '' })
      : resolve('/crates/[crate_id]/code/[...path]', { crate_id, path: '' }),
  );

  // The selected file lives in the URL (e.g. `/code/src/lib.rs`), so match the
  // Code tab as active for any path under the base `/code` route.
  let codeActive = $derived(page.url.pathname === codeHref || page.url.pathname.startsWith(`${codeHref}/`));

  let versionsHref = $derived(resolve('/crates/[crate_id]/versions', { crate_id }));

  let depsHref = $derived(
    version_num
      ? resolve('/crates/[crate_id]/[version_num]/dependencies', { crate_id, version_num })
      : resolve('/crates/[crate_id]/dependencies', { crate_id }),
  );

  let revDepsHref = $derived(resolve('/crates/[crate_id]/reverse_dependencies', { crate_id }));

  let securityHref = $derived(resolve('/crates/[crate_id]/security', { crate_id }));

  let settingsHref = $derived(resolve('/crates/[crate_id]/settings', { crate_id }));
</script>

<div class="header" data-test-heading>
  <div class="title-row">
    <h1 class="heading">
      <span data-test-crate-name>{crate.name}</span>
      {#if version}
        <small data-test-crate-version>
          <VersionSwitcher
            store={versionStore.current}
            crateName={crate.name}
            currentNum={version.num}
            defaultNum={crate.default_version ?? undefined}
            versionHref={num => versionHref(page.route.id, page.params, crate_id, num)}
          />
        </small>
      {/if}
    </h1>

    {#if version?.yanked}
      <span class="yanked-badge" data-test-yanked>
        Yanked

        <Tooltip>
          This crate has been yanked, but it is still available for download for other crates that may be depending on
          it.
        </Tooltip>
      </span>
    {/if}
  </div>

  {#if crate.description}
    <div class="description">
      {crate.description}
    </div>
  {/if}

  {#if keywords.length !== 0}
    <ul class="keywords" aria-label="Keywords">
      {#each keywords as keyword (keyword.id)}
        <li>
          <KeywordPill keyword={keyword.id} />
        </li>
      {/each}
    </ul>
  {/if}

  {#if session.currentUser}
    <div class="follow-button">
      <CrateFollowButton crateName={crate.name} />
    </div>
  {/if}
</div>

<NavTabs.Root aria-label="{crate.name} crate subpages" class="mb-s crate-tabs">
  <NavTabs.Tab href={readmeHref} data-test-readme-tab>Readme</NavTabs.Tab>
  <NavTabs.Tab href={codeHref} active={codeActive} data-test-code-tab>Code</NavTabs.Tab>
  <NavTabs.Tab href={versionsHref} data-test-versions-tab>
    {crate.num_versions}
    {crate.num_versions === 1 ? 'Version' : 'Versions'}
  </NavTabs.Tab>
  <NavTabs.Tab href={depsHref} data-test-deps-tab>Dependencies</NavTabs.Tab>
  <NavTabs.Tab href={revDepsHref} data-test-rev-deps-tab>Dependents</NavTabs.Tab>
  <NavTabs.Tab href={securityHref} data-test-security-tab>Security</NavTabs.Tab>
  {#await ownersPromise then owners}
    {#if owners?.some(o => o.kind === 'user' && o.id === session.currentUser?.id)}
      <NavTabs.Tab href={settingsHref} data-test-settings-tab>Settings</NavTabs.Tab>
    {/if}
  {:catch}
    <!-- Ownership is unknown without the owners list, so the Settings tab stays hidden. -->
  {/await}
</NavTabs.Root>

<style>
  .header {
    --shadow: var(--surface-shadow-muted);

    padding: var(--space-s) var(--space-m);
    background-color: var(--surface);
    margin-bottom: var(--space-s);
    border-radius: 5px;
    box-shadow: var(--shadow);
  }

  .heading {
    display: inline-flex;
    align-items: baseline;
    flex-wrap: wrap;
    gap: var(--space-xs);
    margin: 0;
    padding: 0;
    word-break: break-word;
    font-size: var(--space-l);

    small {
      font-size: var(--space-m);
      font-weight: 500;
      color: var(--main-color-light);
    }
  }

  .yanked-badge {
    display: inline-block;
    margin-left: var(--space-2xs);
    margin-top: var(--space-2xs);
    /* Suppress the text-derived baseline so the synthesized baseline is the
       pill's bottom edge, letting it sit on the title's baseline. */
    overflow: hidden;

    background: light-dark(oklch(0.9 0.02 24), oklch(0.25 0.03 24));
    border-radius: var(--border-radius-pill);
    padding: var(--space-4xs) var(--space-2xs);
    font-size: calc(0.9 * var(--space-xs));
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: light-dark(oklch(0.5 0.15 24), oklch(0.8 0.07 24));
    white-space: nowrap;
    cursor: default;
  }

  .description {
    margin-top: var(--space-xs);
    font-size: calc(0.9 * var(--space-s));
    line-height: 1.35;
  }

  .keywords {
    list-style: none;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2xs);
    margin: var(--space-xs) 0 0;
    padding: 0;
    font-size: calc(0.85 * var(--space-s));
    overflow: hidden;
  }

  .follow-button {
    margin-top: var(--space-s);
  }

  @media only screen and (min-width: 751px) {
    .header {
      display: grid;
      grid-template-columns: 1fr auto;
    }

    .follow-button {
      margin: 0 calc(var(--space-s) - var(--space-m)) 0 var(--space-s);
      grid-column: 2;
      grid-row: 1;
    }

    .description,
    .keywords {
      grid-column: 1 / 3;
    }
  }

  :global(.crate-tabs) {
    /* Extend the tab bar to the screen edges, matching the readme below it */
    @media only screen and (max-width: 550px) {
      --nav-tabs-inset: var(--main-layout-padding);
      margin-inline: calc(var(--main-layout-padding) * -1);
    }
  }
</style>
