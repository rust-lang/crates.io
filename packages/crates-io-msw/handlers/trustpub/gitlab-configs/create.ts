import { db } from '../../../index.js';
import { serializeGitLabConfig } from '../../../serializers/trustpub/gitlab-config.js';
import { findCrateByName } from '../../../utils/crates.js';
import { notFoundError } from '../../../utils/handlers.js';
import { http } from '../../../utils/openapi-http.js';
import { getSession } from '../../../utils/session.js';

export default http.post('/api/v1/trusted_publishing/gitlab_configs', async ({ request, response }) => {
  let { user } = getSession();
  if (!user) {
    return response('4XX').json({ errors: [{ detail: 'must be logged in to perform that action' }] }, { status: 403 });
  }

  let body = await request.json();

  let { gitlab_config } = body;
  if (!gitlab_config) {
    return response('4XX').json({ errors: [{ detail: 'invalid request body' }] }, { status: 400 });
  }

  let { crate: crateName, namespace, project, workflow_filepath, environment } = gitlab_config;
  if (!crateName || !namespace || !project || !workflow_filepath) {
    return response('4XX').json({ errors: [{ detail: 'missing required fields' }] }, { status: 400 });
  }

  let crate = findCrateByName(crateName);
  if (!crate) return response('4XX').json(notFoundError(), { status: 404 });

  // Check if the user is an owner of the crate
  let isOwner = db.crateOwnership.findFirst(q =>
    q.where(ownership => ownership.crate.id === crate.id && ownership.user?.id === user.id),
  );
  if (!isOwner) {
    return response('4XX').json({ errors: [{ detail: 'You are not an owner of this crate' }] }, { status: 400 });
  }

  // Check if the user has a verified email
  let hasVerifiedEmail = user.emailVerified;
  if (!hasVerifiedEmail) {
    let detail = 'You must verify your email address to create a Trusted Publishing config';
    return response('4XX').json({ errors: [{ detail }] }, { status: 403 });
  }

  // Create a new GitLab config
  let config = await db.trustpubGitlabConfig.create({
    crate,
    namespace,
    namespace_id: null,
    project,
    workflow_filepath,
    environment: environment ?? null,
    created_at: new Date().toISOString(),
  });

  return response(200).json({
    gitlab_config: serializeGitLabConfig(config),
  });
});
