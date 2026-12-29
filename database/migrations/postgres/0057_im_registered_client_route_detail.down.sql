-- sdkwork:migration-down
-- id: 0057_im_registered_client_route_detail
-- engine: postgres
-- module: im
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the registered client route payload detail side table. The
--   legacy hot-row column remains readable, so rollback loses no payload.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS im_registered_client_routes_detail;

COMMIT;
