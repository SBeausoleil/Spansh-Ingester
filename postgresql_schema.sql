-- PostgreSQL schema for Spansh Galaxy dump (galaxy.schema.json)
-- Time columns use timestamp without time zone by requirement.

CREATE EXTENSION IF NOT EXISTS postgis;

DROP SCHEMA IF EXISTS elite CASCADE;
CREATE SCHEMA elite;

CREATE DOMAIN elite.u64 AS NUMERIC(20, 0)
    CHECK (value >= 0);

CREATE TYPE elite.allegiance AS ENUM (
    'Alliance',
    'Empire',
    'Federation',
    'Guardian',
    'Independent',
    'Pilots Federation',
    'Thargoid',
    'FrontlineSolutions'
    );

CREATE TYPE elite.government AS ENUM (
    'Anarchy',
    'Communism',
    'Confederacy',
    'Cooperative',
    'Corporate',
    'Democracy',
    'Dictatorship',
    'Engineer',
    'Feudal',
    'Megaconstruction',
    'None',
    'Patronage',
    'Prison',
    'Prison Colony',
    'Private Ownership',
    'Theocracy'
    );

CREATE TYPE elite.economy AS ENUM (
    'Agriculture',
    'Colony',
    'Extraction',
    'High Tech',
    'Industrial',
    'Military',
    'None',
    'Prison',
    'Private Enterprise',
    'Refinery',
    'Repair',
    'Rescue',
    'Service',
    'Terraforming',
    'Tourism'
    );

CREATE TYPE elite.security AS ENUM (
    'Anarchy',
    'High',
    'Low',
    'Medium'
    );

CREATE TYPE elite.body_type AS ENUM (
    'Planet',
    'Star',
    'Barycentre'
    );

CREATE TYPE elite.body_sub_type AS ENUM (
    'Ammonia world',
    'Class I gas giant',
    'Class II gas giant',
    'Class III gas giant',
    'Class IV gas giant',
    'Class V gas giant',
    'Earth-like world',
    'Gas giant with ammonia-based life',
    'Gas giant with water-based life',
    'Helium gas giant',
    'Helium-rich gas giant',
    'High metal content world',
    'Icy body',
    'Metal-rich body',
    'Rocky Ice world',
    'Rocky body',
    'Water giant',
    'Water world',
    'A (Blue-White super giant) Star',
    'A (Blue-White) Star',
    'B (Blue-White super giant) Star',
    'B (Blue-White) Star',
    'Black Hole',
    'C Star',
    'CJ Star',
    'CN Star',
    'F (White super giant) Star',
    'F (White) Star',
    'G (White-Yellow super giant) Star',
    'G (White-Yellow) Star',
    'Herbig Ae/Be Star',
    'K (Yellow-Orange giant) Star',
    'K (Yellow-Orange) Star',
    'L (Brown dwarf) Star',
    'M (Red dwarf) Star',
    'M (Red giant) Star',
    'M (Red super giant) Star',
    'MS-type Star',
    'Neutron Star',
    'O (Blue-White) Star',
    'S-type Star',
    'Supermassive Black Hole',
    'T (Brown dwarf) Star',
    'T Tauri Star',
    'White Dwarf (D) Star',
    'White Dwarf (DA) Star',
    'White Dwarf (DAB) Star',
    'White Dwarf (DAV) Star',
    'White Dwarf (DAZ) Star',
    'White Dwarf (DB) Star',
    'White Dwarf (DBV) Star',
    'White Dwarf (DBZ) Star',
    'White Dwarf (DC) Star',
    'White Dwarf (DCV) Star',
    'White Dwarf (DQ) Star',
    'Wolf-Rayet C Star',
    'Wolf-Rayet N Star',
    'Wolf-Rayet NC Star',
    'Wolf-Rayet O Star',
    'Wolf-Rayet Star',
    'Y (Brown dwarf) Star'
    );

