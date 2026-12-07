import { db } from '../../index.js';
import { serializeDependency } from '../../serializers/dependency.js';
import { findCrateByName } from '../../utils/crates.js';
import { notFoundError } from '../../utils/handlers.js';
import { http } from '../../utils/openapi-http.js';

export default http.get('/api/v1/crates/{name}/{version}/dependencies', ({ params, response }) => {
  let crate = findCrateByName(params.name);
  if (!crate) return response('4XX').json(notFoundError(), { status: 404 });

  let version = db.version.findFirst(q =>
    q.where(version => version.crate.id === crate.id && version.num === params.version),
  );
  if (!version) {
    let errorMessage = `crate \`${crate.name}\` does not have a version \`${params.version}\``;
    return response('4XX').json({ errors: [{ detail: errorMessage }] }, { status: 404 });
  }

  let dependencies = db.dependency.findMany(q => q.where(dep => dep.version.id === version.id));

  return response(200).json({
    dependencies: dependencies.map(d => serializeDependency(d)),
  });
});
