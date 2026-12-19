import { expect, test } from 'vitest';

import { db } from '../../index.js';

test('returns 404 for unknown crates', async function () {
  let response = await fetch('/api/v1/crates/foo');
  expect(response.status).toBe(404);
  expect(await response.json()).toMatchInlineSnapshot(`
    {
      "errors": [
        {
          "detail": "Not Found",
        },
      ],
    }
  `);
});

test('returns a crate object for known crates', async function () {
  let crate = await db.crate.create({ name: 'rand' });
  await db.version.create({ crate, num: '1.0.0-beta.1' });

  let response = await fetch('/api/v1/crates/rand');
  expect(response.status).toBe(200);
  expect(await response.json()).toMatchInlineSnapshot(`
    {
      "categories": [],
      "crate": {
        "badges": [],
        "categories": [],
        "created_at": "2010-06-16T21:30:45Z",
        "default_version": "1.0.0-beta.1",
        "description": "This is the description for the crate called "rand"",
        "documentation": null,
        "downloads": 37035,
        "exact_match": false,
        "homepage": null,
        "id": "rand",
        "keywords": [],
        "links": {
          "owner_team": "/api/v1/crates/rand/owner_team",
          "owner_user": "/api/v1/crates/rand/owner_user",
          "owners": "/api/v1/crates/rand/owners",
          "reverse_dependencies": "/api/v1/crates/rand/reverse_dependencies",
          "version_downloads": "/api/v1/crates/rand/downloads",
          "versions": "/api/v1/crates/rand/versions",
        },
        "max_stable_version": null,
        "max_version": "1.0.0-beta.1",
        "name": "rand",
        "newest_version": "1.0.0-beta.1",
        "num_versions": 1,
        "recent_downloads": 321,
        "repository": null,
        "trustpub_only": false,
        "updated_at": "2017-02-24T12:34:56Z",
        "versions": [
          1,
        ],
        "yanked": false,
      },
      "keywords": [],
      "versions": [
        {
          "audit_actions": [],
          "bin_names": null,
          "checksum": "0000000000000000000000000000000000000000000000000000000000000000",
          "crate": "rand",
          "crate_size": 162963,
          "created_at": "2010-06-16T21:30:45Z",
          "description": null,
          "dl_path": "/api/v1/crates/rand/1.0.0-beta.1/download",
          "documentation": null,
          "downloads": 3702,
          "edition": null,
          "features": {},
          "has_lib": null,
          "homepage": null,
          "id": 1,
          "lib_links": null,
          "lib_name": null,
          "license": "MIT",
          "linecounts": {
            "languages": {
              "JavaScript": {
                "code_lines": 325,
                "comment_lines": 80,
                "files": 8,
              },
              "TypeScript": {
                "code_lines": 195,
                "comment_lines": 10,
                "files": 2,
              },
            },
            "total_code_lines": 520,
            "total_comment_lines": 90,
          },
          "links": {
            "authors": "/api/v1/crates/rand/1.0.0-beta.1/authors",
            "dependencies": "/api/v1/crates/rand/1.0.0-beta.1/dependencies",
            "version_downloads": "/api/v1/crates/rand/1.0.0-beta.1/downloads",
          },
          "num": "1.0.0-beta.1",
          "published_by": null,
          "readme_path": "/api/v1/crates/rand/1.0.0-beta.1/readme",
          "repository": null,
          "rust_version": null,
          "trustpub_data": null,
          "updated_at": "2017-02-24T12:34:56Z",
          "yank_message": null,
          "yanked": false,
        },
      ],
    }
  `);
});