CREATE TYPE elite.volcanism_type AS ENUM (
    'Carbon Dioxide Geysers',
    'Major Carbon Dioxide Geysers',
    'Major Metallic Magma',
    'Major Rocky Magma',
    'Major Silicate Vapour Geysers',
    'Major Water Geysers',
    'Major Water Magma',
    'Metallic Magma',
    'Minor Ammonia Magma',
    'Minor Carbon Dioxide Geysers',
    'Minor Metallic Magma',
    'Minor Methane Magma',
    'Minor Nitrogen Magma',
    'Minor Rocky Magma',
    'Minor Silicate Vapour Geysers',
    'Minor Water Geysers',
    'Minor Water Magma',
    'No volcanism',
    'Rocky Magma',
    'Silicate Vapour Geysers',
    'Water Geysers',
    'Water Magma'
    );

CREATE TYPE elite.atmosphere_type AS ENUM (
    'Ammonia',
    'Ammonia and Oxygen',
    'Ammonia-rich',
    'Argon',
    'Argon-rich',
    'Carbon dioxide',
    'Carbon dioxide-rich',
    'Helium',
    'Hot Argon',
    'Hot Argon-rich',
    'Hot Carbon dioxide',
    'Hot Carbon dioxide-rich',
    'Hot Metallic vapour',
    'Hot Silicate vapour',
    'Hot Sulphur dioxide',
    'Hot Water',
    'Hot Water-rich',
    'Hot thick Ammonia',
    'Hot thick Ammonia-rich',
    'Hot thick Argon',
    'Hot thick Argon-rich',
    'Hot thick Carbon dioxide',
    'Hot thick Carbon dioxide-rich',
    'Hot thick Metallic vapour',
    'Hot thick Methane',
    'Hot thick Methane-rich',
    'Hot thick Nitrogen',
    'Hot thick Silicate vapour',
    'Hot thick Sulphur dioxide',
    'Hot thick Water',
    'Hot thick Water-rich',
    'Hot thin Carbon dioxide',
    'Hot thin Metallic vapour',
    'Hot thin Silicate vapour',
    'Hot thin Sulphur dioxide',
    'Methane',
    'Methane-rich',
    'Neon-rich',
    'Nitrogen',
    'No atmosphere',
    'Oxygen',
    'Suitable for water-based life',
    'Sulphur dioxide',
    'Thick Ammonia',
    'Thick Ammonia and Oxygen',
    'Thick Ammonia-rich',
    'Thick Argon',
    'Thick Argon-rich',
    'Thick Carbon dioxide',
    'Thick Carbon dioxide-rich',
    'Thick Helium',
    'Thick Methane',
    'Thick Methane-rich',
    'Thick Nitrogen',
    'Thick No atmosphere',
    'Thick Suitable for water-based life',
    'Thick Sulphur dioxide',
    'Thick Water',
    'Thick Water-rich',
    'Thin Ammonia',
    'Thin Ammonia and Oxygen',
    'Thin Ammonia-rich',
    'Thin Argon',
    'Thin Argon-rich',
    'Thin Carbon dioxide',
    'Thin Carbon dioxide-rich',
    'Thin Helium',
    'Thin Methane',
    'Thin Methane-rich',
    'Thin Neon',
    'Thin Neon-rich',
    'Thin Nitrogen',
    'Thin Oxygen',
    'Thin Sulphur dioxide',
    'Thin Water',
    'Thin Water-rich',
    'Water',
    'Water-rich'
    );

CREATE TYPE elite.terraforming_state AS ENUM (
    'Not terraformable',
    'Terraformable',
    'Terraformed',
    'Terraforming'
    );

CREATE TYPE elite.reserve_level AS ENUM (
    'Common',
    'Depleted',
    'Low',
    'Major',
    'Pristine'
    );

CREATE TYPE elite.ring_type AS ENUM (
    'Icy',
    'Metal Rich',
    'Metallic',
    'Rocky'
    );

CREATE TYPE elite.belt_ring_kind AS ENUM (
    'Belt',
    'Ring'
    );

CREATE TYPE elite.faction_state AS ENUM (
    'Blight',
    'Boom',
    'Bust',
    'Civil Liberty',
    'Civil Unrest',
    'Civil War',
    'Drought',
    'Election',
    'Expansion',
    'Famine',
    'Infrastructure Failure',
    'Investment',
    'Lockdown',
    'Natural Disaster',
    'None',
    'Outbreak',
    'Pirate Attack',
    'Public Holiday',
    'Retreat',
    'Terrorist Attack',
    'War'
    );

