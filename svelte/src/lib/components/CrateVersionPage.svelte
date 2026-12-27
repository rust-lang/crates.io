<script lang="ts">
  import type { components } from '@crates-io/api-client';
  import type { DownloadChartData } from '#lib/components/download-chart/data.ts';
  import type { NativeReplacement } from '#lib/data/native-replacements.ts';
  import type { DocsRsStatus } from '#lib/utils/docs-rs.ts';
  import type { PlaygroundCrate } from '#lib/utils/playground.ts';
  import type { Unmaintained } from '#lib/utils/rustsec.ts';

  import { resolve } from '$app/paths';

  import { loadMermaid } from '#lib/attachments/mermaid.ts';
  import CrateSidebar from '#lib/components/crate-sidebar/CrateSidebar.svelte';
  import CrateHeader from '#lib/components/CrateHeader.svelte';
  import DownloadChart from '#lib/components/download-chart/DownloadChart.svelte';
  import * as Dropdown from '#lib/components/dropdown/index.ts';
  import Icon from '#lib/components/Icon.svelte';
  import NativeReplacementBanner from '#lib/components/NativeReplacementBanner.svelte';
  import ReadmePlaceholder from '#lib/components/ReadmePlaceholder.svelte';
  import RenderedHtml from '#lib/components/RenderedHtml.svelte';
  import UnmaintainedBanner from '#lib/components/UnmaintainedBanner.svelte';
  import { loadReadme } from '#lib/utils/readme.ts';

  type Crate = components['schemas']['Crate'];
  type Version = components['schemas']['Version'];
  type Category = components['schemas']['Category'];
  type Keyword = components['schemas']['Keyword'];
  type Owner = components['schemas']['Owner'];

  interface Props {
    crate: Crate;
    version: Version;
    categories?: Category[];
    keywords?: Keyword[];
    ownersPromise: Promise<Owner[]>;
    requestedVersion?: string;
    readmePromise: Promise<string | null>;
    playgroundCratesPromise: Promise<PlaygroundCrate[]>;
    docsRsStatusPromise: Promise<DocsRsStatus | null>;
    cdnBase: string;
    downloadsPromise: Promise<DownloadChartData>;
    nativeReplacement?: NativeReplacement;
    unmaintained: Unmaintained | null;
  }

  let {
    crate,
    version,
    categories = [],
    keywords = [],
    ownersPromise,
    requestedVersion,
    readmePromise,
    playgroundCratesPromise,
    docsRsStatusPromise,
    cdnBase,
    downloadsPromise,
    nativeReplacement,
    unmaintained,
  }: Props = $props();
  let owners: Owner[] = $state([]);

  $effect(() => {
    ownersPromise.then(data => (owners = data)).catch(() => (owners = []));
  });

  let numberFormat = new Intl.NumberFormat();
  let stackedGraph = $state(true);

  let downloadsContext = $derived(requestedVersion ? version : crate);

  // A retry overrides the current request until navigation supplies a new one.
  let activeReadmePromise = $derived(readmePromise);

  // Ensure the mermaid library is loaded before the README is rendered,
  // so that the `renderMermaids` attachment can use it synchronously.
  let readmeWithMermaid = $derived(
    activeReadmePromise.then(async html => {
      if (html?.includes('language-mermaid')) {
        await loadMermaid().catch(error => console.error(error));
      }
      return html;
    }),
  );

  function retryReadme() {
    activeReadmePromise = loadReadme(fetch, crate.name, version.num);
  }

  // `forOnMount` is mainly useful for visits with a non-prefix URI fragment. Since the README is
  // not rendered yet, the browser cannot scroll to the target automatically, so we need to trigger
  // the scroll once the README is rendered.
  function scrollToReadmeFragment(forOnMount = false) {
    let id;
    try {
      id = decodeURIComponent(location.hash.slice(1));
    } catch {
      return;
    }

    if (!id) return;

    let target = document.getElementById(id);
    if (target) {
      if (forOnMount) target.scrollIntoView();
      return;
    }

    if (id) {
      document.getElementById(`user-content-${id}`)?.scrollIntoView();
    }
  }

  function handleReadmeClick(event: MouseEvent) {
    let link = (event.target as Element).closest('a');
    if (link?.href === location.href) {
      scrollToReadmeFragment();
    }
  }
