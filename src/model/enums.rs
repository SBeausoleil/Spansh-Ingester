use postgres_types::{FromSql, ToSql};
use serde::{Deserialize, Serialize};
use spansh_ingester_macros::expand_renames;

/// Allegiance value used by systems, factions, and stations.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "allegiance")]
#[postgres(allow_mismatch)]
pub enum Allegiance {
    Alliance,
    Empire,
    Federation,
    Guardian,
    Independent,
    #[rename_serde_postgres("Pilots Federation")]
    PilotsFederation,
    Thargoid,
}

/// Government type from the Spansh dump.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "government")]
#[postgres(allow_mismatch)]
pub enum Government {
    Anarchy,
    Communism,
    Confederacy,
    Cooperative,
    Corporate,
    Democracy,
    Dictatorship,
    Engineer,
    Feudal,
    Megaconstruction,
    None,
    Patronage,
    Prison,
    #[rename_serde_postgres("Prison Colony")]
    PrisonColony,
    #[rename_serde_postgres("Private Ownership")]
    PrivateOwnership,
    Theocracy,
}

/// Economy type from the Spansh dump.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "economy")]
#[postgres(allow_mismatch)]
pub enum Economy {
    Agriculture,
    Colony,
    Extraction,
    #[rename_serde_postgres("High Tech")]
    HighTech,
    Industrial,
    Military,
    None,
    Prison,
    #[rename_serde_postgres("Private Enterprise")]
    PrivateEnterprise,
    Refinery,
    Repair,
    Rescue,
    Service,
    Terraforming,
    Tourism,
}

/// Security level of a system.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "security")]
#[postgres(allow_mismatch)]
pub enum Security {
    Anarchy,
    High,
    Low,
    Medium,
}

/// Primary body kind.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "body_type")]
#[postgres(allow_mismatch)]
pub enum BodyType {
    Planet,
    Star,
    Barycentre,
}