test('works for non-canonical names', async function () {
  let crate = await db.crate.create({ name: 'foo-bar' });
  await db.version.create({ crate, num: '1.0.0-beta.1' });

  let response = await fetch('/api/v1/crates/foo_bar');
  expect(response.status).toBe(200);
  expect(await response.json()).toMatchInlineSnapshot(`
    {
      "categories": [],
      "crate": {
        "badges": [],
        "categories": [],
        "created_at": "2010-06-16T21:30:45Z",
        "default_version": "1.0.0-beta.1",
        "description": "This is the description for the crate called "foo-bar"",
        "documentation": null,
        "downloads": 37035,
        "exact_match": false,
        "homepage": null,
        "id": "foo-bar",
        "keywords": [],
        "links": {
          "owner_team": "/api/v1/crates/foo-bar/owner_team",
          "owner_user": "/api/v1/crates/foo-bar/owner_user",
          "owners": "/api/v1/crates/foo-bar/owners",
          "reverse_dependencies": "/api/v1/crates/foo-bar/reverse_dependencies",
          "version_downloads": "/api/v1/crates/foo-bar/downloads",
          "versions": "/api/v1/crates/foo-bar/versions",
        },
        "max_stable_version": null,
        "max_version": "1.0.0-beta.1",
        "name": "foo-bar",
        "newest_version": "1.0.0-beta.1",
        "num_versions": 1,
        "recent_downloads": 321,
        "repository": null,
        "trustpub_only": false,
        "updated_at": "2017-02-24T12:34:56Z",
        "versions": [
          1,
        ],
        "yanked": false,
      },
      "keywords": [],
      "versions": [
        {
          "audit_actions": [],
          "bin_names": null,
          "checksum": "0000000000000000000000000000000000000000000000000000000000000000",
          "crate": "foo-bar",
          "crate_size": 162963,
          "created_at": "2010-06-16T21:30:45Z",
          "description": null,
          "dl_path": "/api/v1/crates/foo-bar/1.0.0-beta.1/download",
          "documentation": null,
          "downloads": 3702,
          "edition": null,
          "features": {},
          "has_lib": null,
          "homepage": null,
          "id": 1,
          "lib_links": null,
          "lib_name": null,
          "license": "MIT",
          "linecounts": {
            "languages": {
              "JavaScript": {
                "code_lines": 325,
                "comment_lines": 80,
                "files": 8,
              },
              "TypeScript": {
                "code_lines": 195,
                "comment_lines": 10,
                "files": 2,
              },
            },
            "total_code_lines": 520,
            "total_comment_lines": 90,
          },
          "links": {
            "authors": "/api/v1/crates/foo-bar/1.0.0-beta.1/authors",
            "dependencies": "/api/v1/crates/foo-bar/1.0.0-beta.1/dependencies",
            "version_downloads": "/api/v1/crates/foo-bar/1.0.0-beta.1/downloads",
          },
          "num": "1.0.0-beta.1",
          "published_by": null,
          "readme_path": "/api/v1/crates/foo-bar/1.0.0-beta.1/readme",
          "repository": null,
          "rust_version": null,
          "trustpub_data": null,
          "updated_at": "2017-02-24T12:34:56Z",
          "yank_message": null,
          "yanked": false,
        },
      ],
    }
  `);
});

