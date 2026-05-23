-- PostgreSQL schema for Spansh Galaxy dump (galaxy.schema.json)
-- Time columns use timestamp without time zone by requirement.

create domain elite.u64 as numeric(20, 0)
  check (value >= 0);

create type elite.allegiance_enum as enum (
  'Alliance',
  'Empire',
  'Federation',
  'Guardian',
  'Independent',
  'Pilots Federation',
  'Thargoid'
);

create type elite.government_enum as enum (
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

create type elite.economy_enum as enum (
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

create type elite.security_enum as enum (
  'Anarchy',
  'High',
  'Low',
  'Medium'
);

create type elite.body_type_enum as enum (
  'Planet',
  'Star',
  'Barycentre'
);

create type elite.body_sub_type_enum as enum (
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

create type elite.spectral_class_enum as enum (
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

create type elite.luminosity_enum as enum (
  'I', 'II', 'III', 'IIIa', 'IIIab', 'IIIb',
  'IIa', 'IIab', 'IIb', 'IV', 'IVa', 'IVab', 'IVb',
  'Ia', 'Ia0', 'Iab', 'Ib', 'O', 'V', 'VI', 'VII',
  'Va', 'Vab', 'Vb', 'Vz'
);

create type elite.volcanism_type_enum as enum (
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

create type elite.atmosphere_type_enum as enum (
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

create type elite.terraforming_state_enum as enum (
  'Not terraformable',
  'Terraformable',
  'Terraformed',
  'Terraforming'
);

create type elite.reserve_level_enum as enum (
  'Common',
  'Depleted',
  'Low',
  'Major',
  'Pristine'
);

create type elite.ring_type_enum as enum (
  'Icy',
  'Metal Rich',
  'Metallic',
  'Rocky'
);

create type elite.belt_ring_kind_enum as enum (
  'belt',
  'ring'
);

create type elite.faction_state_enum as enum (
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

create type elite.faction_state_bucket_enum as enum (
  'active',
  'pending',
  'recovering'
);

create type elite.power_name_enum as enum (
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

create type elite.power_state_enum as enum (
  'Exploited',
  'Fortified',
  'Stronghold',
  'Unoccupied'
);

create type elite.thargoid_state_enum as enum (
  'None',
  'Thargoid Controlled',
  'Thargoid Harvest',
  'Thargoid Probing',
  'Thargoid Recovery',
  'Thargoid Stronghold'
);

create type elite.station_type_enum as enum (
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

create type elite.station_state_enum as enum (
  'Construction',
  'Damaged',
  'UnderAttack',
  'UnderRepairs'
);

create type elite.station_service_enum as enum (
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

create type elite.body_parent_type_enum as enum (
  'Null',
  'Star',
  'Planet',
  'Barycentre'
);

create type elite.commodity_category_enum as enum (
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

create type elite.codex_genus_enum as enum (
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

create table elite.system (
  id64 elite.u64 primary key,
  name text not null,
  coord_x double precision not null,
  coord_y double precision not null,
  coord_z double precision not null,
  allegiance elite.allegiance_enum,
  government elite.government_enum,
  primary_economy elite.economy_enum,
  secondary_economy elite.economy_enum,
  security elite.security_enum,
  population bigint check (population is null or population >= 0),
  body_count integer check (body_count is null or body_count >= 0),
  updated_at timestamp without time zone not null,
  controlling_power elite.power_name_enum,
  power_state elite.power_state_enum,
  power_state_control_progress numeric,
  power_state_reinforcement numeric check (power_state_reinforcement is null or power_state_reinforcement >= 0),
  power_state_undermining numeric check (power_state_undermining is null or power_state_undermining >= 0),
  timestamps jsonb,
  check (timestamps is null or jsonb_typeof(timestamps) = 'object')
);

create table elite.body (
  system_id64 elite.u64 not null references elite.system(id64) on delete cascade,
  body_id elite.u64 not null,
  id64 elite.u64 not null,
  name text not null,
  update_time timestamp without time zone not null,
  type elite.body_type_enum,
  sub_type elite.body_sub_type_enum,
  orbital_period numeric,
  semi_major_axis numeric,
  orbital_eccentricity numeric check (orbital_eccentricity is null or (orbital_eccentricity >= 0 and orbital_eccentricity <= 1)),
  orbital_inclination numeric,
  arg_of_periapsis numeric check (arg_of_periapsis is null or (arg_of_periapsis >= 0 and arg_of_periapsis <= 360)),
  mean_anomaly numeric check (mean_anomaly is null or (mean_anomaly >= 0 and mean_anomaly <= 360)),
  ascending_node numeric check (ascending_node is null or (ascending_node >= -180 and ascending_node <= 180)),
  distance_to_arrival numeric check (distance_to_arrival is null or distance_to_arrival >= 0),
  main_star boolean,
  age integer check (age is null or age >= 0),
  spectral_class elite.spectral_class_enum,
  luminosity elite.luminosity_enum,
  absolute_magnitude numeric,
  solar_masses numeric check (solar_masses is null or solar_masses >= 0),
  solar_radius numeric check (solar_radius is null or solar_radius >= 0),
  surface_temperature numeric check (surface_temperature is null or surface_temperature >= 0),
  rotational_period numeric,
  rotational_period_tidally_locked boolean,
  axial_tilt numeric,
  is_landable boolean,
  gravity numeric check (gravity is null or gravity >= 0),
  earth_masses numeric check (earth_masses is null or earth_masses >= 0),
  radius numeric check (radius is null or radius >= 0),
  surface_pressure numeric check (surface_pressure is null or surface_pressure >= 0),
  volcanism_type elite.volcanism_type_enum,
  atmosphere_type elite.atmosphere_type_enum,
  atmosphere_composition jsonb,
  solid_composition jsonb,
  terraforming_state elite.terraforming_state_enum,
  materials jsonb,
  reserve_level elite.reserve_level_enum,
  primary key (system_id64, body_id),
  unique (system_id64, id64),
  check (atmosphere_composition is null or jsonb_typeof(atmosphere_composition) = 'object'),
  check (solid_composition is null or jsonb_typeof(solid_composition) = 'object'),
  check (materials is null or jsonb_typeof(materials) = 'object')
);

create table elite.body_timestamp (
  system_id64 elite.u64 not null,
  body_id elite.u64 not null,
  field_name text not null,
  updated_at timestamp without time zone not null,
  primary key (system_id64, body_id, field_name),
  foreign key (system_id64, body_id)
    references elite.body(system_id64, body_id)
    on delete cascade
);

create table elite.body_parent (
  system_id64 elite.u64 not null,
  body_id elite.u64 not null,
  parent_order smallint not null,
  parent_type elite.body_parent_type_enum not null,
  parent_body_id elite.u64 not null,
  primary key (system_id64, body_id, parent_order),
  foreign key (system_id64, body_id)
    references elite.body(system_id64, body_id)
    on delete cascade
);

create table elite.body_signal (
  system_id64 elite.u64 not null,
  body_id elite.u64 not null,
  signal_counts jsonb,
  update_time timestamp without time zone,
  genuses elite.codex_genus_enum[],
  primary key (system_id64, body_id),
  foreign key (system_id64, body_id)
    references elite.body(system_id64, body_id)
    on delete cascade,
  check (signal_counts is null or jsonb_typeof(signal_counts) = 'object'),
  check (signal_counts is not null or update_time is not null or genuses is not null)
);

create table elite.body_belt_ring (
  id bigserial primary key,
  system_id64 elite.u64 not null,
  body_id elite.u64 not null,
  kind elite.belt_ring_kind_enum not null,
  name text not null,
  type elite.ring_type_enum not null,
  mass numeric not null check (mass >= 0),
  inner_radius numeric not null check (inner_radius >= 0),
  outer_radius numeric not null check (outer_radius >= 0),
  id64 elite.u64,
  unique (system_id64, body_id, kind, name),
  foreign key (system_id64, body_id)
    references elite.body(system_id64, body_id)
    on delete cascade
);

create table elite.body_belt_ring_signal (
  belt_ring_id bigint primary key
    references elite.body_belt_ring(id)
    on delete cascade,
  signal_counts jsonb not null,
  update_time timestamp without time zone not null,
  check (jsonb_typeof(signal_counts) = 'object')
);

create table elite.station (
  id bigserial primary key,
  system_id64 elite.u64 not null references elite.system(id64) on delete cascade,
  body_id elite.u64,
  name text not null,
  market_id bigint not null check (market_id >= 0),
  update_time timestamp without time zone not null,
  real_name text,
  carrier_name text,
  controlling_faction text,
  controlling_faction_state elite.faction_state_enum,
  distance_to_arrival numeric check (distance_to_arrival is null or distance_to_arrival >= 0),
  primary_economy elite.economy_enum,
  secondary_economy elite.economy_enum,
  economies jsonb,
  allegiance elite.allegiance_enum,
  government elite.government_enum,
  services elite.station_service_enum[],
  type elite.station_type_enum,
  state elite.station_state_enum,
  latitude numeric,
  longitude numeric,
  landing_pad_large integer check (landing_pad_large is null or landing_pad_large >= 0),
  landing_pad_medium integer check (landing_pad_medium is null or landing_pad_medium >= 0),
  landing_pad_small integer check (landing_pad_small is null or landing_pad_small >= 0),
  carrier_docking_access text,
  unique (system_id64, body_id, market_id),
  foreign key (system_id64, body_id)
    references elite.body(system_id64, body_id)
    on delete cascade,
  check (economies is null or jsonb_typeof(economies) = 'object')
);

create table elite.station_market (
  station_id bigint primary key
    references elite.station(id)
    on delete cascade,
  prohibited_commodities text[] not null,
  update_time timestamp without time zone not null
);

create table elite.station_market_commodity (
  id bigserial primary key,
  station_id bigint not null
    references elite.station_market(station_id)
    on delete cascade,
  name text not null,
  symbol text not null,
  category elite.commodity_category_enum not null,
  commodity_id integer not null,
  demand integer not null check (demand >= 0),
  supply integer not null check (supply >= 0),
  buy_price integer not null check (buy_price >= 0),
  sell_price integer not null check (sell_price >= 0),
  unique (station_id, commodity_id)
);

create table elite.station_shipyard (
  station_id bigint primary key
    references elite.station(id)
    on delete cascade,
  update_time timestamp without time zone not null
);

create table elite.station_shipyard_ship (
  id bigserial primary key,
  station_id bigint not null
    references elite.station_shipyard(station_id)
    on delete cascade,
  name text not null,
  symbol text not null,
  ship_id numeric not null,
  unique (station_id, ship_id)
);

create table elite.station_outfitting (
  station_id bigint primary key
    references elite.station(id)
    on delete cascade,
  update_time timestamp without time zone not null
);

create table elite.station_outfitting_module (
  id bigserial primary key,
  station_id bigint not null
    references elite.station_outfitting(station_id)
    on delete cascade,
  name text not null,
  symbol text not null,
  module_id numeric not null,
  class integer not null,
  rating text not null,
  category text not null,
  ship text,
  unique (station_id, module_id)
);

create table elite.faction (
  system_id64 elite.u64 not null references elite.system(id64) on delete cascade,
  name text not null,
  state elite.faction_state_enum,
  allegiance elite.allegiance_enum,
  government elite.government_enum,
  influence numeric check (influence is null or (influence >= 0 and influence <= 1)),
  primary key (system_id64, name)
);

create table elite.faction_state (
  system_id64 elite.u64 not null,
  faction_name text not null,
  bucket elite.faction_state_bucket_enum not null,
  state elite.faction_state_enum not null,
  trend numeric,
  primary key (system_id64, faction_name, bucket, state),
  foreign key (system_id64, faction_name)
    references elite.faction(system_id64, name)
    on delete cascade
);

create table elite.system_controlling_faction (
  system_id64 elite.u64 primary key
    references elite.system(id64)
    on delete cascade,
  faction_name text not null,
  state elite.faction_state_enum,
  allegiance elite.allegiance_enum,
  government elite.government_enum,
  influence numeric check (influence is null or (influence >= 0 and influence <= 1)),
  foreign key (system_id64, faction_name)
    references elite.faction(system_id64, name)
);

create table elite.system_controlling_faction_state (
  system_id64 elite.u64 not null,
  bucket elite.faction_state_bucket_enum not null,
  state elite.faction_state_enum not null,
  trend numeric,
  primary key (system_id64, bucket, state),
  foreign key (system_id64)
    references elite.system_controlling_faction(system_id64)
    on delete cascade
);

create table elite.system_power (
  id bigserial primary key,
  system_id64 elite.u64 not null references elite.system(id64) on delete cascade,
  power elite.power_name_enum,
  unique (system_id64, power)
);

create table elite.power_conflict_progress (
  id bigserial primary key,
  system_id64 elite.u64 not null references elite.system(id64) on delete cascade,
  power elite.power_name_enum,
  progress numeric not null check (progress >= 0),
  foreign key (system_id64, power)
    references elite.system_power(system_id64, power),
  unique (system_id64, power)
);

create table elite.thargoid_war (
  system_id64 elite.u64 primary key
    references elite.system(id64)
    on delete cascade,
  current_state elite.thargoid_state_enum,
  success_state elite.thargoid_state_enum,
  failure_state elite.thargoid_state_enum,
  progress numeric check (progress is null or (progress >= 0 and progress <= 1)),
  days_remaining numeric check (days_remaining is null or days_remaining >= 0),
  ports_remaining numeric check (ports_remaining is null or ports_remaining >= 0),
  success_reached boolean
);

alter table elite.station
  add constraint fk_station_controlling_faction
  foreign key (system_id64, controlling_faction)
  references elite.faction(system_id64, name);

alter table elite.system
  add constraint fk_system_controlling_power
  foreign key (id64, controlling_power)
  references elite.system_power(system_id64, power)
  deferrable initially deferred;

create index idx_body_system_name on elite.body(system_id64, name);
create index idx_station_system on elite.station(system_id64);
create index idx_faction_system on elite.faction(system_id64);
create index idx_system_name on elite.system(name);
create unique index uq_system_power_single_null on elite.system_power(system_id64)
  where power is null;
create unique index uq_power_conflict_progress_single_null on elite.power_conflict_progress(system_id64)
  where power is null;