/// Body subtype from the body dump.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "body_sub_type")]
#[postgres(allow_mismatch)]
pub enum BodySubType {
    #[rename_serde_postgres("Ammonia world")]
    AmmoniaWorld,
    #[rename_serde_postgres("Class I gas giant")]
    ClassIGasGiant,
    #[rename_serde_postgres("Class II gas giant")]
    ClassIiGasGiant,
    #[rename_serde_postgres("Class III gas giant")]
    ClassIiiGasGiant,
    #[rename_serde_postgres("Class IV gas giant")]
    ClassIvGasGiant,
    #[rename_serde_postgres("Class V gas giant")]
    ClassVGasGiant,
    #[rename_serde_postgres("Earth-like world")]
    EarthLikeWorld,
    #[rename_serde_postgres("Gas giant with ammonia-based life")]
    GasGiantWithAmmoniaBasedLife,
    #[rename_serde_postgres("Gas giant with water-based life")]
    GasGiantWithWaterBasedLife,
    #[rename_serde_postgres("Helium gas giant")]
    HeliumGasGiant,
    #[rename_serde_postgres("Helium-rich gas giant")]
    HeliumRichGasGiant,
    #[rename_serde_postgres("High metal content world")]
    HighMetalContentWorld,
    #[rename_serde_postgres("Icy body")]
    IcyBody,
    #[rename_serde_postgres("Metal-rich body")]
    MetalRichBody,
    #[rename_serde_postgres("Rocky Ice world")]
    RockyIceWorld,
    #[rename_serde_postgres("Rocky body")]
    RockyBody,
    #[rename_serde_postgres("Water giant")]
    WaterGiant,
    #[rename_serde_postgres("Water world")]
    WaterWorld,
    #[rename_serde_postgres("A (Blue-White super giant) Star")]
    ABlueWhiteSuperGiantStar,
    #[rename_serde_postgres("A (Blue-White) Star")]
    ABlueWhiteStar,
    #[rename_serde_postgres("B (Blue-White super giant) Star")]
    BBlueWhiteSuperGiantStar,
    #[rename_serde_postgres("B (Blue-White) Star")]
    BBlueWhiteStar,
    #[rename_serde_postgres("Black Hole")]
    BlackHole,
    #[rename_serde_postgres("C Star")]
    CStar,
    #[rename_serde_postgres("CJ Star")]
    CjStar,
    #[rename_serde_postgres("CN Star")]
    CnStar,
    #[rename_serde_postgres("F (White super giant) Star")]
    FWhiteSuperGiantStar,
    #[rename_serde_postgres("F (White) Star")]
    FWhiteStar,
    #[rename_serde_postgres("G (White-Yellow super giant) Star")]
    GWhiteYellowSuperGiantStar,
    #[rename_serde_postgres("G (White-Yellow) Star")]
    GWhiteYellowStar,
    #[rename_serde_postgres("Herbig Ae/Be Star")]
    HerbigAeBeStar,
    #[rename_serde_postgres("K (Yellow-Orange giant) Star")]
    KYellowOrangeGiantStar,
    #[rename_serde_postgres("K (Yellow-Orange) Star")]
    KYellowOrangeStar,
    #[rename_serde_postgres("L (Brown dwarf) Star")]
    LBrownDwarfStar,
    #[rename_serde_postgres("M (Red dwarf) Star")]
    MRedDwarfStar,
    #[rename_serde_postgres("M (Red giant) Star")]
    MRedGiantStar,
    #[rename_serde_postgres("M (Red super giant) Star")]
    MRedSuperGiantStar,
    #[rename_serde_postgres("MS-type Star")]
    MsTypeStar,
    #[rename_serde_postgres("Neutron Star")]
    NeutronStar,
    #[rename_serde_postgres("O (Blue-White) Star")]
    OBlueWhiteStar,
    #[rename_serde_postgres("S-type Star")]
    STypeStar,
    #[rename_serde_postgres("Supermassive Black Hole")]
    SupermassiveBlackHole,
    #[rename_serde_postgres("T (Brown dwarf) Star")]
    TBrownDwarfStar,
    #[rename_serde_postgres("T Tauri Star")]
    TTauriStar,
    #[rename_serde_postgres("White Dwarf (D) Star")]
    WhiteDwarfDStar,
    #[rename_serde_postgres("White Dwarf (DA) Star")]
    WhiteDwarfDaStar,
    #[rename_serde_postgres("White Dwarf (DAB) Star")]
    WhiteDwarfDabStar,
    #[rename_serde_postgres("White Dwarf (DAV) Star")]
    WhiteDwarfDavStar,
    #[rename_serde_postgres("White Dwarf (DAZ) Star")]
    WhiteDwarfDazStar,
    #[rename_serde_postgres("White Dwarf (DB) Star")]
    WhiteDwarfDbStar,
    #[rename_serde_postgres("White Dwarf (DBV) Star")]
    WhiteDwarfDbvStar,
    #[rename_serde_postgres("White Dwarf (DBZ) Star")]
    WhiteDwarfDbzStar,
    #[rename_serde_postgres("White Dwarf (DC) Star")]
    WhiteDwarfDcStar,
    #[rename_serde_postgres("White Dwarf (DCV) Star")]
    WhiteDwarfDcvStar,
    #[rename_serde_postgres("White Dwarf (DQ) Star")]
    WhiteDwarfDqStar,
    #[rename_serde_postgres("Wolf-Rayet C Star")]
    WolfRayetCStar,
    #[rename_serde_postgres("Wolf-Rayet N Star")]
    WolfRayetNStar,
    #[rename_serde_postgres("Wolf-Rayet NC Star")]
    WolfRayetNcStar,
    #[rename_serde_postgres("Wolf-Rayet O Star")]
    WolfRayetOStar,
    #[rename_serde_postgres("Wolf-Rayet Star")]
    WolfRayetStar,
    #[rename_serde_postgres("Y (Brown dwarf) Star")]
    YBrownDwarfStar,
}

/// Star luminosity class.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "luminosity")]
#[postgres(allow_mismatch)]
pub enum Luminosity {
    I,
    II,
    III,
    IIIa,
    IIIab,
    IIIb,
    IIa,
    IIab,
    IIb,
    IV,
    IVa,
    IVab,
    IVb,
    Ia,
    Ia0,
    Iab,
    Ib,
    O,
    V,
    VI,
    VII,
    Va,
    Vab,
    Vb,
    Vz,
}