CREATE TYPE elite.faction_state_bucket AS ENUM (
    'Active',
    'Pending',
    'Recovering'
    );

CREATE TYPE elite.power_name AS ENUM (
    'Aisling Duval',
    'A. Lavigny-Duval',
    'Archon Delaine',
    'Denton Patreus',
    'Edmund Mahon',
    'Felicia Winters',
    'Jerome Archer',
    'Li Yong-Rui',
    'Nakato Kaine',
    'Pranav Antal',
    'Yuri Grom',
    'Zemina Torval'
    );

CREATE TYPE elite.power_state AS ENUM (
    'Exploited',
    'Fortified',
    'Stronghold',
    'Unoccupied'
    );

CREATE TYPE elite.thargoid_state AS ENUM (
    'None',
    'Thargoid Controlled',
    'Thargoid Harvest',
    'Thargoid Probing',
    'Thargoid Recovery',
    'Thargoid Stronghold'
    );

CREATE TYPE elite.station_type AS ENUM (
    'Asteroid base',
    'Coriolis Starport',
    'Dockable Planet Station',
    'Dodec Starport',
    'Drake-Class Carrier',
    'Mega ship',
    'Ocellus Starport',
    'Orbis Starport',
    'Outpost',
    'Planetary Construction Depot',
    'Planetary Outpost',
    'Planetary Port',
    'Settlement',
    'Space Construction Depot',
    'Surface Settlement'
    );

CREATE TYPE elite.station_state AS ENUM (
    'Construction',
    'Damaged',
    'UnderAttack',
    'UnderRepairs'
    );

CREATE TYPE elite.station_service AS ENUM (
    'Flight Controller',
    'Station Operations',
    'Dock',
    'Autodock',
    'Station Menu',
    'Contacts',
    'Refuel',
    'Market',
    'Repair',
    'Workshop',
    'Missions',
    'Search and Rescue',
    'Missions Generated',
    'Restock',
    'Social Space',
    'Black Market',
    'Interstellar Factors Contact',
    'Powerplay',
    'System Colonisation',
    'Crew Lounge',
    'Universal Cartographics',
    'Outfitting',
    'Livery',
    'Construction Services',
    'Shop',
    'Bartender',
    'Vista Genomics',
    'Shipyard',
    'Pioneer Supplies',
    'Apex Interstellar',
    'Tuning',
    'Fleet Carrier Fuel',
    'Fleet Carrier Management',
    'Frontline Solutions',
    'Refinery Contact',
    'Redemption Office',
    'Technology Broker',
    'Material Trader',
    'Squadron Bank',
    'Fleet Carrier Administration',
    'On Dock Mission',
    'Fleet Carrier Vendor'
    );

CREATE TYPE elite.body_parent_type AS ENUM (
    'Null',
    'Star',
    'Planet',
    'Barycentre',
    'Ring'
    );

CREATE TYPE elite.commodity_category AS ENUM (
    'Chemicals',
    'Consumer Items',
    'Foods',
    'Industrial Materials',
    'Legal Drugs',
    'Machinery',
    'Medicines',
    'Metals',
    'Minerals',
    'Salvage',
    'Slavery',
    'Technology',
    'Textiles',
    'Waste',
    'Weapons'
    );

CREATE TYPE elite.codex_genus AS ENUM (
    '$Codex_Ent_Aleoids_Genus_Name;',
    '$Codex_Ent_Bacterial_Genus_Name;',
    '$Codex_Ent_Brancae_Name;',
    '$Codex_Ent_Cactoid_Genus_Name;',
    '$Codex_Ent_Clypeus_Genus_Name;',
    '$Codex_Ent_Conchas_Genus_Name;',
    '$Codex_Ent_Cone_Name;',
    '$Codex_Ent_Electricae_Genus_Name;',
    '$Codex_Ent_Fonticulus_Genus_Name;',
    '$Codex_Ent_Fumerolas_Genus_Name;',
    '$Codex_Ent_Fungoids_Genus_Name;',
    '$Codex_Ent_Ground_Struct_Ice_Name;',
    '$Codex_Ent_Osseus_Genus_Name;',
    '$Codex_Ent_Recepta_Genus_Name;',
    '$Codex_Ent_Shrubs_Genus_Name;',
    '$Codex_Ent_Sphere_Name;',
    '$Codex_Ent_Stratum_Genus_Name;',
    '$Codex_Ent_Tubus_Genus_Name;',
    '$Codex_Ent_Tussocks_Genus_Name;',
    '$Codex_Ent_Tube_Name;',
    '$Codex_Ent_Vents_Name;'
    );