</script>

<svelte:window onhashchange={() => scrollToReadmeFragment()} />
<svelte:document onclick={handleReadmeClick} />

<CrateHeader {crate} {version} versionNum={requestedVersion} {keywords} {ownersPromise} />

{#if unmaintained}
  <div class="banner">
    <UnmaintainedBanner {unmaintained} />
  </div>
{/if}

{#if nativeReplacement}
  <div class="banner">
    <NativeReplacementBanner replacement={nativeReplacement} />
  </div>
{/if}

<div class="crate-info">
  <div class="docs" data-test-docs>
    {#await readmeWithMermaid}
      <ReadmePlaceholder />
    {:then readme}
      {#if readme}
        <article aria-label="Readme" {@attach () => scrollToReadmeFragment(true)} data-test-readme>
          <RenderedHtml html={readme} />
        </article>
      {:else}
        <div class="no-readme" data-test-no-readme>
          {crate.name} v{version.num} appears to have no <code>README.md</code> file
        </div>
      {/if}
    {:catch}
      <div class="readme-error" data-test-readme-error>
        Failed to load <code>README</code> file for {crate.name} v{version.num}
        <button type="button" class="retry-button button" data-test-retry-button onclick={retryReadme}>Retry</button>
      </div>
    {/await}
  </div>

  <div class="sidebar">
    <CrateSidebar
      {crate}
      {version}
      {categories}
      {owners}
      requestedVersion={requestedVersion !== undefined}
      {playgroundCratesPromise}
      {docsRsStatusPromise}
      {cdnBase}
    />
  </div>
</div>

<div class="crate-downloads">
  <div class="stats">
    {#if 'num' in downloadsContext && downloadsContext.num}
      <h3 data-test-crate-stats-label>
        Stats Overview for {downloadsContext.num}
        <a href={resolve('/crates/[crate_id]', { crate_id: crate.id })}>(see all)</a>
      </h3>
    {:else}
      <h3 data-test-crate-stats-label>Stats Overview</h3>
    {/if}

    <!-- `recent_downloads` and `num_versions` cover the whole crate, so they are not shown for a single version. -->
    {#if !requestedVersion && crate.recent_downloads != null}
      <div class="stat" data-test-recent-downloads>
        <span class="num">
          <span class="stat-icon"><Icon class="i-mdi:download" /></span>
          <span class="num__align">{numberFormat.format(crate.recent_downloads)}</span>
        </span>
        <span class="text--small">Recent downloads</span>
      </div>
    {/if}

    <div class="stat">
      <span class="num">
        <span class="stat-icon"><Icon class="i-mdi:download" /></span>
        <span class="num__align">{numberFormat.format(downloadsContext.downloads)}</span>
      </span>
      <span class="text--small">Downloads all time</span>
    </div>

    {#if !requestedVersion}
      <div class="stat" data-test-versions-published>
        <span class="num">
          <span class="stat-icon"><Icon class="i-mdi:cube-outline" /></span>
          <span class="num__align">{crate.num_versions}</span>
        </span>
        <span class="text--small">Versions published</span>
      </div>
    {/if}
  </div>

  <div class="graph">
    <h4>Downloads over the last 90 days</h4>
    <div class="toggle-stacked">
      <span class="toggle-stacked-label">Display as </span>
      <Dropdown.Root>
        <Dropdown.Trigger class="trigger">
          <span class="trigger-label">
            {stackedGraph ? 'Stacked' : 'Unstacked'}
          </span>
        </Dropdown.Trigger>
        <Dropdown.Menu placement="bottom-end">
          <Dropdown.Item>
            <button type="button" class="dropdown-button" onclick={() => (stackedGraph = true)}>Stacked</button>
          </Dropdown.Item>
          <Dropdown.Item>
            <button type="button" class="dropdown-button" onclick={() => (stackedGraph = false)}>Unstacked</button>
          </Dropdown.Item>
        </Dropdown.Menu>
      </Dropdown.Root>
    </div>
    {#await downloadsPromise then downloads}
      <div class="graph-data">
        <DownloadChart data={downloads} stacked={stackedGraph} />
      </div>
    {:catch}
      <div class="graph-error">Failed to load download data</div>
    {/await}
  </div>
</div>

<style>
  .banner {
    margin-bottom: var(--space-m);
  }

  .crate-info {
    @media only screen and (min-width: 890px) {
      display: grid;
      grid-template-columns: minmax(0, 7fr) minmax(0, 3fr);
    }
  }

  .docs {
    --shadow: var(--surface-shadow-muted);

    margin-bottom: var(--space-l);
    padding: var(--space-m) var(--space-l);
    background-color: var(--surface);
    border-radius: var(--border-radius-small);
    box-shadow: var(--shadow);

    @media only screen and (max-width: 550px) {
      margin-left: calc(var(--main-layout-padding) * -1);
      margin-right: calc(var(--main-layout-padding) * -1);
      border-radius: 0;
    }

    @media only screen and (min-width: 890px) {
      margin-bottom: 0;
    }
  }

  .sidebar {
    @media only screen and (min-width: 890px) {
      margin-top: var(--space-m);
      margin-left: var(--space-m);
    }
  }

  .crate-downloads {
    display: flex;
    flex-wrap: wrap;
    margin-top: var(--space-l);
    border-top: 5px solid var(--gray-border);

    h3 {
      width: 100%;
    }
  }

  .stats {
    flex-grow: 7;
    display: flex;
    flex-wrap: wrap;
  }

  .stat {
    border-left: 1px solid var(--gray-border);
    padding: var(--space-s) var(--space-m);
    display: flex;
    flex-wrap: wrap;
    flex-direction: column;
    flex-grow: 1;

    .num {
      font-size: 160%;
      font-weight: bold;
      margin-bottom: var(--space-xs);

      .stat-icon {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        width: 1.25em;
        height: 1.25em;
        margin-right: var(--space-3xs);
        background-color: white;
        border-radius: 50%;
        color: #b13b89;
        --icon-size: 0.7em;
      }
    }
  }

  .no-readme,
  .readme-error {
    padding: var(--space-l) var(--space-s);
    text-align: center;
    font-size: 20px;
    font-weight: 300;
    overflow-wrap: break-word;
    line-height: var(--line-height-body);

    code {
      font-size: 18px;
      font-weight: 500;
    }
  }

  .retry-button {
    display: block;
    text-align: center;
    margin: var(--space-s) auto 0;
  }

  .graph {
    flex-grow: 10;
    width: 100%;
    margin: var(--space-xs) 0 var(--space-m);

    h4 {
      color: var(--main-color-light);
      float: left;
    }

    @media only percy {
      display: none;
    }
  }

  .graph-data {
    clear: both;
  }

  .graph-error {
    clear: both;
    padding: var(--space-l) var(--space-s);
    text-align: center;
    font-size: 20px;
    font-weight: 300;
  }

  .toggle-stacked {
    float: right;
    margin-top: calc(1.33em - 10px);
    margin-bottom: calc(1.33em - 10px);

    :global(.trigger) {
      background-color: var(--main-bg-dark);
      font-size: 85%;
      padding: 10px;
      border: none;
      border-radius: 5px;
    }

    .trigger-label {
      min-width: 65px;
    }
  }

  .dropdown-button {
    background: none;
    border: 0;
  }
</style>
