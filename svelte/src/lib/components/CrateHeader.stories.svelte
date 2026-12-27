<script module lang="ts">
  import type { components } from '@crates-io/api-client';

  import SessionDecorator from '#lib/storybook/SessionDecorator.svelte';
  import VersionStoreDecorator from '#lib/storybook/VersionStoreDecorator.svelte';
  import preview from '../../../.storybook/preview';
  import CrateHeader from './CrateHeader.svelte';

  const { Story } = preview.meta({
    title: 'CrateHeader',
    component: CrateHeader,
    tags: ['autodocs'],
    decorators: [() => ({ Component: VersionStoreDecorator, props: { crateName: 'serde' } })],
  });

  type AuthenticatedUser = components['schemas']['AuthenticatedUser'];
  type Crate = components['schemas']['Crate'];
  type Owner = components['schemas']['Owner'];
  type Version = components['schemas']['Version'];
  type Keyword = components['schemas']['Keyword'];

  const ownerUser: AuthenticatedUser = {
    id: 42,
    created_at: null,
    login: 'johndoe',
    name: 'John Doe',
    avatar: 'https://avatars.githubusercontent.com/u/1234567?v=4',
    email: 'john@example.com',
    email_verified: true,
    email_verification_sent: true,
    is_admin: false,
    publish_notifications: true,
    url: 'https://github.com/johndoe',
  };

  const owners: Owner[] = [
    {
      id: 42,
      login: 'johndoe',
      kind: 'user',
      url: 'https://github.com/johndoe',
      name: 'John Doe',
      avatar: 'https://avatars.githubusercontent.com/u/1234567?v=4',
      github_username_matches: true,
    },
  ];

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
    created_at: '2024-01-15T10:00:00Z',
    updated_at: '2024-01-15T10:00:00Z',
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
    linecounts: {},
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

  const sampleKeywords: Keyword[] = [
    { id: 'serialization', keyword: 'serialization', crates_cnt: 1234, created_at: '2015-01-01T00:00:00Z' },
    { id: 'encoding', keyword: 'encoding', crates_cnt: 567, created_at: '2015-01-01T00:00:00Z' },
    { id: 'json', keyword: 'json', crates_cnt: 890, created_at: '2015-01-01T00:00:00Z' },
  ];
</script>

<Story name="Default" args={{ crate: baseCrate }} />

<Story name="With Version" args={{ crate: baseCrate, version: baseVersion, versionNum: '1.0.215' }} />

<Story
  name="With Keywords"
  args={{
    crate: baseCrate,
    version: baseVersion,
    versionNum: '1.0.215',
    keywords: sampleKeywords,
  }}
/>

<Story
  name="Yanked Version"
  args={{
    crate: baseCrate,
    version: {
      ...baseVersion,
      yanked: true,
    },
    versionNum: '1.0.215',
    keywords: sampleKeywords,
  }}
/>

<Story
  name="No Description"
  args={{
    crate: {
      ...baseCrate,
      description: null,
    },
    version: baseVersion,
    versionNum: '1.0.215',
  }}
/>

<Story
  name="Single Version"
  args={{
    crate: {
      ...baseCrate,
      num_versions: 1,
    },
    version: baseVersion,
    versionNum: '1.0.215',
  }}
/>

<Story
  name="Long Crate Name"
  args={{
    crate: {
      ...baseCrate,
      id: 'some-very-very-very-very-very-very-long-crate-name',
      name: 'some-very-very-very-very-very-very-long-crate-name',
    },
    version: baseVersion,
    versionNum: '1.0.215',
    keywords: sampleKeywords,
  }}
/>

<Story
  name="Long Description"
  args={{
    crate: {
      ...baseCrate,
      description:
        'This is a very long description that explains what this crate does in great detail. It includes information about the serialization framework, the supported formats, and the various features that make it useful for Rust developers who need to serialize and deserialize data structures.',
    },
    version: baseVersion,
    versionNum: '1.0.215',
  }}
/>

<Story name="Crate Owner" asChild>
  <SessionDecorator user={ownerUser}>
    <CrateHeader
      crate={baseCrate}
      version={baseVersion}
      versionNum="1.0.215"
      keywords={sampleKeywords}
      ownersPromise={Promise.resolve(owners)}
    />
  </SessionDecorator>
</Story>