CREATE TABLE elite.system
(
    id64                         elite.u64 PRIMARY KEY,
    name                         TEXT                        NOT NULL,
    coord_x                      DOUBLE PRECISION            NOT NULL,
    coord_y                      DOUBLE PRECISION            NOT NULL,
    coord_z                      DOUBLE PRECISION            NOT NULL,
    allegiance                   elite.allegiance,
    government                   elite.government,
    primary_economy              elite.economy,
    secondary_economy            elite.economy,
    security                     elite.security,
    population                   BIGINT CHECK (population IS NULL OR population >= 0),
    body_count                   INTEGER CHECK (body_count IS NULL OR body_count >= 0),
    updated_at                   TIMESTAMP WITHOUT TIME ZONE NOT NULL,
    controlling_power            elite.power_name,
    power_state                  elite.power_state,
    power_state_control_progress NUMERIC,
    power_state_reinforcement    NUMERIC CHECK (power_state_reinforcement IS NULL OR power_state_reinforcement >= 0),
    power_state_undermining      NUMERIC CHECK (power_state_undermining IS NULL OR power_state_undermining >= 0),
    timestamps                   jsonb,
    CHECK (timestamps IS NULL OR JSONB_TYPEOF(timestamps) = 'object')
);

CREATE TABLE elite.body
(
    system_id64                      elite.u64                   NOT NULL REFERENCES elite.system (id64) ON DELETE CASCADE,
    body_id                          elite.u64                   NOT NULL,
    id64                             elite.u64                   NOT NULL,
    name                             TEXT                        NOT NULL,
    update_time                      TIMESTAMP WITHOUT TIME ZONE NOT NULL,
    type                             elite.body_type,
    sub_type                         elite.body_sub_type,
    orbital_period                   NUMERIC,
    semi_major_axis                  NUMERIC,
    orbital_eccentricity             NUMERIC CHECK (orbital_eccentricity IS NULL OR
                                                    (orbital_eccentricity >= 0 AND orbital_eccentricity <= 1)),
    orbital_inclination              NUMERIC,
    arg_of_periapsis                 NUMERIC CHECK (arg_of_periapsis IS NULL OR
                                                    (arg_of_periapsis >= 0 AND arg_of_periapsis <= 360)),
    mean_anomaly                     NUMERIC CHECK (mean_anomaly IS NULL OR (mean_anomaly >= 0 AND mean_anomaly <= 360)),
    ascending_node                   NUMERIC CHECK (ascending_node IS NULL OR
                                                    (ascending_node >= -180 AND ascending_node <= 180)),
    distance_to_arrival              NUMERIC CHECK (distance_to_arrival IS NULL OR distance_to_arrival >= 0),
    main_star                        BOOLEAN,
    age                              INTEGER CHECK (age IS NULL OR age >= 0),
    spectral_class                   CHAR(5),
    luminosity                       CHAR(5),
    absolute_magnitude               NUMERIC,
    solar_masses                     NUMERIC CHECK (solar_masses IS NULL OR solar_masses >= 0),
    solar_radius                     NUMERIC CHECK (solar_radius IS NULL OR solar_radius >= 0),
    surface_temperature              NUMERIC CHECK (surface_temperature IS NULL OR surface_temperature >= 0),
    rotational_period                NUMERIC,
    rotational_period_tidally_locked BOOLEAN,
    axial_tilt                       NUMERIC,
    is_landable                      BOOLEAN,
    gravity                          NUMERIC CHECK (gravity IS NULL OR gravity >= 0),
    earth_masses                     NUMERIC CHECK (earth_masses IS NULL OR earth_masses >= 0),
    radius                           NUMERIC CHECK (radius IS NULL OR radius >= 0),
    surface_pressure                 NUMERIC CHECK (surface_pressure IS NULL OR surface_pressure >= 0),
    volcanism_type                   elite.volcanism_type,
    atmosphere_type                  elite.atmosphere_type,
    atmosphere_composition           jsonb,
    solid_composition                jsonb,
    terraforming_state               elite.terraforming_state,
    materials                        jsonb,
    reserve_level                    elite.reserve_level,
    PRIMARY KEY (system_id64, body_id),
    UNIQUE (system_id64, id64),
    CHECK (atmosphere_composition IS NULL OR JSONB_TYPEOF(atmosphere_composition) = 'object'),
    CHECK (solid_composition IS NULL OR JSONB_TYPEOF(solid_composition) = 'object'),
    CHECK (materials IS NULL OR JSONB_TYPEOF(materials) = 'object')
);