/// Volcanism type for planetary bodies.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "volcanism_type")]
#[postgres(allow_mismatch)]
pub enum VolcanismType {
    #[rename_serde_postgres("Carbon Dioxide Geysers")]
    CarbonDioxideGeysers,
    #[rename_serde_postgres("Major Carbon Dioxide Geysers")]
    MajorCarbonDioxideGeysers,
    #[rename_serde_postgres("Major Metallic Magma")]
    MajorMetallicMagma,
    #[rename_serde_postgres("Major Rocky Magma")]
    MajorRockyMagma,
    #[rename_serde_postgres("Major Silicate Vapour Geysers")]
    MajorSilicateVapourGeysers,
    #[rename_serde_postgres("Major Water Geysers")]
    MajorWaterGeysers,
    #[rename_serde_postgres("Major Water Magma")]
    MajorWaterMagma,
    #[rename_serde_postgres("Metallic Magma")]
    MetallicMagma,
    #[rename_serde_postgres("Minor Ammonia Magma")]
    MinorAmmoniaMagma,
    #[rename_serde_postgres("Minor Carbon Dioxide Geysers")]
    MinorCarbonDioxideGeysers,
    #[rename_serde_postgres("Minor Metallic Magma")]
    MinorMetallicMagma,
    #[rename_serde_postgres("Minor Methane Magma")]
    MinorMethaneMagma,
    #[rename_serde_postgres("Minor Nitrogen Magma")]
    MinorNitrogenMagma,
    #[rename_serde_postgres("Minor Rocky Magma")]
    MinorRockyMagma,
    #[rename_serde_postgres("Minor Silicate Vapour Geysers")]
    MinorSilicateVapourGeysers,
    #[rename_serde_postgres("Minor Water Geysers")]
    MinorWaterGeysers,
    #[rename_serde_postgres("Minor Water Magma")]
    MinorWaterMagma,
    #[rename_serde_postgres("No volcanism")]
    NoVolcanism,
    #[rename_serde_postgres("Rocky Magma")]
    RockyMagma,
    #[rename_serde_postgres("Silicate Vapour Geysers")]
    SilicateVapourGeysers,
    #[rename_serde_postgres("Water Geysers")]
    WaterGeysers,
    #[rename_serde_postgres("Water Magma")]
    WaterMagma,
}

/// Terraforming state for planets.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "terraforming_state")]
#[postgres(allow_mismatch)]
pub enum TerraformingState {
    #[rename_serde_postgres("Not terraformable")]
    NotTerraformable,
    Terraformable,
    Terraformed,
    Terraforming,
}

/// Reserve level for planetary resources.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "reserve_level")]
#[postgres(allow_mismatch)]
pub enum ReserveLevel {
    Common,
    Depleted,
    Low,
    Major,
    Pristine,
}

/// Ring type.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "ring_type")]
#[postgres(allow_mismatch)]
pub enum RingType {
    Icy,
    #[rename_serde_postgres("Metal Rich")]
    MetalRich,
    Metallic,
    Rocky,
}

/// Belt/ring discriminator used in the relational schema.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[serde(rename_all = "lowercase")]
#[postgres(name = "belt_ring_kind")]
#[postgres(allow_mismatch)]
pub enum BeltRingKind {
    Belt,
    Ring,
}

/// Parent body type used in body parent chains.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "body_parent_type")]
#[postgres(allow_mismatch)]
pub enum BodyParentType {
    Null,
    Star,
    Planet,
    Barycentre,
}

/// Faction state.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "faction_state")]
#[postgres(allow_mismatch)]
pub enum FactionState {
    Blight,
    Boom,
    Bust,
    #[rename_serde_postgres("Civil Liberty")]
    CivilLiberty,
    #[rename_serde_postgres("Civil Unrest")]
    CivilUnrest,
    #[rename_serde_postgres("Civil War")]
    CivilWar,
    Drought,
    Election,
    Expansion,
    Famine,
    #[rename_serde_postgres("Infrastructure Failure")]
    InfrastructureFailure,
    Investment,
    Lockdown,
    #[rename_serde_postgres("Natural Disaster")]
    NaturalDisaster,
    None,
    Outbreak,
    #[rename_serde_postgres("Pirate Attack")]
    PirateAttack,
    #[rename_serde_postgres("Public Holiday")]
    PublicHoliday,
    Retreat,
    #[rename_serde_postgres("Terrorist Attack")]
    TerroristAttack,
    War,
}

