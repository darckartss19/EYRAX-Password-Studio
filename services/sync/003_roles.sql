BEGIN;

CREATE ROLE eyrax_sync_owner NOLOGIN;
CREATE ROLE eyrax_sync_api NOLOGIN;

ALTER SCHEMA eyrax_sync OWNER TO eyrax_sync_owner;
ALTER TABLE eyrax_sync.vaults OWNER TO eyrax_sync_owner;
ALTER TABLE eyrax_sync.devices OWNER TO eyrax_sync_owner;
ALTER TABLE eyrax_sync.operations OWNER TO eyrax_sync_owner;

ALTER FUNCTION eyrax_sync.push(uuid, uuid, uuid, uuid, bigint, bytea) OWNER TO eyrax_sync_owner;
ALTER FUNCTION eyrax_sync.pull(uuid, uuid, uuid, bigint, integer) OWNER TO eyrax_sync_owner;
ALTER FUNCTION eyrax_sync.push(uuid, uuid, uuid, uuid, bigint, bytea) SECURITY DEFINER;
ALTER FUNCTION eyrax_sync.pull(uuid, uuid, uuid, bigint, integer) SECURITY DEFINER;

REVOKE ALL ON SCHEMA eyrax_sync FROM PUBLIC;
REVOKE ALL ON ALL TABLES IN SCHEMA eyrax_sync FROM PUBLIC, eyrax_sync_api;
REVOKE ALL ON ALL FUNCTIONS IN SCHEMA eyrax_sync FROM PUBLIC;
GRANT USAGE ON SCHEMA eyrax_sync TO eyrax_sync_api;
GRANT EXECUTE ON FUNCTION eyrax_sync.push(uuid, uuid, uuid, uuid, bigint, bytea) TO eyrax_sync_api;
GRANT EXECUTE ON FUNCTION eyrax_sync.pull(uuid, uuid, uuid, bigint, integer) TO eyrax_sync_api;

COMMIT;
