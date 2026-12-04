BEGIN;

-- p_after is the revision decoded by the API from a vault-bound cursor.
CREATE FUNCTION eyrax_sync.pull(
    p_owner uuid, p_device uuid, p_vault uuid, p_after bigint, p_limit integer
) RETURNS TABLE (
    outcome text, device_id uuid, operation_id uuid, revision bigint,
    base_revision bigint, envelope bytea, next_revision bigint
)
LANGUAGE plpgsql SECURITY INVOKER SET search_path = pg_catalog AS $$
DECLARE
    head bigint;
    last_revision bigint;
    state text;
BEGIN
    IF p_after IS NULL OR p_after NOT BETWEEN 0 AND 9007199254740991
       OR p_limit IS NULL OR p_limit NOT BETWEEN 1 AND 100 THEN
        state := 'invalid';
    ELSE
        PERFORM 1 FROM eyrax_sync.devices d
        WHERE d.id = p_device AND d.owner_id = p_owner AND d.revoked_at IS NULL FOR SHARE;
        IF NOT FOUND THEN
            state := 'unauthorized';
        ELSE
            SELECT v.revision INTO head FROM eyrax_sync.vaults v
            WHERE v.id = p_vault AND v.owner_id = p_owner FOR SHARE;
            IF NOT FOUND THEN
                state := 'not_found';
            ELSIF p_after > head THEN
                state := 'invalid';
            ELSIF p_after = head THEN
                state := 'empty';
            END IF;
        END IF;
    END IF;
    IF state IS NOT NULL THEN
        RETURN QUERY SELECT state, NULL::uuid, NULL::uuid, NULL::bigint,
                            NULL::bigint, NULL::bytea, NULL::bigint;
        RETURN;
    END IF;
    last_revision := LEAST(head, p_after + p_limit);
    RETURN QUERY
    SELECT 'ok'::text, o.device_id, o.operation_id, o.revision, o.base_revision, o.envelope,
           CASE WHEN last_revision < head THEN last_revision END
    FROM eyrax_sync.operations o
    WHERE o.vault_id = p_vault AND o.revision > p_after AND o.revision <= last_revision
    ORDER BY o.revision;
END;
$$;

REVOKE EXECUTE ON FUNCTION eyrax_sync.pull(uuid, uuid, uuid, bigint, integer) FROM PUBLIC;
COMMIT;