test('includes related versions', async function () {
  let crate = await db.crate.create({ name: 'rand' });
  await db.version.create({ crate, num: '1.0.0' });
  await db.version.create({ crate, num: '1.1.0' });
  await db.version.create({ crate, num: '1.2.0' });

  let response = await fetch('/api/v1/crates/rand');
  expect(response.status).toBe(200);

  let responsePayload = await response.json();
  expect(responsePayload.crate.versions).toMatchInlineSnapshot(`
    [
      1,
      2,
      3,
    ]
  `);
  expect(responsePayload.versions).toMatchInlineSnapshot(`
    [
      {
        "audit_actions": [],
        "bin_names": null,
        "checksum": "0000000000000000000000000000000000000000000000000000000000000000",
        "crate": "rand",
        "crate_size": 488889,
        "created_at": "2010-06-16T21:30:45Z",
        "description": null,
        "dl_path": "/api/v1/crates/rand/1.2.0/download",
        "documentation": null,
        "downloads": 11106,
        "edition": null,
        "features": {},
        "has_lib": null,
        "homepage": null,
        "id": 3,
        "lib_links": null,
        "lib_name": null,
        "license": "MIT/Apache-2.0",
        "linecounts": {
          "languages": {
            "Python": {
              "code_lines": 421,
              "comment_lines": 64,
              "files": 8,
            },
          },
          "total_code_lines": 421,
          "total_comment_lines": 64,
        },
        "links": {
          "authors": "/api/v1/crates/rand/1.2.0/authors",
          "dependencies": "/api/v1/crates/rand/1.2.0/dependencies",
          "version_downloads": "/api/v1/crates/rand/1.2.0/downloads",
        },
        "num": "1.2.0",
        "published_by": null,
        "readme_path": "/api/v1/crates/rand/1.2.0/readme",
        "repository": null,
        "rust_version": null,
        "trustpub_data": null,
        "updated_at": "2017-02-24T12:34:56Z",
        "yank_message": null,
        "yanked": false,
      },
      {
        "audit_actions": [],
        "bin_names": null,
        "checksum": "0000000000000000000000000000000000000000000000000000000000000000",
        "crate": "rand",
        "crate_size": 325926,
        "created_at": "2010-06-16T21:30:45Z",
        "description": null,
        "dl_path": "/api/v1/crates/rand/1.1.0/download",
        "documentation": null,
        "downloads": 7404,
        "edition": null,
        "features": {},
        "has_lib": null,
        "homepage": null,
        "id": 2,
        "lib_links": null,
        "lib_name": null,
        "license": "Apache-2.0",
        "linecounts": {
          "languages": {
            "CSS": {
              "code_lines": 503,
              "comment_lines": 42,
              "files": 2,
            },
            "Python": {
              "code_lines": 284,
              "comment_lines": 91,
              "files": 3,
            },
            "TypeScript": {
              "code_lines": 332,
              "comment_lines": 83,
              "files": 7,
            },
          },
          "total_code_lines": 1119,
          "total_comment_lines": 216,
        },
        "links": {
          "authors": "/api/v1/crates/rand/1.1.0/authors",
          "dependencies": "/api/v1/crates/rand/1.1.0/dependencies",
          "version_downloads": "/api/v1/crates/rand/1.1.0/downloads",
        },
        "num": "1.1.0",
        "published_by": null,
        "readme_path": "/api/v1/crates/rand/1.1.0/readme",
        "repository": null,
        "rust_version": null,
        "trustpub_data": null,
        "updated_at": "2017-02-24T12:34:56Z",
        "yank_message": null,
        "yanked": false,
      },
      {
        "audit_actions": [],
        "bin_names": null,
        "checksum": "0000000000000000000000000000000000000000000000000000000000000000",
        "crate": "rand",
        "crate_size": 162963,
        "created_at": "2010-06-16T21:30:45Z",
        "description": null,
        "dl_path": "/api/v1/crates/rand/1.0.0/download",
        "documentation": null,
        "downloads": 3702,
        "edition": null,
        "features": {},
        "has_lib": null,
        "homepage": null,
        "id": 1,
        "lib_links": null,
        "lib_name": null,
        "license": "MIT",
        "linecounts": {
          "languages": {
            "JavaScript": {
              "code_lines": 325,
              "comment_lines": 80,
              "files": 8,
            },
            "TypeScript": {
              "code_lines": 195,
              "comment_lines": 10,
              "files": 2,
            },
          },
          "total_code_lines": 520,
          "total_comment_lines": 90,
        },
        "links": {
          "authors": "/api/v1/crates/rand/1.0.0/authors",
          "dependencies": "/api/v1/crates/rand/1.0.0/dependencies",
          "version_downloads": "/api/v1/crates/rand/1.0.0/downloads",
        },
        "num": "1.0.0",
        "published_by": null,
        "readme_path": "/api/v1/crates/rand/1.0.0/readme",
        "repository": null,
        "rust_version": null,
        "trustpub_data": null,
        "updated_at": "2017-02-24T12:34:56Z",
        "yank_message": null,
        "yanked": false,
      },
    ]
  `);
});

test('includes related categories', async function () {
  let noStd = await db.category.create({ category: 'no-std' });
  await db.category.create({ category: 'cli' });
  let crate = await db.crate.create({ name: 'rand', categories: [noStd] });
  await db.version.create({ crate });

  let response = await fetch('/api/v1/crates/rand');
  expect(response.status).toBe(200);

  let responsePayload = await response.json();
  expect(responsePayload.crate.categories).toMatchInlineSnapshot(`
    [
      "no-std",
    ]
  `);
  expect(responsePayload.categories).toMatchInlineSnapshot(`
    [
      {
        "category": "no-std",
        "crates_cnt": 1,
        "created_at": "2010-06-16T21:30:45Z",
        "description": "This is the description for the category called "no-std"",
        "id": "no-std",
        "slug": "no-std",
      },
    ]
  `);
});