/// State bucket used in relational projection.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[serde(rename_all = "lowercase")]
#[postgres(name = "faction_state_bucket")]
#[postgres(allow_mismatch)]
pub enum FactionStateBucket {
    Active,
    Pending,
    Recovering,
}

/// Power names.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "power_name")]
#[postgres(allow_mismatch)]
pub enum PowerName {
    #[rename_serde_postgres("Aisling Duval")]
    AislingDuval,
    #[rename_serde_postgres("A. Lavigny-Duval")]
    ALavignyDuval,
    #[rename_serde_postgres("Archon Delaine")]
    ArchonDelaine,
    #[rename_serde_postgres("Denton Patreus")]
    DentonPatreus,
    #[rename_serde_postgres("Edmund Mahon")]
    EdmundMahon,
    #[rename_serde_postgres("Felicia Winters")]
    FeliciaWinters,
    #[rename_serde_postgres("Jerome Archer")]
    JeromeArcher,
    #[rename_serde_postgres("Li Yong-Rui")]
    LiYongRui,
    #[rename_serde_postgres("Nakato Kaine")]
    NakatoKaine,
    #[rename_serde_postgres("Pranav Antal")]
    PranavAntal,
    #[rename_serde_postgres("Yuri Grom")]
    YuriGrom,
    #[rename_serde_postgres("Zemina Torval")]
    ZeminaTorval,
}

/// Powerplay state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "power_state")]
#[postgres(allow_mismatch)]
pub enum PowerState {
    Exploited,
    Fortified,
    Stronghold,
    Unoccupied,
}

/// Thargoid war state.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "thargoid_state")]
#[postgres(allow_mismatch)]
pub enum ThargoidState {
    None,
    #[rename_serde_postgres("Thargoid Controlled")]
    ThargoidControlled,
    #[rename_serde_postgres("Thargoid Harvest")]
    ThargoidHarvest,
    #[rename_serde_postgres("Thargoid Probing")]
    ThargoidProbing,
    #[rename_serde_postgres("Thargoid Recovery")]
    ThargoidRecovery,
    #[rename_serde_postgres("Thargoid Stronghold")]
    ThargoidStronghold,
}

/// Station kind.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "station_type")]
#[postgres(allow_mismatch)]
pub enum StationType {
    #[rename_serde_postgres("Asteroid base")]
    AsteroidBase,
    #[rename_serde_postgres("Coriolis Starport")]
    CoriolisStarport,
    #[rename_serde_postgres("Dockable Planet Station")]
    DockablePlanetStation,
    #[rename_serde_postgres("Dodec Starport")]
    DodecStarport,
    #[rename_serde_postgres("Drake-Class Carrier")]
    DrakeClassCarrier,
    #[rename_serde_postgres("Mega ship")]
    MegaShip,
    #[rename_serde_postgres("Ocellus Starport")]
    OcellusStarport,
    #[rename_serde_postgres("Orbis Starport")]
    OrbisStarport,
    Outpost,
    #[rename_serde_postgres("Planetary Construction Depot")]
    PlanetaryConstructionDepot,
    #[rename_serde_postgres("Planetary Outpost")]
    PlanetaryOutpost,
    #[rename_serde_postgres("Planetary Port")]
    PlanetaryPort,
    Settlement,
    #[rename_serde_postgres("Space Construction Depot")]
    SpaceConstructionDepot,
    #[rename_serde_postgres("Surface Settlement")]
    SurfaceSettlement,
}

/// Station operational state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "station_state")]
#[postgres(allow_mismatch)]
pub enum StationState {
    Construction,
    Damaged,
    UnderAttack,
    UnderRepairs,
}

