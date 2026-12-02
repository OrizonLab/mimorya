-- Triggers get a permission of their own (ADR-229): `hook:manage`, to create
-- one, resume it or give it a new token, and for what it receives to start a
-- run. Who already keeps one keeps it working:
--   * every company's technical administrator role gets the permission, as
--     the platform's template now has it for new companies;
--   * whoever owns a trigger without holding the permission through a role
--     (`hook:manage`, `hook:*` or `*`, on an assignment that has not expired)
--     gets it through a role of their company's made for that, « Déclencheurs
--     existants », assigned on their own resources. An administrator may
--     remove it, as any role.
-- Nothing else changes: who converses, and all a role grants, stays as it was.

UPDATE roles
   SET permissions = array_append(permissions, 'hook:manage'),
       updated_at = now()
 WHERE key = 'tenant_admin'
   AND is_system
   AND NOT ('hook:manage' = ANY (permissions));

CREATE TEMPORARY TABLE trigger_keepers ON COMMIT DROP AS
SELECT DISTINCT h.tenant_id, h.user_id
  FROM inbound_hooks h
 WHERE NOT EXISTS (
         SELECT 1
           FROM role_assignments a
           JOIN roles r ON r.tenant_id = a.tenant_id AND r.id = a.role_id
          WHERE a.tenant_id = h.tenant_id
            AND a.user_id = h.user_id
            AND (a.expires_at IS NULL OR a.expires_at > now())
            AND r.permissions && ARRAY['hook:manage', 'hook:*', '*']::text[]
       );

INSERT INTO roles (tenant_id, key, name, description, permissions, is_system)
SELECT DISTINCT tenant_id,
       'trigger_keepers',
       'Déclencheurs existants',
       'Donné par la mise à jour aux personnes qui avaient déjà un déclencheur : '
         || 'elles en gardent l’usage.',
       ARRAY['hook:manage']::text[],
       false
  FROM trigger_keepers;

INSERT INTO role_assignments (tenant_id, user_id, role_id, scope_type, include_descendants)
SELECT k.tenant_id, k.user_id, r.id, 'self', false
  FROM trigger_keepers k
  JOIN roles r ON r.tenant_id = k.tenant_id AND r.key = 'trigger_keepers';
