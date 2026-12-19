import { expect, test } from 'vitest';

import { db } from '../../index.js';

test('returns 404 for unknown crates', async function () {
  let response = await fetch('/api/v1/crates/foo/downloads');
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

test('empty case', async function () {
  await db.crate.create({ name: 'rand' });

  let response = await fetch('/api/v1/crates/rand/downloads');
  expect(response.status).toBe(200);
  expect(await response.json()).toMatchInlineSnapshot(`
    {
      "meta": {
        "extra_downloads": [],
      },
      "version_downloads": [],
    }
  `);
});

test('returns a list of version downloads belonging to the specified crate version', async function () {
  let crate = await db.crate.create({ name: 'rand' });
  let versions = await Promise.all(Array.from({ length: 2 }, () => db.version.create({ crate })));
  await db.versionDownload.create({ version: versions[0], date: '2020-01-13' });
  await db.versionDownload.create({ version: versions[1], date: '2020-01-14' });
  await db.versionDownload.create({ version: versions[1], date: '2020-01-15' });

  let response = await fetch('/api/v1/crates/rand/downloads');
  expect(response.status).toBe(200);
  expect(await response.json()).toMatchInlineSnapshot(`
    {
      "meta": {
        "extra_downloads": [],
      },
      "version_downloads": [
        {
          "date": "2020-01-13",
          "downloads": 7035,
          "version": 1,
        },
        {
          "date": "2020-01-14",
          "downloads": 14070,
          "version": 2,
        },
        {
          "date": "2020-01-15",
          "downloads": 21105,
          "version": 2,
        },
      ],
    }
  `);
});

test('includes related versions', async function () {
  let crate = await db.crate.create({ name: 'rand' });
  let versions = await Promise.all(Array.from({ length: 2 }, () => db.version.create({ crate })));
  await db.versionDownload.create({ version: versions[0], date: '2020-01-13' });
  await db.versionDownload.create({ version: versions[1], date: '2020-01-14' });
  await db.versionDownload.create({ version: versions[1], date: '2020-01-15' });

  let response = await fetch('/api/v1/crates/rand/downloads?include=versions');
  expect(response.status).toBe(200);
  expect(await response.json()).toMatchInlineSnapshot(`
    {
      "meta": {
        "extra_downloads": [],
      },
      "version_downloads": [
        {
          "date": "2020-01-13",
          "downloads": 7035,
          "version": 1,
        },
        {
          "date": "2020-01-14",
          "downloads": 14070,
          "version": 2,
        },
        {
          "date": "2020-01-15",
          "downloads": 21105,
          "version": 2,
        },
      ],
      "versions": [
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
        {
          "audit_actions": [],
          "bin_names": null,
          "checksum": "0000000000000000000000000000000000000000000000000000000000000000",
          "crate": "rand",
          "crate_size": 325926,
          "created_at": "2010-06-16T21:30:45Z",
          "description": null,
          "dl_path": "/api/v1/crates/rand/1.0.1/download",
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
            "authors": "/api/v1/crates/rand/1.0.1/authors",
            "dependencies": "/api/v1/crates/rand/1.0.1/dependencies",
            "version_downloads": "/api/v1/crates/rand/1.0.1/downloads",
          },
          "num": "1.0.1",
          "published_by": null,
          "readme_path": "/api/v1/crates/rand/1.0.1/readme",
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
  await db.crate.create({ name: 'foo-bar' });

  let response = await fetch('/api/v1/crates/foo_bar/downloads');
  expect(response.status).toBe(200);
});