test('includes related keywords', async function () {
  let noStd = await db.keyword.create({ keyword: 'no-std' });
  await db.keyword.create({ keyword: 'cli' });
  let crate = await db.crate.create({ name: 'rand', keywords: [noStd] });
  await db.version.create({ crate });

  let response = await fetch('/api/v1/crates/rand');
  expect(response.status).toBe(200);

  let responsePayload = await response.json();
  expect(responsePayload.crate.keywords).toMatchInlineSnapshot(`
    [
      "no-std",
    ]
  `);
  expect(responsePayload.keywords).toMatchInlineSnapshot(`
    [
      {
        "crates_cnt": 1,
        "created_at": "2010-06-16T21:30:45Z",
        "id": "no-std",
        "keyword": "no-std",
      },
    ]
  `);
});

test('without versions included', async function () {
  await db.category.create({ category: 'no-std' });
  await db.category.create({ category: 'cli' });
  await db.keyword.create({ keyword: 'no-std' });
  await db.keyword.create({ keyword: 'cli' });
  let crate = await db.crate.create({ name: 'rand' });
  await db.version.create({ crate, num: '1.0.0' });
  await db.version.create({ crate, num: '1.1.0' });
  await db.version.create({ crate, num: '1.2.0' });

  let req = await fetch('/api/v1/crates/rand');
  let expected = await req.json();

  let response = await fetch('/api/v1/crates/rand?include=keywords,categories');
  expect(response.status).toBe(200);

  let responsePayload = await response.json();
  expect(responsePayload).toEqual({
    ...expected,
    crate: {
      ...expected.crate,
      versions: null,
    },
    versions: null,
  });
});

test('includes default_version', async function () {
  let crate = await db.crate.create({ name: 'rand' });
  await db.version.create({ crate, num: '1.0.0' });
  await db.version.create({ crate, num: '1.1.0' });
  await db.version.create({ crate, num: '1.2.0' });

  let req = await fetch('/api/v1/crates/rand');
  let expected = await req.json();

  let response = await fetch('/api/v1/crates/rand?include=default_version');
  expect(response.status).toBe(200);

  let responsePayload = await response.json();
  let default_version = expected.versions.find(
    (it: { num: string }) => it.num === responsePayload.crate.default_version,
  );
  expect(responsePayload).toEqual({
    ...expected,
    crate: {
      ...expected.crate,
      categories: null,
      keywords: null,
      versions: null,
    },
    categories: null,
    keywords: null,
    versions: [default_version],
  });

  let resp_both = await fetch('/api/v1/crates/rand?include=versions,default_version');
  expect(response.status).toBe(200);
  expect(await resp_both.json()).toEqual({
    ...expected,
    crate: {
      ...expected.crate,
      categories: null,
      keywords: null,
    },
    categories: null,
    keywords: null,
  });
});

test('calculates max versions in semver order', async function () {
  let crate = await db.crate.create({ name: 'rand' });
  await db.version.create({ crate, num: '1.2.0' });
  await db.version.create({ crate, num: '1.10.0-beta.1' });
  await db.version.create({ crate, num: '1.9.0' });
  await db.version.create({ crate, num: '1.11.0', yanked: true });

  let response = await fetch('/api/v1/crates/rand');
  expect(response.status).toBe(200);

  let { crate: payload } = await response.json();
  expect(payload.max_version).toBe('1.10.0-beta.1');
  expect(payload.max_stable_version).toBe('1.9.0');
});

test('calculates newest version by publish date', async function () {
  let crate = await db.crate.create({ name: 'rand' });
  await db.version.create({
    crate,
    num: '1.0.0',
    created_at: '2020-01-01T00:00:00Z',
    updated_at: '2020-03-01T00:00:00Z',
  });
  await db.version.create({
    crate,
    num: '0.9.0',
    created_at: '2020-02-01T00:00:00Z',
    updated_at: '2020-02-01T00:00:00Z',
  });

  let response = await fetch('/api/v1/crates/rand');
  expect(response.status).toBe(200);

  let { crate: payload } = await response.json();
  expect(payload.newest_version).toBe('0.9.0');
});
