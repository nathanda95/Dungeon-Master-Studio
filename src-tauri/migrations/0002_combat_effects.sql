ALTER TABLE combat_conditions ADD COLUMN expires_on_round INTEGER CHECK (expires_on_round >= 0);
ALTER TABLE combat_concentrations ADD COLUMN expires_on_round INTEGER CHECK (expires_on_round >= 0);