/// Service offered by a station.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "station_service")]
#[postgres(allow_mismatch)]
pub enum StationService {
    #[rename_serde_postgres("Flight Controller")]
    FlightController,
    #[rename_serde_postgres("Station Operations")]
    StationOperations,
    Dock,
    Autodock,
    #[rename_serde_postgres("Station Menu")]
    StationMenu,
    Contacts,
    Refuel,
    Market,
    Repair,
    Workshop,
    Missions,
    #[rename_serde_postgres("Search and Rescue")]
    SearchAndRescue,
    #[rename_serde_postgres("Missions Generated")]
    MissionsGenerated,
    Restock,
    #[rename_serde_postgres("Social Space")]
    SocialSpace,
    #[rename_serde_postgres("Black Market")]
    BlackMarket,
    #[rename_serde_postgres("Interstellar Factors Contact")]
    InterstellarFactorsContact,
    Powerplay,
    #[rename_serde_postgres("System Colonisation")]
    SystemColonisation,
    #[rename_serde_postgres("Crew Lounge")]
    CrewLounge,
    #[rename_serde_postgres("Universal Cartographics")]
    UniversalCartographics,
    Outfitting,
    Livery,
    #[rename_serde_postgres("Construction Services")]
    ConstructionServices,
    Shop,
    Bartender,
    #[rename_serde_postgres("Vista Genomics")]
    VistaGenomics,
    Shipyard,
    #[rename_serde_postgres("Pioneer Supplies")]
    PioneerSupplies,
    #[rename_serde_postgres("Apex Interstellar")]
    ApexInterstellar,
    Tuning,
    #[rename_serde_postgres("Fleet Carrier Fuel")]
    FleetCarrierFuel,
    #[rename_serde_postgres("Fleet Carrier Management")]
    FleetCarrierManagement,
    #[rename_serde_postgres("Frontline Solutions")]
    FrontlineSolutions,
    #[rename_serde_postgres("Refinery Contact")]
    RefineryContact,
    #[rename_serde_postgres("Redemption Office")]
    RedemptionOffice,
    #[rename_serde_postgres("Technology Broker")]
    TechnologyBroker,
    #[rename_serde_postgres("Material Trader")]
    MaterialTrader,
    #[rename_serde_postgres("Squadron Bank")]
    SquadronBank,
    #[rename_serde_postgres("Fleet Carrier Administration")]
    FleetCarrierAdministration,
    #[rename_serde_postgres("On Dock Mission")]
    OnDockMission,
    #[rename_serde_postgres("Fleet Carrier Vendor")]
    FleetCarrierVendor,
}

/// Commodity category in station markets.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "commodity_category")]
#[postgres(allow_mismatch)]
pub enum CommodityCategory {
    Chemicals,
    #[rename_serde_postgres("Consumer Items")]
    ConsumerItems,
    Foods,
    #[rename_serde_postgres("Industrial Materials")]
    IndustrialMaterials,
    #[rename_serde_postgres("Legal Drugs")]
    LegalDrugs,
    Machinery,
    Medicines,
    Metals,
    Minerals,
    Salvage,
    Slavery,
    Technology,
    Textiles,
    Waste,
    Weapons,
}

/// Codex genus values in body signals.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "codex_genus")]
#[postgres(allow_mismatch)]
pub enum CodexGenus {
    #[rename_serde_postgres("$Codex_Ent_Aleoids_Genus_Name;")]
    Aleoids,
    #[rename_serde_postgres("$Codex_Ent_Bacterial_Genus_Name;")]
    Bacterial,
    #[rename_serde_postgres("$Codex_Ent_Brancae_Name;")]
    Brancae,
    #[rename_serde_postgres("$Codex_Ent_Cactoid_Genus_Name;")]
    Cactoid,
    #[rename_serde_postgres("$Codex_Ent_Clypeus_Genus_Name;")]
    Clypeus,
    #[rename_serde_postgres("$Codex_Ent_Conchas_Genus_Name;")]
    Conchas,
    #[rename_serde_postgres("$Codex_Ent_Cone_Name;")]
    Cone,
    #[rename_serde_postgres("$Codex_Ent_Electricae_Genus_Name;")]
    Electricae,
    #[rename_serde_postgres("$Codex_Ent_Fonticulus_Genus_Name;")]
    Fonticulus,
    #[rename_serde_postgres("$Codex_Ent_Fumerolas_Genus_Name;")]
    Fumerolas,
    #[rename_serde_postgres("$Codex_Ent_Fungoids_Genus_Name;")]
    Fungoids,
    #[rename_serde_postgres("$Codex_Ent_Ground_Struct_Ice_Name;")]
    GroundStructIce,
    #[rename_serde_postgres("$Codex_Ent_Osseus_Genus_Name;")]
    Osseus,
    #[rename_serde_postgres("$Codex_Ent_Recepta_Genus_Name;")]
    Recepta,
    #[rename_serde_postgres("$Codex_Ent_Shrubs_Genus_Name;")]
    Shrubs,
    #[rename_serde_postgres("$Codex_Ent_Sphere_Name;")]
    Sphere,
    #[rename_serde_postgres("$Codex_Ent_Stratum_Genus_Name;")]
    Stratum,
    #[rename_serde_postgres("$Codex_Ent_Tubus_Genus_Name;")]
    Tubus,
    #[rename_serde_postgres("$Codex_Ent_Tussocks_Genus_Name;")]
    Tussocks,
    #[rename_serde_postgres("$Codex_Ent_Tube_Name;")]
    Tube,
    #[rename_serde_postgres("$Codex_Ent_Vents_Name;")]
    Vents,
}