CREATE TABLE elite.body_timestamp
(
    system_id64 elite.u64                   NOT NULL,
    body_id     elite.u64                   NOT NULL,
    field_name  TEXT                        NOT NULL,
    updated_at  TIMESTAMP WITHOUT TIME ZONE NOT NULL,
    PRIMARY KEY (system_id64, body_id, field_name),
    FOREIGN KEY (system_id64, body_id)
        REFERENCES elite.body (system_id64, body_id)
        ON DELETE CASCADE
);

CREATE TABLE elite.body_parent
(
    system_id64    elite.u64              NOT NULL,
    body_id        elite.u64              NOT NULL,
    parent_order   SMALLINT               NOT NULL,
    parent_type    elite.body_parent_type NOT NULL,
    parent_body_id elite.u64              NOT NULL,
    PRIMARY KEY (system_id64, body_id, parent_order),
    FOREIGN KEY (system_id64, body_id)
        REFERENCES elite.body (system_id64, body_id)
        ON DELETE CASCADE
);

CREATE TABLE elite.body_signal
(
    system_id64   elite.u64 NOT NULL,
    body_id       elite.u64 NOT NULL,
    signal_counts jsonb,
    update_time   TIMESTAMP WITHOUT TIME ZONE,
    genuses       elite.codex_genus[],
    PRIMARY KEY (system_id64, body_id),
    FOREIGN KEY (system_id64, body_id)
        REFERENCES elite.body (system_id64, body_id)
        ON DELETE CASCADE,
    CHECK (signal_counts IS NULL OR JSONB_TYPEOF(signal_counts) = 'object'),
    CHECK (signal_counts IS NOT NULL OR update_time IS NOT NULL OR genuses IS NOT NULL)
);

CREATE TABLE elite.body_belt_ring
(
    id           BIGSERIAL PRIMARY KEY,
    system_id64  elite.u64            NOT NULL,
    body_id      elite.u64            NOT NULL,
    kind         elite.belt_ring_kind NOT NULL,
    name         TEXT                 NOT NULL,
    type         elite.ring_type      NOT NULL,
    mass         NUMERIC              NOT NULL CHECK (mass >= 0),
    inner_radius NUMERIC              NOT NULL CHECK (inner_radius >= 0),
    outer_radius NUMERIC              NOT NULL CHECK (outer_radius >= 0),
    id64         elite.u64,
    UNIQUE (system_id64, body_id, kind, name),
    FOREIGN KEY (system_id64, body_id)
        REFERENCES elite.body (system_id64, body_id)
        ON DELETE CASCADE
);

CREATE TABLE elite.body_belt_ring_signal
(
    belt_ring_id  BIGINT PRIMARY KEY
        REFERENCES elite.body_belt_ring (id)
            ON DELETE CASCADE,
    signal_counts jsonb                       NOT NULL,
    update_time   TIMESTAMP WITHOUT TIME ZONE NOT NULL,
    CHECK (JSONB_TYPEOF(signal_counts) = 'object')
);

