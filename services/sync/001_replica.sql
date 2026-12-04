BEGIN;
CREATE SCHEMA eyrax_sync;

CREATE TABLE eyrax_sync.vaults (
    id uuid PRIMARY KEY,
    owner_id uuid NOT NULL,
    revision bigint NOT NULL DEFAULT 0 CHECK (revision BETWEEN 0 AND 9007199254740991)
);

CREATE TABLE eyrax_sync.devices (
    id uuid PRIMARY KEY,
    owner_id uuid NOT NULL,
    revoked_at timestamptz
);

CREATE TABLE eyrax_sync.operations (
    vault_id uuid NOT NULL REFERENCES eyrax_sync.vaults(id),
    device_id uuid NOT NULL REFERENCES eyrax_sync.devices(id),
    operation_id uuid NOT NULL,
    revision bigint NOT NULL CHECK (revision BETWEEN 1 AND 9007199254740991),
    base_revision bigint NOT NULL CHECK (base_revision = revision - 1),
    envelope bytea NOT NULL CHECK (octet_length(envelope) BETWEEN 1 AND 1048576),
    PRIMARY KEY (vault_id, revision),
    UNIQUE (vault_id, device_id, operation_id)
);

-- The API must supply the device and owner from authenticated server-side claims.
CREATE FUNCTION eyrax_sync.push(
    p_owner uuid, p_device uuid, p_vault uuid, p_operation uuid,
    p_base bigint, p_envelope bytea
) RETURNS TABLE (outcome text, revision bigint)
LANGUAGE plpgsql SECURITY INVOKER SET search_path = pg_catalog AS $$
DECLARE
    head bigint;
    previous eyrax_sync.operations%ROWTYPE;
BEGIN
    IF p_operation IS NULL OR p_base IS NULL OR p_base NOT BETWEEN 0 AND 9007199254740991
       OR p_envelope IS NULL OR octet_length(p_envelope) = 0 THEN
        RETURN QUERY SELECT 'invalid'::text, NULL::bigint;
        RETURN;
    END IF;
    IF octet_length(p_envelope) > 1048576 THEN
        RETURN QUERY SELECT 'too_large'::text, NULL::bigint;
        RETURN;
    END IF;
    PERFORM 1 FROM eyrax_sync.devices d
    WHERE d.id = p_device AND d.owner_id = p_owner AND d.revoked_at IS NULL FOR SHARE;
    IF NOT FOUND THEN
        RETURN QUERY SELECT 'unauthorized'::text, NULL::bigint;
        RETURN;
    END IF;
    SELECT v.revision INTO head FROM eyrax_sync.vaults v
    WHERE v.id = p_vault AND v.owner_id = p_owner FOR UPDATE;
    IF NOT FOUND THEN
        RETURN QUERY SELECT 'not_found'::text, NULL::bigint;
        RETURN;
    END IF;
    SELECT o.* INTO previous FROM eyrax_sync.operations o
    WHERE o.vault_id = p_vault AND o.device_id = p_device AND o.operation_id = p_operation;
    IF FOUND THEN
        IF previous.base_revision = p_base AND previous.envelope = p_envelope THEN
            RETURN QUERY SELECT 'replayed'::text, previous.revision;
        ELSE
            RETURN QUERY SELECT 'operation_id_reused'::text, head;
        END IF;
        RETURN;
    END IF;
    IF p_base <> head THEN
        RETURN QUERY SELECT 'stale_revision'::text, head;
        RETURN;
    END IF;
    IF head = 9007199254740991 THEN
        RETURN QUERY SELECT 'revision_limit'::text, head;
        RETURN;
    END IF;
    INSERT INTO eyrax_sync.operations (vault_id, device_id, operation_id, revision, base_revision, envelope)
    VALUES (p_vault, p_device, p_operation, head + 1, head, p_envelope);
    UPDATE eyrax_sync.vaults v SET revision = head + 1 WHERE v.id = p_vault;
    RETURN QUERY SELECT 'applied'::text, head + 1;
END;
$$;
REVOKE EXECUTE ON FUNCTION eyrax_sync.push(uuid, uuid, uuid, uuid, bigint, bytea) FROM PUBLIC;
COMMIT;