/// Star spectral class constrained by the database enum.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "spectral_class")]
#[postgres(allow_mismatch)]
pub enum SpectralClass {
    A,
    A0,
    A1,
    A2,
    A3,
    A4,
    A5,
    A6,
    A7,
    A8,
    A9,
    #[rename_serde_postgres("AeBe0")]
    Aebe0,
    #[rename_serde_postgres("AeBe1")]
    Aebe1,
    #[rename_serde_postgres("AeBe2")]
    Aebe2,
    #[rename_serde_postgres("AeBe3")]
    Aebe3,
    #[rename_serde_postgres("AeBe4")]
    Aebe4,
    #[rename_serde_postgres("AeBe5")]
    Aebe5,
    #[rename_serde_postgres("AeBe6")]
    Aebe6,
    #[rename_serde_postgres("AeBe7")]
    Aebe7,
    #[rename_serde_postgres("AeBe8")]
    Aebe8,
    #[rename_serde_postgres("AeBe9")]
    Aebe9,
    B,
    B0,
    B1,
    B2,
    B3,
    B4,
    B5,
    B6,
    B7,
    B8,
    B9,
    C0,
    C1,
    C2,
    C3,
    C4,
    C5,
    C6,
    C7,
    C8,
    C9,
    #[rename_serde_postgres("CJ4")]
    Cj4,
    #[rename_serde_postgres("CJ5")]
    Cj5,
    #[rename_serde_postgres("CJ6")]
    Cj6,
    #[rename_serde_postgres("CN4")]
    Cn4,
    #[rename_serde_postgres("CN5")]
    Cn5,
    #[rename_serde_postgres("CN6")]
    Cn6,
    #[rename_serde_postgres("DA0")]
    Da0,
    #[rename_serde_postgres("DAB0")]
    Dab0,
    #[rename_serde_postgres("DAV0")]
    Dav0,
    #[rename_serde_postgres("DAZ0")]
    Daz0,
    #[rename_serde_postgres("DB0")]
    Db0,
    #[rename_serde_postgres("DC0")]
    Dc0,
    F,
    F0,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    G,
    G0,
    G1,
    G2,
    G3,
    G4,
    G5,
    G6,
    G7,
    G8,
    G9,
    H0,
    K,
    K0,
    K1,
    K2,
    K3,
    K4,
    K5,
    K6,
    K7,
    K8,
    K9,
    L,
    L0,
    L1,
    L2,
    L3,
    L4,
    L5,
    L6,
    L7,
    L8,
    L9,
    M,
    M0,
    M1,
    M2,
    M3,
    M4,
    M5,
    M6,
    M7,
    M8,
    M9,
    #[rename_serde_postgres("MS0")]
    Ms0,
    #[rename_serde_postgres("MS1")]
    Ms1,
    #[rename_serde_postgres("MS2")]
    Ms2,
    #[rename_serde_postgres("MS3")]
    Ms3,
    #[rename_serde_postgres("MS4")]
    Ms4,
    #[rename_serde_postgres("MS5")]
    Ms5,
    #[rename_serde_postgres("MS6")]
    Ms6,
    O,
    O0,
    O1,
    O2,
    O3,
    O4,
    O5,
    O6,
    O7,
    O8,
    O9,
    S0,
    S1,
    S2,
    S3,
    S4,
    S5,
    S6,
    S7,
    T,
    T0,
    T1,
    T2,
    T3,
    T4,
    T5,
    T6,
    T7,
    T8,
    T9,
    #[rename_serde_postgres("TTS0")]
    Tts0,
    #[rename_serde_postgres("TTS1")]
    Tts1,
    #[rename_serde_postgres("TTS2")]
    Tts2,
    #[rename_serde_postgres("TTS3")]
    Tts3,
    #[rename_serde_postgres("TTS4")]
    Tts4,
    #[rename_serde_postgres("TTS5")]
    Tts5,
    #[rename_serde_postgres("TTS6")]
    Tts6,
    #[rename_serde_postgres("TTS7")]
    Tts7,
    #[rename_serde_postgres("TTS8")]
    Tts8,
    #[rename_serde_postgres("TTS9")]
    Tts9,
    W1,
    W2,
    W3,
    W4,
    W5,
    W6,
    W7,
    W8,
    W9,
    #[rename_serde_postgres("WC0")]
    Wc0,
    #[rename_serde_postgres("WC2")]
    Wc2,
    #[rename_serde_postgres("WC5")]
    Wc5,
    #[rename_serde_postgres("WC6")]
    Wc6,
    #[rename_serde_postgres("WN0")]
    Wn0,
    #[rename_serde_postgres("WN3")]
    Wn3,
    #[rename_serde_postgres("WN5")]
    Wn5,
    #[rename_serde_postgres("WNC0")]
    Wnc0,
    #[rename_serde_postgres("WO0")]
    Wo0,
    Y0,
    Y1,
    Y2,
    Y3,
    Y4,
    Y5,
    Y6,
    Y9,
}

