BEGIN;
CREATE ROLE eyrax_sync_shares NOLOGIN;
GRANT USAGE ON SCHEMA eyrax_sync TO eyrax_sync_shares;

CREATE TABLE eyrax_sync.shares (
    id uuid PRIMARY KEY,
    vault_id uuid NOT NULL REFERENCES eyrax_sync.vaults(id) ON DELETE CASCADE,
    recipient uuid NOT NULL,
    envelope bytea NOT NULL CHECK (octet_length(envelope) BETWEEN 1 AND 1048576),
    expires_at timestamptz NOT NULL,
    revoked_at timestamptz
);
ALTER TABLE eyrax_sync.shares OWNER TO eyrax_sync_owner;

CREATE FUNCTION eyrax_sync.create_share(p_owner uuid, p_vault uuid, p_id uuid,
    p_recipient uuid, p_envelope bytea, p_expires timestamptz)
RETURNS boolean LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog AS $$
    WITH inserted AS (
        INSERT INTO eyrax_sync.shares (id, vault_id, recipient, envelope, expires_at)
        SELECT p_id, id, p_recipient, p_envelope, p_expires
        FROM eyrax_sync.vaults
        WHERE id = p_vault AND owner_id = p_owner
          AND p_recipient <> p_owner
          AND p_recipient <> '00000000-0000-0000-0000-000000000000'::uuid
          AND p_expires > statement_timestamp()
          AND p_expires <= statement_timestamp() + interval '7 days'
        ON CONFLICT (id) DO NOTHING RETURNING id
    )
    SELECT EXISTS (SELECT 1 FROM inserted);
$$;

CREATE FUNCTION eyrax_sync.read_share(p_recipient uuid, p_id uuid)
RETURNS bytea LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog AS $$
    SELECT envelope FROM eyrax_sync.shares
    WHERE id = p_id AND recipient = p_recipient AND revoked_at IS NULL AND expires_at > statement_timestamp();
$$;

CREATE FUNCTION eyrax_sync.revoke_share(p_owner uuid, p_id uuid)
RETURNS boolean LANGUAGE sql SECURITY DEFINER SET search_path = pg_catalog AS $$
    WITH deleted AS (
        UPDATE eyrax_sync.shares s SET revoked_at = statement_timestamp() FROM eyrax_sync.vaults v
        WHERE s.id = p_id AND s.vault_id = v.id AND v.owner_id = p_owner AND s.revoked_at IS NULL
        RETURNING s.id
    )
    SELECT EXISTS (SELECT 1 FROM deleted);
$$;

ALTER FUNCTION eyrax_sync.create_share(uuid,uuid,uuid,uuid,bytea,timestamptz) OWNER TO eyrax_sync_owner;
ALTER FUNCTION eyrax_sync.read_share(uuid,uuid) OWNER TO eyrax_sync_owner;
ALTER FUNCTION eyrax_sync.revoke_share(uuid,uuid) OWNER TO eyrax_sync_owner;
REVOKE ALL ON FUNCTION eyrax_sync.create_share(uuid,uuid,uuid,uuid,bytea,timestamptz),
    eyrax_sync.read_share(uuid,uuid), eyrax_sync.revoke_share(uuid,uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION eyrax_sync.create_share(uuid,uuid,uuid,uuid,bytea,timestamptz),
    eyrax_sync.read_share(uuid,uuid), eyrax_sync.revoke_share(uuid,uuid) TO eyrax_sync_shares;
COMMIT;
