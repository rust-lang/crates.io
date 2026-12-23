<script module lang="ts">
  import type { components } from '@crates-io/api-client';
  import type { PlaygroundCrate } from '#lib/utils/playground.ts';

  import preview from '../../../../.storybook/preview';
  import CrateSidebar from './CrateSidebar.svelte';

  const { Story } = preview.meta({
    title: 'crate-sidebar/CrateSidebar',
    component: CrateSidebar,
    tags: ['autodocs'],
  });

  type Crate = components['schemas']['Crate'];
  type Version = components['schemas']['Version'];
  type Category = components['schemas']['Category'];
  type Owner = components['schemas']['Owner'];

  const playgroundCrates: PlaygroundCrate[] = [{ name: 'serde', version: '1.0.215', id: 'serde' }];

  const playgroundCratesPromise = Promise.resolve(playgroundCrates);
  const docsRsStatusPromise = Promise.resolve(null);
  const cdnBase = 'https://static.crates.io';

  const baseCrate: Crate = {
    id: 'serde',
    name: 'serde',
    default_version: '1.0.215',
    yanked: false,
    description: 'A generic serialization/deserialization framework',
    downloads: 234_567_890,
    recent_downloads: 12_345_678,
    updated_at: new Date(Date.now() - 2 * 24 * 60 * 60 * 1000).toISOString(),
    created_at: '2014-11-05T00:00:00Z',
    homepage: 'https://serde.rs',
    documentation: 'https://docs.rs/serde',
    repository: 'https://github.com/serde-rs/serde',
    badges: [],
    categories: null,
    exact_match: false,
    keywords: null,
    links: {
      owner_team: '/api/v1/crates/serde/owner_team',
      owner_user: '/api/v1/crates/serde/owner_user',
      owners: '/api/v1/crates/serde/owners',
      reverse_dependencies: '/api/v1/crates/serde/reverse_dependencies',
      version_downloads: '/api/v1/crates/serde/downloads',
      versions: '/api/v1/crates/serde/versions',
    },
    max_stable_version: '1.0.215',
    max_version: '1.0.215',
    newest_version: '1.0.215',
    num_versions: 215,
    trustpub_only: false,
    versions: null,
  };

  const baseVersion: Version = {
    id: 12_345,
    crate: 'serde',
    num: '1.0.215',
    yanked: false,
    created_at: new Date(Date.now() - 7 * 24 * 60 * 60 * 1000).toISOString(),
    updated_at: new Date(Date.now() - 7 * 24 * 60 * 60 * 1000).toISOString(),
    downloads: 1_234_567,
    bin_names: null,
    description: null,
    dl_path: '/api/v1/crates/serde/1.0.215/download',
    documentation: null,
    readme_path: '/api/v1/crates/serde/1.0.215/readme',
    license: 'MIT OR Apache-2.0',
    edition: '2021',
    has_lib: null,
    homepage: null,
    lib_links: null,
    rust_version: '1.56',
    repository: null,
    checksum: 'e8dfc9d19bdbf6d17e22319da49161d5d0108e4188e8b680aef6299eed22df60',
    crate_size: 123_456,
    features: {},
    linecounts: { total_code_lines: '8421' },
    published_by: null,
    trustpub_data: null,
    yank_message: null,
    audit_actions: [],
    links: {
      authors: '/api/v1/crates/serde/1.0.215/authors',
      dependencies: '/api/v1/crates/serde/1.0.215/dependencies',
      version_downloads: '/api/v1/crates/serde/1.0.215/downloads',
    },
  };

  const baseCategories: Category[] = [
    {
      id: 'encoding',
      slug: 'encoding',
      category: 'Encoding',
      description: 'Encoding and/or decoding data from one data format to another.',
      crates_cnt: 1234,
      created_at: '2014-11-05T00:00:00Z',
    },
    {
      id: 'no-std',
      slug: 'no-std',
      category: 'No standard library',
      description: 'Crates that are able to function without the Rust standard library.',
      crates_cnt: 5678,
      created_at: '2014-11-05T00:00:00Z',
    },
  ];

  const baseOwners: Owner[] = [
    {
      id: 1,
      kind: 'user',
      name: 'David Tolnay',
      login: 'dtolnay',
      avatar: 'https://avatars.githubusercontent.com/u/1940490?v=4',
      url: 'https://github.com/dtolnay',
      github_username_matches: true,
    },
    {
      id: 2,
      kind: 'user',
      name: 'Erick Tryzelaar',
      login: 'erickt',
      avatar: 'https://avatars.githubusercontent.com/u/315?v=4',
      url: 'https://github.com/erickt',
      github_username_matches: true,
    },
  ];

  const manyOwners: Owner[] = [
    ...baseOwners,
    {
      id: 3,
      kind: 'user',
      name: 'Alice',
      login: 'alice',
      avatar: 'https://avatars.githubusercontent.com/u/3?v=4',
      url: 'https://github.com/alice',
      github_username_matches: true,
    },
    {
      id: 4,
      kind: 'user',
      name: 'Bob',
      login: 'bob',
      avatar: 'https://avatars.githubusercontent.com/u/4?v=4',
      url: 'https://github.com/bob',
      github_username_matches: true,
    },
    {
      id: 5,
      kind: 'user',
      name: 'Charlie',
      login: 'charlie',
      avatar: 'https://avatars.githubusercontent.com/u/5?v=4',
      url: 'https://github.com/charlie',
      github_username_matches: true,
    },
    {
      id: 6,
      kind: 'user',
      name: 'Diana',
      login: 'diana',
      avatar: 'https://avatars.githubusercontent.com/u/6?v=4',
      url: 'https://github.com/diana',
      github_username_matches: true,
    },
  ];
</script>

<Story
  name="Default"
  args={{
    crate: baseCrate,
    version: baseVersion,
    categories: baseCategories,
    owners: baseOwners,
    playgroundCratesPromise,
    docsRsStatusPromise,
    cdnBase,
  }}
/>

<Story
  name="Yanked"
  args={{
    crate: baseCrate,
    version: { ...baseVersion, yanked: true },
    categories: baseCategories,
    owners: baseOwners,
    playgroundCratesPromise,
    docsRsStatusPromise,
    cdnBase,
  }}
/>

<Story
  name="Binary Crate"
  args={{
    crate: { ...baseCrate, id: 'cargo-watch', name: 'cargo-watch' },
    version: { ...baseVersion, bin_names: ['cargo-watch'], has_lib: false },
    categories: baseCategories,
    owners: baseOwners,
    playgroundCratesPromise,
    docsRsStatusPromise,
    cdnBase,
  }}
/>

<Story
  name="Many Owners"
  args={{
    crate: baseCrate,
    version: baseVersion,
    categories: baseCategories,
    owners: manyOwners,
    playgroundCratesPromise,
    docsRsStatusPromise,
    cdnBase,
  }}
/>

<Story
  name="Deduplicated Links"
  args={{
    crate: {
      ...baseCrate,
      homepage: 'https://github.com/serde-rs/serde',
      repository: 'https://github.com/serde-rs/serde',
    },
    version: baseVersion,
    categories: baseCategories,
    owners: baseOwners,
    playgroundCratesPromise,
    docsRsStatusPromise,
    cdnBase,
  }}
/>

<Story
  name="Minimal"
  args={{
    crate: { ...baseCrate, homepage: null, repository: null },
    version: { ...baseVersion, rust_version: null, edition: null, license: null, crate_size: 0, linecounts: {} },
    categories: [],
    owners: baseOwners,
    playgroundCratesPromise,
    docsRsStatusPromise,
    cdnBase,
  }}
/>