/// Atmosphere type constrained by the database enum.
#[expand_renames]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, ToSql, FromSql)]
#[postgres(name = "atmosphere_type")]
#[postgres(allow_mismatch)]
pub enum AtmosphereType {
    Ammonia,
    #[rename_serde_postgres("Ammonia and Oxygen")]
    AmmoniaAndOxygen,
    #[rename_serde_postgres("Ammonia-rich")]
    AmmoniaRich,
    Argon,
    #[rename_serde_postgres("Argon-rich")]
    ArgonRich,
    #[rename_serde_postgres("Carbon dioxide")]
    CarbonDioxide,
    #[rename_serde_postgres("Carbon dioxide-rich")]
    CarbonDioxideRich,
    Helium,
    #[rename_serde_postgres("Hot Argon")]
    HotArgon,
    #[rename_serde_postgres("Hot Argon-rich")]
    HotArgonRich,
    #[rename_serde_postgres("Hot Carbon dioxide")]
    HotCarbonDioxide,
    #[rename_serde_postgres("Hot Carbon dioxide-rich")]
    HotCarbonDioxideRich,
    #[rename_serde_postgres("Hot Metallic vapour")]
    HotMetallicVapour,
    #[rename_serde_postgres("Hot Silicate vapour")]
    HotSilicateVapour,
    #[rename_serde_postgres("Hot Sulphur dioxide")]
    HotSulphurDioxide,
    #[rename_serde_postgres("Hot Water")]
    HotWater,
    #[rename_serde_postgres("Hot Water-rich")]
    HotWaterRich,
    #[rename_serde_postgres("Hot thick Ammonia")]
    HotThickAmmonia,
    #[rename_serde_postgres("Hot thick Ammonia-rich")]
    HotThickAmmoniaRich,
    #[rename_serde_postgres("Hot thick Argon")]
    HotThickArgon,
    #[rename_serde_postgres("Hot thick Argon-rich")]
    HotThickArgonRich,
    #[rename_serde_postgres("Hot thick Carbon dioxide")]
    HotThickCarbonDioxide,
    #[rename_serde_postgres("Hot thick Carbon dioxide-rich")]
    HotThickCarbonDioxideRich,
    #[rename_serde_postgres("Hot thick Metallic vapour")]
    HotThickMetallicVapour,
    #[rename_serde_postgres("Hot thick Methane")]
    HotThickMethane,
    #[rename_serde_postgres("Hot thick Methane-rich")]
    HotThickMethaneRich,
    #[rename_serde_postgres("Hot thick Nitrogen")]
    HotThickNitrogen,
    #[rename_serde_postgres("Hot thick Silicate vapour")]
    HotThickSilicateVapour,
    #[rename_serde_postgres("Hot thick Sulphur dioxide")]
    HotThickSulphurDioxide,
    #[rename_serde_postgres("Hot thick Water")]
    HotThickWater,
    #[rename_serde_postgres("Hot thick Water-rich")]
    HotThickWaterRich,
    #[rename_serde_postgres("Hot thin Carbon dioxide")]
    HotThinCarbonDioxide,
    #[rename_serde_postgres("Hot thin Metallic vapour")]
    HotThinMetallicVapour,
    #[rename_serde_postgres("Hot thin Silicate vapour")]
    HotThinSilicateVapour,
    #[rename_serde_postgres("Hot thin Sulphur dioxide")]
    HotThinSulphurDioxide,
    Methane,
    #[rename_serde_postgres("Methane-rich")]
    MethaneRich,
    #[rename_serde_postgres("Neon-rich")]
    NeonRich,
    Nitrogen,
    #[rename_serde_postgres("No atmosphere")]
    NoAtmosphere,
    Oxygen,
    #[rename_serde_postgres("Suitable for water-based life")]
    SuitableForWaterBasedLife,
    #[rename_serde_postgres("Sulphur dioxide")]
    SulphurDioxide,
    #[rename_serde_postgres("Thick Ammonia")]
    ThickAmmonia,
    #[rename_serde_postgres("Thick Ammonia and Oxygen")]
    ThickAmmoniaAndOxygen,
    #[rename_serde_postgres("Thick Ammonia-rich")]
    ThickAmmoniaRich,
    #[rename_serde_postgres("Thick Argon")]
    ThickArgon,
    #[rename_serde_postgres("Thick Argon-rich")]
    ThickArgonRich,
    #[rename_serde_postgres("Thick Carbon dioxide")]
    ThickCarbonDioxide,
    #[rename_serde_postgres("Thick Carbon dioxide-rich")]
    ThickCarbonDioxideRich,
    #[rename_serde_postgres("Thick Helium")]
    ThickHelium,
    #[rename_serde_postgres("Thick Methane")]
    ThickMethane,
    #[rename_serde_postgres("Thick Methane-rich")]
    ThickMethaneRich,
    #[rename_serde_postgres("Thick Nitrogen")]
    ThickNitrogen,
    #[rename_serde_postgres("Thick No atmosphere")]
    ThickNoAtmosphere,
    #[rename_serde_postgres("Thick Suitable for water-based life")]
    ThickSuitableForWaterBasedLife,
    #[rename_serde_postgres("Thick Sulphur dioxide")]
    ThickSulphurDioxide,
    #[rename_serde_postgres("Thick Water")]
    ThickWater,
    #[rename_serde_postgres("Thick Water-rich")]
    ThickWaterRich,
    #[rename_serde_postgres("Thin Ammonia")]
    ThinAmmonia,
    #[rename_serde_postgres("Thin Ammonia and Oxygen")]
    ThinAmmoniaAndOxygen,
    #[rename_serde_postgres("Thin Ammonia-rich")]
    ThinAmmoniaRich,
    #[rename_serde_postgres("Thin Argon")]
    ThinArgon,
    #[rename_serde_postgres("Thin Argon-rich")]
    ThinArgonRich,
    #[rename_serde_postgres("Thin Carbon dioxide")]
    ThinCarbonDioxide,
    #[rename_serde_postgres("Thin Carbon dioxide-rich")]
    ThinCarbonDioxideRich,
    #[rename_serde_postgres("Thin Helium")]
    ThinHelium,
    #[rename_serde_postgres("Thin Methane")]
    ThinMethane,
    #[rename_serde_postgres("Thin Methane-rich")]
    ThinMethaneRich,
    #[rename_serde_postgres("Thin Neon")]
    ThinNeon,
    #[rename_serde_postgres("Thin Neon-rich")]
    ThinNeonRich,
    #[rename_serde_postgres("Thin Nitrogen")]
    ThinNitrogen,
    #[rename_serde_postgres("Thin Oxygen")]
    ThinOxygen,
    #[rename_serde_postgres("Thin Sulphur dioxide")]
    ThinSulphurDioxide,
    #[rename_serde_postgres("Thin Water")]
    ThinWater,
    #[rename_serde_postgres("Thin Water-rich")]
    ThinWaterRich,
    Water,
    #[rename_serde_postgres("Water-rich")]
    WaterRich,
}

