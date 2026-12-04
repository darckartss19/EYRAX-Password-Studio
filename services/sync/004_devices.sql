BEGIN;
CREATE ROLE eyrax_sync_device_admin NOLOGIN;
GRANT USAGE ON SCHEMA eyrax_sync TO eyrax_sync_device_admin;

CREATE FUNCTION eyrax_sync.register_device(p_owner uuid, p_device uuid)
RETURNS boolean LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog AS $$
    WITH inserted AS (
        INSERT INTO eyrax_sync.devices (id, owner_id)
        SELECT p_device, p_owner
        WHERE p_device <> '00000000-0000-0000-0000-000000000000'::uuid
          AND EXISTS (SELECT 1 FROM eyrax_sync.vaults WHERE owner_id = p_owner)
        ON CONFLICT (id) DO NOTHING
        RETURNING id
    )
    SELECT EXISTS (SELECT 1 FROM inserted);
$$;

CREATE FUNCTION eyrax_sync.revoke_device(p_owner uuid, p_device uuid)
RETURNS boolean LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog AS $$
    WITH revoked AS (
        UPDATE eyrax_sync.devices SET revoked_at = pg_catalog.now()
        WHERE id = p_device AND owner_id = p_owner AND revoked_at IS NULL
        RETURNING id
    )
    SELECT EXISTS (SELECT 1 FROM revoked);
$$;

ALTER FUNCTION eyrax_sync.register_device(uuid, uuid) OWNER TO eyrax_sync_owner;
ALTER FUNCTION eyrax_sync.revoke_device(uuid, uuid) OWNER TO eyrax_sync_owner;
REVOKE ALL ON FUNCTION eyrax_sync.register_device(uuid, uuid), eyrax_sync.revoke_device(uuid, uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION eyrax_sync.register_device(uuid, uuid), eyrax_sync.revoke_device(uuid, uuid) TO eyrax_sync_device_admin;
COMMIT;
