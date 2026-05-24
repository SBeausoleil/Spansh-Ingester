-- PostgreSQL schema for Spansh Galaxy dump (galaxy.schema.json)
-- Time columns use timestamp without time zone by requirement.

DROP SCHEMA if EXISTS elite CASCADE;
CREATE SCHEMA elite;

CREATE DOMAIN elite.u64 AS NUMERIC(20, 0)
    CHECK (value >= 0);

CREATE TYPE elite.allegiance AS enum (
  'Alliance',
  'Empire',
  'Federation',
  'Guardian',
  'Independent',
  'Pilots Federation',
  'Thargoid'
);

CREATE TYPE elite.government AS enum (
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

CREATE TYPE elite.economy AS enum (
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

CREATE TYPE elite.security AS enum (
  'Anarchy',
  'High',
  'Low',
  'Medium'
);

CREATE TYPE elite.body_type AS enum (
  'Planet',
  'Star',
  'Barycentre'
);

CREATE TYPE elite.body_sub_type AS enum (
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

CREATE TYPE elite.spectral_class AS enum (
  'A',
  'A0',
  'A1',
  'A2',
  'A3',
  'A4',
  'A5',
  'A6',
  'A7',
  'A8',
  'A9',
  'AeBe0',
  'AeBe1',
  'AeBe2',
  'AeBe3',
  'AeBe4',
  'AeBe5',
  'AeBe6',
  'AeBe7',
  'AeBe8',
  'AeBe9',
  'B',
  'B0',
  'B1',
  'B2',
  'B3',
  'B4',
  'B5',
  'B6',
  'B7',
  'B8',
  'B9',
  'C0',
  'C1',
  'C2',
  'C3',
  'C4',
  'C5',
  'C6',
  'C7',
  'C8',
  'C9',
  'CJ4',
  'CJ5',
  'CJ6',
  'CN4',
  'CN5',
  'CN6',
  'DA0',
  'DAB0',
  'DAV0',
  'DAZ0',
  'DB0',
  'DC0',
  'F',
  'F0',
  'F1',
  'F2',
  'F3',
  'F4',
  'F5',
  'F6',
  'F7',
  'F8',
  'F9',
  'G',
  'G0',
  'G1',
  'G2',
  'G3',
  'G4',
  'G5',
  'G6',
  'G7',
  'G8',
  'G9',
  'H0',
  'K',
  'K0',
  'K1',
  'K2',
  'K3',
  'K4',
  'K5',
  'K6',
  'K7',
  'K8',
  'K9',
  'L',
  'L0',
  'L1',
  'L2',
  'L3',
  'L4',
  'L5',
  'L6',
  'L7',
  'L8',
  'L9',
  'M',
  'M0',
  'M1',
  'M2',
  'M3',
  'M4',
  'M5',
  'M6',
  'M7',
  'M8',
  'M9',
  'MS0',
  'MS1',
  'MS2',
  'MS3',
  'MS4',
  'MS5',
  'MS6',
  'O',
  'O0',
  'O1',
  'O2',
  'O3',
  'O4',
  'O5',
  'O6',
  'O7',
  'O8',
  'O9',
  'S0',
  'S1',
  'S2',
  'S3',
  'S4',
  'S5',
  'S6',
  'S7',
  'T',
  'T0',
  'T1',
  'T2',
  'T3',
  'T4',
  'T5',
  'T6',
  'T7',
  'T8',
  'T9',
  'TTS0',
  'TTS1',
  'TTS2',
  'TTS3',
  'TTS4',
  'TTS5',
  'TTS6',
  'TTS7',
  'TTS8',
  'TTS9',
  'W1',
  'W2',
  'W3',
  'W4',
  'W5',
  'W6',
  'W7',
  'W8',
  'W9',
  'WC0',
  'WC2',
  'WC5',
  'WC6',
  'WN0',
  'WN3',
  'WN5',
  'WNC0',
  'WO0',
  'Y0',
  'Y1',
  'Y2',
  'Y3',
  'Y4',
  'Y5',
  'Y6',
  'Y9'
);

CREATE TYPE elite.luminosity AS enum (
  'I', 'II', 'III', 'IIIa', 'IIIab', 'IIIb',
  'IIa', 'IIab', 'IIb', 'IV', 'IVa', 'IVab', 'IVb',
  'Ia', 'Ia0', 'Iab', 'Ib', 'O', 'V', 'VI', 'VII',
  'Va', 'Vab', 'Vb', 'Vz'
);

CREATE TYPE elite.volcanism_type AS enum (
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

CREATE TYPE elite.atmosphere_type AS enum (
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

CREATE TYPE elite.terraforming_state AS enum (
  'Not terraformable',
  'Terraformable',
  'Terraformed',
  'Terraforming'
);

CREATE TYPE elite.reserve_level AS enum (
  'Common',
  'Depleted',
  'Low',
  'Major',
  'Pristine'
);

CREATE TYPE elite.ring_type AS enum (
  'Icy',
  'Metal Rich',
  'Metallic',
  'Rocky'
);

CREATE TYPE elite.belt_ring_kind AS enum (
  'Belt',
  'Ring'
);

CREATE TYPE elite.faction_state AS enum (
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

CREATE TYPE elite.faction_state_bucket AS enum (
  'Active',
  'Pending',
  'Recovering'
);

CREATE TYPE elite.power_name AS enum (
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

CREATE TYPE elite.power_state AS enum (
  'Exploited',
  'Fortified',
  'Stronghold',
  'Unoccupied'
);

CREATE TYPE elite.thargoid_state AS enum (
  'None',
  'Thargoid Controlled',
  'Thargoid Harvest',
  'Thargoid Probing',
  'Thargoid Recovery',
  'Thargoid Stronghold'
);

CREATE TYPE elite.station_type AS enum (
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

CREATE TYPE elite.station_state AS enum (
  'Construction',
  'Damaged',
  'UnderAttack',
  'UnderRepairs'
);

CREATE TYPE elite.station_service AS enum (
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

CREATE TYPE elite.body_parent_type AS enum (
  'Null',
  'Star',
  'Planet',
  'Barycentre'
);

CREATE TYPE elite.commodity_category AS enum (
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

CREATE TYPE elite.codex_genus AS enum (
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
    name                         text             NOT NULL,
    coord_x                      DOUBLE PRECISION NOT NULL,
    coord_y                      DOUBLE PRECISION NOT NULL,
    coord_z                      DOUBLE PRECISION NOT NULL,
    allegiance                   elite.allegiance,
    government                   elite.government,
    primary_economy              elite.economy,
    secondary_economy            elite.economy,
    security                     elite.security,
    population                   bigint CHECK (population IS NULL OR population >= 0),
    body_count                   INTEGER CHECK (body_count IS NULL OR body_count >= 0),
    updated_at                   TIMESTAMP WITHOUT TIME ZONE NOT NULL,
    controlling_power            elite.power_name,
    power_state                  elite.power_state,
    power_state_control_progress NUMERIC,
    power_state_reinforcement    NUMERIC CHECK (power_state_reinforcement IS NULL OR power_state_reinforcement >= 0),
    power_state_undermining      NUMERIC CHECK (power_state_undermining IS NULL OR power_state_undermining >= 0),
    timestamps                   jsonb,
    CHECK (timestamps IS NULL OR jsonb_typeof(timestamps) = 'object')
);

CREATE TABLE elite.body
(
    system_id64                      elite.u64 NOT NULL REFERENCES elite.system (id64) ON DELETE CASCADE,
    body_id                          elite.u64 NOT NULL,
    id64                             elite.u64 NOT NULL,
    name                             text      NOT NULL,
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
    main_star                        boolean,
    age                              INTEGER CHECK (age IS NULL OR age >= 0),
    spectral_class                   elite.spectral_class,
    luminosity                       elite.luminosity,
    absolute_magnitude               NUMERIC,
    solar_masses                     NUMERIC CHECK (solar_masses IS NULL OR solar_masses >= 0),
    solar_radius                     NUMERIC CHECK (solar_radius IS NULL OR solar_radius >= 0),
    surface_temperature              NUMERIC CHECK (surface_temperature IS NULL OR surface_temperature >= 0),
    rotational_period                NUMERIC,
    rotational_period_tidally_locked boolean,
    axial_tilt                       NUMERIC,
    is_landable                      boolean,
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
    CHECK (atmosphere_composition IS NULL OR jsonb_typeof(atmosphere_composition) = 'object'),
    CHECK (solid_composition IS NULL OR jsonb_typeof(solid_composition) = 'object'),
    CHECK (materials IS NULL OR jsonb_typeof(materials) = 'object')
);

CREATE TABLE elite.body_timestamp
(
    system_id64 elite.u64 NOT NULL,
    body_id     elite.u64 NOT NULL,
    field_name  text      NOT NULL,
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
    CHECK (signal_counts IS NULL OR jsonb_typeof(signal_counts) = 'object'),
    CHECK (signal_counts IS NOT NULL OR update_time IS NOT NULL OR genuses IS NOT NULL)
);

CREATE TABLE elite.body_belt_ring
(
    id           bigserial PRIMARY KEY,
    system_id64  elite.u64            NOT NULL,
    body_id      elite.u64            NOT NULL,
    kind         elite.belt_ring_kind NOT NULL,
    name         text                 NOT NULL,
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
    belt_ring_id  bigint PRIMARY KEY
        REFERENCES elite.body_belt_ring (id)
            ON DELETE CASCADE,
    signal_counts jsonb NOT NULL,
    update_time   TIMESTAMP WITHOUT TIME ZONE NOT NULL,
    CHECK (jsonb_typeof(signal_counts) = 'object')
);

CREATE TABLE elite.station
(
    id                        bigserial PRIMARY KEY,
    system_id64               elite.u64 NOT NULL REFERENCES elite.system (id64) ON DELETE CASCADE,
    body_id                   elite.u64,
    name                      text      NOT NULL,
    market_id                 bigint    NOT NULL CHECK (market_id >= 0),
    update_time               TIMESTAMP WITHOUT TIME ZONE NOT NULL,
    real_name                 text,
    carrier_name              text,
    controlling_faction       text,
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
    carrier_docking_access    text,
    UNIQUE (system_id64, body_id, market_id),
    FOREIGN KEY (system_id64, body_id)
        REFERENCES elite.body (system_id64, body_id)
        ON DELETE CASCADE,
    CHECK (economies IS NULL OR jsonb_typeof(economies) = 'object')
);

CREATE TABLE elite.station_market
(
    station_id             bigint PRIMARY KEY
        REFERENCES elite.station (id)
            ON DELETE CASCADE,
    prohibited_commodities text[] NOT NULL,
    update_time            TIMESTAMP WITHOUT TIME ZONE NOT NULL
);

CREATE TABLE elite.station_market_commodity
(
    id           bigserial PRIMARY KEY,
    station_id   bigint                   NOT NULL
        REFERENCES elite.station_market (station_id)
            ON DELETE CASCADE,
    name         text                     NOT NULL,
    symbol       text                     NOT NULL,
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
    station_id  bigint PRIMARY KEY
        REFERENCES elite.station (id)
            ON DELETE CASCADE,
    update_time TIMESTAMP WITHOUT TIME ZONE NOT NULL
);

CREATE TABLE elite.station_shipyard_ship
(
    id         bigserial PRIMARY KEY,
    station_id bigint  NOT NULL
        REFERENCES elite.station_shipyard (station_id)
            ON DELETE CASCADE,
    name       text    NOT NULL,
    symbol     text    NOT NULL,
    ship_id    NUMERIC NOT NULL,
    UNIQUE (station_id, ship_id)
);

CREATE TABLE elite.station_outfitting
(
    station_id  bigint PRIMARY KEY
        REFERENCES elite.station (id)
            ON DELETE CASCADE,
    update_time TIMESTAMP WITHOUT TIME ZONE NOT NULL
);

CREATE TABLE elite.station_outfitting_module
(
    id         bigserial PRIMARY KEY,
    station_id bigint  NOT NULL
        REFERENCES elite.station_outfitting (station_id)
            ON DELETE CASCADE,
    name       text    NOT NULL,
    symbol     text    NOT NULL,
    module_id  NUMERIC NOT NULL,
    class      INTEGER NOT NULL,
    rating     text    NOT NULL,
    category   text    NOT NULL,
    ship       text,
    UNIQUE (station_id, module_id)
);

CREATE TABLE elite.faction
(
    system_id64 elite.u64 NOT NULL REFERENCES elite.system (id64) ON DELETE CASCADE,
    name        text      NOT NULL,
    state       elite.faction_state,
    allegiance  elite.allegiance,
    government  elite.government,
    influence   NUMERIC CHECK (influence IS NULL OR (influence >= 0 AND influence <= 1)),
    PRIMARY KEY (system_id64, name)
);

CREATE TABLE elite.local_faction_state
(
    system_id64  elite.u64                  NOT NULL,
    faction_name text                       NOT NULL,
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
    faction_name text NOT NULL,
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
    id          bigserial PRIMARY KEY,
    system_id64 elite.u64 NOT NULL REFERENCES elite.system (id64) ON DELETE CASCADE,
    power       elite.power_name,
    UNIQUE (system_id64, power)
);

CREATE TABLE elite.power_conflict_progress
(
    id          bigserial PRIMARY KEY,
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
    success_reached boolean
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

