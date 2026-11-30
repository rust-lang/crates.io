import { db } from '../../index.js';
import { serializeUser } from '../../serializers/user.js';
import { findCrateByName } from '../../utils/crates.js';
import { notFoundError } from '../../utils/handlers.js';
import { http } from '../../utils/openapi-http.js';

export default http.get('/api/v1/crates/{name}/owner_user', ({ params, response }) => {
  let crate = findCrateByName(params.name);
  if (!crate) {
    return response('4XX').json(notFoundError(), { status: 404 });
  }

  let ownerships = db.crateOwnership.findMany(q => q.where(ownership => ownership.crate.id === crate.id));

  return response(200).json({
    users: ownerships
      .filter(o => o.user)
      .map(o => {
        let user = serializeUser(o.user);
        return { ...user, name: user.name ?? null, avatar: user.avatar ?? null, kind: 'user' };
      }),
  });
});