CREATE TABLE elite.station
(
    id                        BIGSERIAL PRIMARY KEY,
    system_id64               elite.u64                   NOT NULL REFERENCES elite.system (id64) ON DELETE CASCADE,
    body_id                   elite.u64,
    name                      TEXT                        NOT NULL,
    market_id                 BIGINT                      NOT NULL CHECK (market_id >= 0),
    update_time               TIMESTAMP WITHOUT TIME ZONE NOT NULL,
    real_name                 TEXT,
    carrier_name              TEXT,
    controlling_faction       TEXT,
    controlling_faction_state elite.faction_state,
    distance_to_arrival       NUMERIC CHECK (distance_to_arrival IS NULL OR distance_to_arrival >= 0),
    primary_economy           elite.economy,
    secondary_economy         elite.economy,
    economies                 jsonb,
    allegiance                elite.allegiance,
    government                elite.government,
    services                  elite.station_service[],
    type                      elite.station_type,
    state                     elite.station_state,
    latitude                  NUMERIC,
    longitude                 NUMERIC,
    landing_pad_large         INTEGER CHECK (landing_pad_large IS NULL OR landing_pad_large >= 0),
    landing_pad_medium        INTEGER CHECK (landing_pad_medium IS NULL OR landing_pad_medium >= 0),
    landing_pad_small         INTEGER CHECK (landing_pad_small IS NULL OR landing_pad_small >= 0),
    carrier_docking_access    TEXT,
    UNIQUE (system_id64, body_id, market_id),
    FOREIGN KEY (system_id64, body_id)
        REFERENCES elite.body (system_id64, body_id)
        ON DELETE CASCADE,
    CHECK (economies IS NULL OR JSONB_TYPEOF(economies) = 'object')
);

CREATE TABLE elite.station_market
(
    station_id             BIGINT PRIMARY KEY
        REFERENCES elite.station (id)
            ON DELETE CASCADE,
    prohibited_commodities TEXT[]                      NOT NULL,
    update_time            TIMESTAMP WITHOUT TIME ZONE NOT NULL
);

CREATE TABLE elite.station_market_commodity
(
    id           BIGSERIAL PRIMARY KEY,
    station_id   BIGINT                   NOT NULL
        REFERENCES elite.station_market (station_id)
            ON DELETE CASCADE,
    name         TEXT                     NOT NULL,
    symbol       TEXT                     NOT NULL,
    category     elite.commodity_category NOT NULL,
    commodity_id INTEGER                  NOT NULL,
    demand       INTEGER                  NOT NULL CHECK (demand >= 0),
    supply       INTEGER                  NOT NULL CHECK (supply >= 0),
    buy_price    INTEGER                  NOT NULL CHECK (buy_price >= 0),
    sell_price   INTEGER                  NOT NULL CHECK (sell_price >= 0),
    UNIQUE (station_id, commodity_id)
);

CREATE TABLE elite.station_shipyard
(
    station_id  BIGINT PRIMARY KEY
        REFERENCES elite.station (id)
            ON DELETE CASCADE,
    update_time TIMESTAMP WITHOUT TIME ZONE NOT NULL
);

CREATE TABLE elite.station_shipyard_ship
(
    id         BIGSERIAL PRIMARY KEY,
    station_id BIGINT  NOT NULL
        REFERENCES elite.station_shipyard (station_id)
            ON DELETE CASCADE,
    name       TEXT    NOT NULL,
    symbol     TEXT    NOT NULL,
    ship_id    NUMERIC NOT NULL,
    UNIQUE (station_id, ship_id)
);

CREATE TABLE elite.station_outfitting
(
    station_id  BIGINT PRIMARY KEY
        REFERENCES elite.station (id)
            ON DELETE CASCADE,
    update_time TIMESTAMP WITHOUT TIME ZONE NOT NULL
);

CREATE TABLE elite.station_outfitting_module
(
    id         BIGSERIAL PRIMARY KEY,
    station_id BIGINT  NOT NULL
        REFERENCES elite.station_outfitting (station_id)
            ON DELETE CASCADE,
    name       TEXT    NOT NULL,
    symbol     TEXT    NOT NULL,
    module_id  NUMERIC NOT NULL,
    class      INTEGER NOT NULL,
    rating     TEXT    NOT NULL,
    category   TEXT    NOT NULL,
    ship       TEXT,
    UNIQUE (station_id, module_id)
);

CREATE TABLE elite.faction
(
    system_id64 elite.u64 NOT NULL REFERENCES elite.system (id64) ON DELETE CASCADE,
    name        TEXT      NOT NULL,
    state       elite.faction_state,
    allegiance  elite.allegiance,
    government  elite.government,
    influence   NUMERIC CHECK (influence IS NULL OR (influence >= 0 AND influence <= 1)),
    PRIMARY KEY (system_id64, name)
);

