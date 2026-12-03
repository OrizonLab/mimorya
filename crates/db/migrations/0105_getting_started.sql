-- The guided start of a company (ADR-237): whether each person hid the
-- administration's « Mise en route ». Kept with how their interface opens
-- (ADR-231): read with their own profile, written by them alone, exported
-- with their data and deleted with their account.
ALTER TABLE user_interface_settings
  ADD COLUMN getting_started_hidden boolean NOT NULL DEFAULT false;
