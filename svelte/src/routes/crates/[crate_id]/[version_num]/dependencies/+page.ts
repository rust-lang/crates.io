import type { PageLoadEvent } from './$types';

import { createClient } from '@crates-io/api-client';

import { loadNativeReplacements } from '#lib/data/native-replacements.ts';
import { loadApi } from '#lib/utils/api.ts';
import { loadCrateDescriptions } from '#lib/utils/crate-descriptions.ts';

export async function load({ fetch, params }: PageLoadEvent) {
  let client = createClient({ fetch });

  let crateName = params.crate_id;
  let versionNum = params.version_num;

  let [dependencies, nativeReplacements] = await Promise.all([
    loadDependencies(client, crateName, versionNum),
    loadNativeReplacements(fetch),
  ]);

  let descriptionMap = loadCrateDescriptions(
    client,
    dependencies.map(d => d.crate_id),
  );

  return { dependencies, descriptionMap, nativeReplacements };
}

async function loadDependencies(client: ReturnType<typeof createClient>, name: string, version: string) {
  let { dependencies } = await loadApi(
    client.GET('/api/v1/crates/{name}/{version}/dependencies', { params: { path: { name, version } } }),
    { message: `${name}: Failed to load dependencies` },
  );

  return dependencies;
}