CREATE TABLE elite.local_faction_state
(
    system_id64  elite.u64                  NOT NULL,
    faction_name TEXT                       NOT NULL,
    bucket       elite.faction_state_bucket NOT NULL,
    state        elite.faction_state        NOT NULL,
    trend        NUMERIC,
    PRIMARY KEY (system_id64, faction_name, bucket, state),
    FOREIGN KEY (system_id64, faction_name)
        REFERENCES elite.faction (system_id64, name)
        ON DELETE CASCADE
);

CREATE TABLE elite.system_controlling_faction
(
    system_id64  elite.u64 PRIMARY KEY
        REFERENCES elite.system (id64)
            ON DELETE CASCADE,
    faction_name TEXT NOT NULL,
    state        elite.faction_state,
    allegiance   elite.allegiance,
    government   elite.government,
    influence    NUMERIC CHECK (influence IS NULL OR (influence >= 0 AND influence <= 1)),
    FOREIGN KEY (system_id64, faction_name)
        REFERENCES elite.faction (system_id64, name)
);

CREATE TABLE elite.system_controlling_faction_state
(
    system_id64 elite.u64                  NOT NULL,
    bucket      elite.faction_state_bucket NOT NULL,
    state       elite.faction_state        NOT NULL,
    trend       NUMERIC,
    PRIMARY KEY (system_id64, bucket, state),
    FOREIGN KEY (system_id64)
        REFERENCES elite.system_controlling_faction (system_id64)
        ON DELETE CASCADE
);

CREATE TABLE elite.system_power
(
    id          BIGSERIAL PRIMARY KEY,
    system_id64 elite.u64 NOT NULL REFERENCES elite.system (id64) ON DELETE CASCADE,
    power       elite.power_name,
    UNIQUE (system_id64, power)
);

CREATE TABLE elite.power_conflict_progress
(
    id          BIGSERIAL PRIMARY KEY,
    system_id64 elite.u64 NOT NULL REFERENCES elite.system (id64) ON DELETE CASCADE,
    power       elite.power_name,
    progress    NUMERIC   NOT NULL CHECK (progress >= 0),
    FOREIGN KEY (system_id64, power)
        REFERENCES elite.system_power (system_id64, power),
    UNIQUE (system_id64, power)
);

CREATE TABLE elite.thargoid_war
(
    system_id64     elite.u64 PRIMARY KEY
        REFERENCES elite.system (id64)
            ON DELETE CASCADE,
    current_state   elite.thargoid_state,
    success_state   elite.thargoid_state,
    failure_state   elite.thargoid_state,
    progress        NUMERIC CHECK (progress IS NULL OR (progress >= 0 AND progress <= 1)),
    days_remaining  NUMERIC CHECK (days_remaining IS NULL OR days_remaining >= 0),
    ports_remaining NUMERIC CHECK (ports_remaining IS NULL OR ports_remaining >= 0),
    success_reached BOOLEAN
);

ALTER TABLE elite.station
    ADD CONSTRAINT fk_station_controlling_faction
        FOREIGN KEY (system_id64, controlling_faction)
            REFERENCES elite.faction (system_id64, name);

ALTER TABLE elite.system
    ADD CONSTRAINT fk_system_controlling_power
        FOREIGN KEY (id64, controlling_power)
            REFERENCES elite.system_power (system_id64, power)
            DEFERRABLE INITIALLY DEFERRED;

CREATE INDEX idx_body_system_name ON elite.body (system_id64, name);
CREATE INDEX idx_station_system ON elite.station (system_id64);
CREATE INDEX idx_faction_system ON elite.faction (system_id64);
CREATE INDEX idx_system_name ON elite.system (name);
CREATE UNIQUE INDEX uq_system_power_single_null ON elite.system_power (system_id64) WHERE power IS NULL;
CREATE UNIQUE INDEX uq_power_conflict_progress_single_null ON elite.power_conflict_progress (system_id64) WHERE power IS NULL;
CREATE INDEX idx_power ON elite.system (controlling_power);
CREATE INDEX idx_allegiance ON elite.system (allegiance);

CREATE INDEX idx_allegiance ON elite.system (allegiance);
