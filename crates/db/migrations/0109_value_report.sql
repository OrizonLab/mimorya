-- The « Bilan » (ADR-246): what the platform brought the company, read
-- from what it recorded of each request (ADR-245) and what the model
-- cost. Reading it is a permission of its own, `value:read`, company-wide
-- and never delegated to the agent (crates/core/src/authz/permissions.rs),
-- given to a management role the company creates.
--
-- The platform's administrator role of the companies already there gains
-- what the new ones are created with: reading the « Bilan ».
UPDATE roles SET permissions = permissions || ARRAY['value:read']
  WHERE is_system AND key = 'tenant_admin'
    AND NOT 'value:read' = ANY (permissions);
