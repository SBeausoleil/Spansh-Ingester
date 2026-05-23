use serde::{Deserialize, Serialize};

/// Allegiance value used by systems, factions, and stations.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Allegiance {
    Alliance,
    Empire,
    Federation,
    Guardian,
    Independent,
    #[serde(rename = "Pilots Federation")]
    PilotsFederation,
    Thargoid,
}

/// Government type from the Spansh dump.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
    #[serde(rename = "Prison Colony")]
    PrisonColony,
    #[serde(rename = "Private Ownership")]
    PrivateOwnership,
    Theocracy,
}

/// Economy type from the Spansh dump.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Economy {
    Agriculture,
    Colony,
    Extraction,
    #[serde(rename = "High Tech")]
    HighTech,
    Industrial,
    Military,
    None,
    Prison,
    #[serde(rename = "Private Enterprise")]
    PrivateEnterprise,
    Refinery,
    Repair,
    Rescue,
    Service,
    Terraforming,
    Tourism,
}

/// Security level of a system.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Security {
    Anarchy,
    High,
    Low,
    Medium,
}

/// Primary body kind.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BodyType {
    Planet,
    Star,
    Barycentre,
}

/// Body subtype from the body dump.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BodySubType {
    #[serde(rename = "Ammonia world")]
    AmmoniaWorld,
    #[serde(rename = "Class I gas giant")]
    ClassIGasGiant,
    #[serde(rename = "Class II gas giant")]
    ClassIiGasGiant,
    #[serde(rename = "Class III gas giant")]
    ClassIiiGasGiant,
    #[serde(rename = "Class IV gas giant")]
    ClassIvGasGiant,
    #[serde(rename = "Class V gas giant")]
    ClassVGasGiant,
    #[serde(rename = "Earth-like world")]
    EarthLikeWorld,
    #[serde(rename = "Gas giant with ammonia-based life")]
    GasGiantWithAmmoniaBasedLife,
    #[serde(rename = "Gas giant with water-based life")]
    GasGiantWithWaterBasedLife,
    #[serde(rename = "Helium gas giant")]
    HeliumGasGiant,
    #[serde(rename = "Helium-rich gas giant")]
    HeliumRichGasGiant,
    #[serde(rename = "High metal content world")]
    HighMetalContentWorld,
    #[serde(rename = "Icy body")]
    IcyBody,
    #[serde(rename = "Metal-rich body")]
    MetalRichBody,
    #[serde(rename = "Rocky Ice world")]
    RockyIceWorld,
    #[serde(rename = "Rocky body")]
    RockyBody,
    #[serde(rename = "Water giant")]
    WaterGiant,
    #[serde(rename = "Water world")]
    WaterWorld,
    #[serde(rename = "A (Blue-White super giant) Star")]
    ABlueWhiteSuperGiantStar,
    #[serde(rename = "A (Blue-White) Star")]
    ABlueWhiteStar,
    #[serde(rename = "B (Blue-White super giant) Star")]
    BBlueWhiteSuperGiantStar,
    #[serde(rename = "B (Blue-White) Star")]
    BBlueWhiteStar,
    #[serde(rename = "Black Hole")]
    BlackHole,
    #[serde(rename = "C Star")]
    CStar,
    #[serde(rename = "CJ Star")]
    CjStar,
    #[serde(rename = "CN Star")]
    CnStar,
    #[serde(rename = "F (White super giant) Star")]
    FWhiteSuperGiantStar,
    #[serde(rename = "F (White) Star")]
    FWhiteStar,
    #[serde(rename = "G (White-Yellow super giant) Star")]
    GWhiteYellowSuperGiantStar,
    #[serde(rename = "G (White-Yellow) Star")]
    GWhiteYellowStar,
    #[serde(rename = "Herbig Ae/Be Star")]
    HerbigAeBeStar,
    #[serde(rename = "K (Yellow-Orange giant) Star")]
    KYellowOrangeGiantStar,
    #[serde(rename = "K (Yellow-Orange) Star")]
    KYellowOrangeStar,
    #[serde(rename = "L (Brown dwarf) Star")]
    LBrownDwarfStar,
    #[serde(rename = "M (Red dwarf) Star")]
    MRedDwarfStar,
    #[serde(rename = "M (Red giant) Star")]
    MRedGiantStar,
    #[serde(rename = "M (Red super giant) Star")]
    MRedSuperGiantStar,
    #[serde(rename = "MS-type Star")]
    MsTypeStar,
    #[serde(rename = "Neutron Star")]
    NeutronStar,
    #[serde(rename = "O (Blue-White) Star")]
    OBlueWhiteStar,
    #[serde(rename = "S-type Star")]
    STypeStar,
    #[serde(rename = "Supermassive Black Hole")]
    SupermassiveBlackHole,
    #[serde(rename = "T (Brown dwarf) Star")]
    TBrownDwarfStar,
    #[serde(rename = "T Tauri Star")]
    TTauriStar,
    #[serde(rename = "White Dwarf (D) Star")]
    WhiteDwarfDStar,
    #[serde(rename = "White Dwarf (DA) Star")]
    WhiteDwarfDaStar,
    #[serde(rename = "White Dwarf (DAB) Star")]
    WhiteDwarfDabStar,
    #[serde(rename = "White Dwarf (DAV) Star")]
    WhiteDwarfDavStar,
    #[serde(rename = "White Dwarf (DAZ) Star")]
    WhiteDwarfDazStar,
    #[serde(rename = "White Dwarf (DB) Star")]
    WhiteDwarfDbStar,
    #[serde(rename = "White Dwarf (DBV) Star")]
    WhiteDwarfDbvStar,
    #[serde(rename = "White Dwarf (DBZ) Star")]
    WhiteDwarfDbzStar,
    #[serde(rename = "White Dwarf (DC) Star")]
    WhiteDwarfDcStar,
    #[serde(rename = "White Dwarf (DCV) Star")]
    WhiteDwarfDcvStar,
    #[serde(rename = "White Dwarf (DQ) Star")]
    WhiteDwarfDqStar,
    #[serde(rename = "Wolf-Rayet C Star")]
    WolfRayetCStar,
    #[serde(rename = "Wolf-Rayet N Star")]
    WolfRayetNStar,
    #[serde(rename = "Wolf-Rayet NC Star")]
    WolfRayetNcStar,
    #[serde(rename = "Wolf-Rayet O Star")]
    WolfRayetOStar,
    #[serde(rename = "Wolf-Rayet Star")]
    WolfRayetStar,
    #[serde(rename = "Y (Brown dwarf) Star")]
    YBrownDwarfStar,
}

/// Star luminosity class.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VolcanismType {
    #[serde(rename = "Carbon Dioxide Geysers")]
    CarbonDioxideGeysers,
    #[serde(rename = "Major Carbon Dioxide Geysers")]
    MajorCarbonDioxideGeysers,
    #[serde(rename = "Major Metallic Magma")]
    MajorMetallicMagma,
    #[serde(rename = "Major Rocky Magma")]
    MajorRockyMagma,
    #[serde(rename = "Major Silicate Vapour Geysers")]
    MajorSilicateVapourGeysers,
    #[serde(rename = "Major Water Geysers")]
    MajorWaterGeysers,
    #[serde(rename = "Major Water Magma")]
    MajorWaterMagma,
    #[serde(rename = "Metallic Magma")]
    MetallicMagma,
    #[serde(rename = "Minor Ammonia Magma")]
    MinorAmmoniaMagma,
    #[serde(rename = "Minor Carbon Dioxide Geysers")]
    MinorCarbonDioxideGeysers,
    #[serde(rename = "Minor Metallic Magma")]
    MinorMetallicMagma,
    #[serde(rename = "Minor Methane Magma")]
    MinorMethaneMagma,
    #[serde(rename = "Minor Nitrogen Magma")]
    MinorNitrogenMagma,
    #[serde(rename = "Minor Rocky Magma")]
    MinorRockyMagma,
    #[serde(rename = "Minor Silicate Vapour Geysers")]
    MinorSilicateVapourGeysers,
    #[serde(rename = "Minor Water Geysers")]
    MinorWaterGeysers,
    #[serde(rename = "Minor Water Magma")]
    MinorWaterMagma,
    #[serde(rename = "No volcanism")]
    NoVolcanism,
    #[serde(rename = "Rocky Magma")]
    RockyMagma,
    #[serde(rename = "Silicate Vapour Geysers")]
    SilicateVapourGeysers,
    #[serde(rename = "Water Geysers")]
    WaterGeysers,
    #[serde(rename = "Water Magma")]
    WaterMagma,
}

/// Terraforming state for planets.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TerraformingState {
    #[serde(rename = "Not terraformable")]
    NotTerraformable,
    Terraformable,
    Terraformed,
    Terraforming,
}

/// Reserve level for planetary resources.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReserveLevel {
    Common,
    Depleted,
    Low,
    Major,
    Pristine,
}

/// Ring type.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RingType {
    Icy,
    #[serde(rename = "Metal Rich")]
    MetalRich,
    Metallic,
    Rocky,
}

/// Belt/ring discriminator used in the relational schema.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BeltRingKind {
    Belt,
    Ring,
}

/// Parent body type used in body parent chains.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BodyParentType {
    Null,
    Star,
    Planet,
    Barycentre,
}

/// Faction state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FactionState {
    Blight,
    Boom,
    Bust,
    #[serde(rename = "Civil Liberty")]
    CivilLiberty,
    #[serde(rename = "Civil Unrest")]
    CivilUnrest,
    #[serde(rename = "Civil War")]
    CivilWar,
    Drought,
    Election,
    Expansion,
    Famine,
    #[serde(rename = "Infrastructure Failure")]
    InfrastructureFailure,
    Investment,
    Lockdown,
    #[serde(rename = "Natural Disaster")]
    NaturalDisaster,
    None,
    Outbreak,
    #[serde(rename = "Pirate Attack")]
    PirateAttack,
    #[serde(rename = "Public Holiday")]
    PublicHoliday,
    Retreat,
    #[serde(rename = "Terrorist Attack")]
    TerroristAttack,
    War,
}

/// State bucket used in relational projection.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FactionStateBucket {
    Active,
    Pending,
    Recovering,
}

/// Power names.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PowerName {
    #[serde(rename = "Aisling Duval")]
    AislingDuval,
    #[serde(rename = "A. Lavigny-Duval")]
    ALavignyDuval,
    #[serde(rename = "Archon Delaine")]
    ArchonDelaine,
    #[serde(rename = "Denton Patreus")]
    DentonPatreus,
    #[serde(rename = "Edmund Mahon")]
    EdmundMahon,
    #[serde(rename = "Felicia Winters")]
    FeliciaWinters,
    #[serde(rename = "Jerome Archer")]
    JeromeArcher,
    #[serde(rename = "Li Yong-Rui")]
    LiYongRui,
    #[serde(rename = "Nakato Kaine")]
    NakatoKaine,
    #[serde(rename = "Pranav Antal")]
    PranavAntal,
    #[serde(rename = "Yuri Grom")]
    YuriGrom,
    #[serde(rename = "Zemina Torval")]
    ZeminaTorval,
}

/// Powerplay state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PowerState {
    Exploited,
    Fortified,
    Stronghold,
    Unoccupied,
}

/// Thargoid war state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ThargoidState {
    None,
    #[serde(rename = "Thargoid Controlled")]
    ThargoidControlled,
    #[serde(rename = "Thargoid Harvest")]
    ThargoidHarvest,
    #[serde(rename = "Thargoid Probing")]
    ThargoidProbing,
    #[serde(rename = "Thargoid Recovery")]
    ThargoidRecovery,
    #[serde(rename = "Thargoid Stronghold")]
    ThargoidStronghold,
}

/// Station kind.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StationType {
    #[serde(rename = "Asteroid base")]
    AsteroidBase,
    #[serde(rename = "Coriolis Starport")]
    CoriolisStarport,
    #[serde(rename = "Dockable Planet Station")]
    DockablePlanetStation,
    #[serde(rename = "Dodec Starport")]
    DodecStarport,
    #[serde(rename = "Drake-Class Carrier")]
    DrakeClassCarrier,
    #[serde(rename = "Mega ship")]
    MegaShip,
    #[serde(rename = "Ocellus Starport")]
    OcellusStarport,
    #[serde(rename = "Orbis Starport")]
    OrbisStarport,
    Outpost,
    #[serde(rename = "Planetary Construction Depot")]
    PlanetaryConstructionDepot,
    #[serde(rename = "Planetary Outpost")]
    PlanetaryOutpost,
    #[serde(rename = "Planetary Port")]
    PlanetaryPort,
    Settlement,
    #[serde(rename = "Space Construction Depot")]
    SpaceConstructionDepot,
    #[serde(rename = "Surface Settlement")]
    SurfaceSettlement,
}

/// Station operational state.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StationState {
    Construction,
    Damaged,
    UnderAttack,
    UnderRepairs,
}

/// Service offered by a station.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StationService {
    #[serde(rename = "Flight Controller")]
    FlightController,
    #[serde(rename = "Station Operations")]
    StationOperations,
    Dock,
    Autodock,
    #[serde(rename = "Station Menu")]
    StationMenu,
    Contacts,
    Refuel,
    Market,
    Repair,
    Workshop,
    Missions,
    #[serde(rename = "Search and Rescue")]
    SearchAndRescue,
    #[serde(rename = "Missions Generated")]
    MissionsGenerated,
    Restock,
    #[serde(rename = "Social Space")]
    SocialSpace,
    #[serde(rename = "Black Market")]
    BlackMarket,
    #[serde(rename = "Interstellar Factors Contact")]
    InterstellarFactorsContact,
    Powerplay,
    #[serde(rename = "System Colonisation")]
    SystemColonisation,
    #[serde(rename = "Crew Lounge")]
    CrewLounge,
    #[serde(rename = "Universal Cartographics")]
    UniversalCartographics,
    Outfitting,
    Livery,
    #[serde(rename = "Construction Services")]
    ConstructionServices,
    Shop,
    Bartender,
    #[serde(rename = "Vista Genomics")]
    VistaGenomics,
    Shipyard,
    #[serde(rename = "Pioneer Supplies")]
    PioneerSupplies,
    #[serde(rename = "Apex Interstellar")]
    ApexInterstellar,
    Tuning,
    #[serde(rename = "Fleet Carrier Fuel")]
    FleetCarrierFuel,
    #[serde(rename = "Fleet Carrier Management")]
    FleetCarrierManagement,
    #[serde(rename = "Frontline Solutions")]
    FrontlineSolutions,
    #[serde(rename = "Refinery Contact")]
    RefineryContact,
    #[serde(rename = "Redemption Office")]
    RedemptionOffice,
    #[serde(rename = "Technology Broker")]
    TechnologyBroker,
    #[serde(rename = "Material Trader")]
    MaterialTrader,
    #[serde(rename = "Squadron Bank")]
    SquadronBank,
    #[serde(rename = "Fleet Carrier Administration")]
    FleetCarrierAdministration,
    #[serde(rename = "On Dock Mission")]
    OnDockMission,
    #[serde(rename = "Fleet Carrier Vendor")]
    FleetCarrierVendor,
}

/// Commodity category in station markets.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommodityCategory {
    Chemicals,
    #[serde(rename = "Consumer Items")]
    ConsumerItems,
    Foods,
    #[serde(rename = "Industrial Materials")]
    IndustrialMaterials,
    #[serde(rename = "Legal Drugs")]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CodexGenus {
    #[serde(rename = "$Codex_Ent_Aleoids_Genus_Name;")]
    Aleoids,
    #[serde(rename = "$Codex_Ent_Bacterial_Genus_Name;")]
    Bacterial,
    #[serde(rename = "$Codex_Ent_Brancae_Name;")]
    Brancae,
    #[serde(rename = "$Codex_Ent_Cactoid_Genus_Name;")]
    Cactoid,
    #[serde(rename = "$Codex_Ent_Clypeus_Genus_Name;")]
    Clypeus,
    #[serde(rename = "$Codex_Ent_Conchas_Genus_Name;")]
    Conchas,
    #[serde(rename = "$Codex_Ent_Cone_Name;")]
    Cone,
    #[serde(rename = "$Codex_Ent_Electricae_Genus_Name;")]
    Electricae,
    #[serde(rename = "$Codex_Ent_Fonticulus_Genus_Name;")]
    Fonticulus,
    #[serde(rename = "$Codex_Ent_Fumerolas_Genus_Name;")]
    Fumerolas,
    #[serde(rename = "$Codex_Ent_Fungoids_Genus_Name;")]
    Fungoids,
    #[serde(rename = "$Codex_Ent_Ground_Struct_Ice_Name;")]
    GroundStructIce,
    #[serde(rename = "$Codex_Ent_Osseus_Genus_Name;")]
    Osseus,
    #[serde(rename = "$Codex_Ent_Recepta_Genus_Name;")]
    Recepta,
    #[serde(rename = "$Codex_Ent_Shrubs_Genus_Name;")]
    Shrubs,
    #[serde(rename = "$Codex_Ent_Sphere_Name;")]
    Sphere,
    #[serde(rename = "$Codex_Ent_Stratum_Genus_Name;")]
    Stratum,
    #[serde(rename = "$Codex_Ent_Tubus_Genus_Name;")]
    Tubus,
    #[serde(rename = "$Codex_Ent_Tussocks_Genus_Name;")]
    Tussocks,
    #[serde(rename = "$Codex_Ent_Tube_Name;")]
    Tube,
    #[serde(rename = "$Codex_Ent_Vents_Name;")]
    Vents,
}

/// Star spectral class constrained by the database enum.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SpectralClass {
    #[serde(rename = "A")]
    A,
    #[serde(rename = "A0")]
    A0,
    #[serde(rename = "A1")]
    A1,
    #[serde(rename = "A2")]
    A2,
    #[serde(rename = "A3")]
    A3,
    #[serde(rename = "A4")]
    A4,
    #[serde(rename = "A5")]
    A5,
    #[serde(rename = "A6")]
    A6,
    #[serde(rename = "A7")]
    A7,
    #[serde(rename = "A8")]
    A8,
    #[serde(rename = "A9")]
    A9,
    #[serde(rename = "AeBe0")]
    Aebe0,
    #[serde(rename = "AeBe1")]
    Aebe1,
    #[serde(rename = "AeBe2")]
    Aebe2,
    #[serde(rename = "AeBe3")]
    Aebe3,
    #[serde(rename = "AeBe4")]
    Aebe4,
    #[serde(rename = "AeBe5")]
    Aebe5,
    #[serde(rename = "AeBe6")]
    Aebe6,
    #[serde(rename = "AeBe7")]
    Aebe7,
    #[serde(rename = "AeBe8")]
    Aebe8,
    #[serde(rename = "AeBe9")]
    Aebe9,
    #[serde(rename = "B")]
    B,
    #[serde(rename = "B0")]
    B0,
    #[serde(rename = "B1")]
    B1,
    #[serde(rename = "B2")]
    B2,
    #[serde(rename = "B3")]
    B3,
    #[serde(rename = "B4")]
    B4,
    #[serde(rename = "B5")]
    B5,
    #[serde(rename = "B6")]
    B6,
    #[serde(rename = "B7")]
    B7,
    #[serde(rename = "B8")]
    B8,
    #[serde(rename = "B9")]
    B9,
    #[serde(rename = "C0")]
    C0,
    #[serde(rename = "C1")]
    C1,
    #[serde(rename = "C2")]
    C2,
    #[serde(rename = "C3")]
    C3,
    #[serde(rename = "C4")]
    C4,
    #[serde(rename = "C5")]
    C5,
    #[serde(rename = "C6")]
    C6,
    #[serde(rename = "C7")]
    C7,
    #[serde(rename = "C8")]
    C8,
    #[serde(rename = "C9")]
    C9,
    #[serde(rename = "CJ4")]
    Cj4,
    #[serde(rename = "CJ5")]
    Cj5,
    #[serde(rename = "CJ6")]
    Cj6,
    #[serde(rename = "CN4")]
    Cn4,
    #[serde(rename = "CN5")]
    Cn5,
    #[serde(rename = "CN6")]
    Cn6,
    #[serde(rename = "DA0")]
    Da0,
    #[serde(rename = "DAB0")]
    Dab0,
    #[serde(rename = "DAV0")]
    Dav0,
    #[serde(rename = "DAZ0")]
    Daz0,
    #[serde(rename = "DB0")]
    Db0,
    #[serde(rename = "DC0")]
    Dc0,
    #[serde(rename = "F")]
    F,
    #[serde(rename = "F0")]
    F0,
    #[serde(rename = "F1")]
    F1,
    #[serde(rename = "F2")]
    F2,
    #[serde(rename = "F3")]
    F3,
    #[serde(rename = "F4")]
    F4,
    #[serde(rename = "F5")]
    F5,
    #[serde(rename = "F6")]
    F6,
    #[serde(rename = "F7")]
    F7,
    #[serde(rename = "F8")]
    F8,
    #[serde(rename = "F9")]
    F9,
    #[serde(rename = "G")]
    G,
    #[serde(rename = "G0")]
    G0,
    #[serde(rename = "G1")]
    G1,
    #[serde(rename = "G2")]
    G2,
    #[serde(rename = "G3")]
    G3,
    #[serde(rename = "G4")]
    G4,
    #[serde(rename = "G5")]
    G5,
    #[serde(rename = "G6")]
    G6,
    #[serde(rename = "G7")]
    G7,
    #[serde(rename = "G8")]
    G8,
    #[serde(rename = "G9")]
    G9,
    #[serde(rename = "H0")]
    H0,
    #[serde(rename = "K")]
    K,
    #[serde(rename = "K0")]
    K0,
    #[serde(rename = "K1")]
    K1,
    #[serde(rename = "K2")]
    K2,
    #[serde(rename = "K3")]
    K3,
    #[serde(rename = "K4")]
    K4,
    #[serde(rename = "K5")]
    K5,
    #[serde(rename = "K6")]
    K6,
    #[serde(rename = "K7")]
    K7,
    #[serde(rename = "K8")]
    K8,
    #[serde(rename = "K9")]
    K9,
    #[serde(rename = "L")]
    L,
    #[serde(rename = "L0")]
    L0,
    #[serde(rename = "L1")]
    L1,
    #[serde(rename = "L2")]
    L2,
    #[serde(rename = "L3")]
    L3,
    #[serde(rename = "L4")]
    L4,
    #[serde(rename = "L5")]
    L5,
    #[serde(rename = "L6")]
    L6,
    #[serde(rename = "L7")]
    L7,
    #[serde(rename = "L8")]
    L8,
    #[serde(rename = "L9")]
    L9,
    #[serde(rename = "M")]
    M,
    #[serde(rename = "M0")]
    M0,
    #[serde(rename = "M1")]
    M1,
    #[serde(rename = "M2")]
    M2,
    #[serde(rename = "M3")]
    M3,
    #[serde(rename = "M4")]
    M4,
    #[serde(rename = "M5")]
    M5,
    #[serde(rename = "M6")]
    M6,
    #[serde(rename = "M7")]
    M7,
    #[serde(rename = "M8")]
    M8,
    #[serde(rename = "M9")]
    M9,
    #[serde(rename = "MS0")]
    Ms0,
    #[serde(rename = "MS1")]
    Ms1,
    #[serde(rename = "MS2")]
    Ms2,
    #[serde(rename = "MS3")]
    Ms3,
    #[serde(rename = "MS4")]
    Ms4,
    #[serde(rename = "MS5")]
    Ms5,
    #[serde(rename = "MS6")]
    Ms6,
    #[serde(rename = "O")]
    O,
    #[serde(rename = "O0")]
    O0,
    #[serde(rename = "O1")]
    O1,
    #[serde(rename = "O2")]
    O2,
    #[serde(rename = "O3")]
    O3,
    #[serde(rename = "O4")]
    O4,
    #[serde(rename = "O5")]
    O5,
    #[serde(rename = "O6")]
    O6,
    #[serde(rename = "O7")]
    O7,
    #[serde(rename = "O8")]
    O8,
    #[serde(rename = "O9")]
    O9,
    #[serde(rename = "S0")]
    S0,
    #[serde(rename = "S1")]
    S1,
    #[serde(rename = "S2")]
    S2,
    #[serde(rename = "S3")]
    S3,
    #[serde(rename = "S4")]
    S4,
    #[serde(rename = "S5")]
    S5,
    #[serde(rename = "S6")]
    S6,
    #[serde(rename = "S7")]
    S7,
    #[serde(rename = "T")]
    T,
    #[serde(rename = "T0")]
    T0,
    #[serde(rename = "T1")]
    T1,
    #[serde(rename = "T2")]
    T2,
    #[serde(rename = "T3")]
    T3,
    #[serde(rename = "T4")]
    T4,
    #[serde(rename = "T5")]
    T5,
    #[serde(rename = "T6")]
    T6,
    #[serde(rename = "T7")]
    T7,
    #[serde(rename = "T8")]
    T8,
    #[serde(rename = "T9")]
    T9,
    #[serde(rename = "TTS0")]
    Tts0,
    #[serde(rename = "TTS1")]
    Tts1,
    #[serde(rename = "TTS2")]
    Tts2,
    #[serde(rename = "TTS3")]
    Tts3,
    #[serde(rename = "TTS4")]
    Tts4,
    #[serde(rename = "TTS5")]
    Tts5,
    #[serde(rename = "TTS6")]
    Tts6,
    #[serde(rename = "TTS7")]
    Tts7,
    #[serde(rename = "TTS8")]
    Tts8,
    #[serde(rename = "TTS9")]
    Tts9,
    #[serde(rename = "W1")]
    W1,
    #[serde(rename = "W2")]
    W2,
    #[serde(rename = "W3")]
    W3,
    #[serde(rename = "W4")]
    W4,
    #[serde(rename = "W5")]
    W5,
    #[serde(rename = "W6")]
    W6,
    #[serde(rename = "W7")]
    W7,
    #[serde(rename = "W8")]
    W8,
    #[serde(rename = "W9")]
    W9,
    #[serde(rename = "WC0")]
    Wc0,
    #[serde(rename = "WC2")]
    Wc2,
    #[serde(rename = "WC5")]
    Wc5,
    #[serde(rename = "WC6")]
    Wc6,
    #[serde(rename = "WN0")]
    Wn0,
    #[serde(rename = "WN3")]
    Wn3,
    #[serde(rename = "WN5")]
    Wn5,
    #[serde(rename = "WNC0")]
    Wnc0,
    #[serde(rename = "WO0")]
    Wo0,
    #[serde(rename = "Y0")]
    Y0,
    #[serde(rename = "Y1")]
    Y1,
    #[serde(rename = "Y2")]
    Y2,
    #[serde(rename = "Y3")]
    Y3,
    #[serde(rename = "Y4")]
    Y4,
    #[serde(rename = "Y5")]
    Y5,
    #[serde(rename = "Y6")]
    Y6,
    #[serde(rename = "Y9")]
    Y9,
}

/// Atmosphere type constrained by the database enum.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AtmosphereType {
    #[serde(rename = "Ammonia")]
    Ammonia,
    #[serde(rename = "Ammonia and Oxygen")]
    AmmoniaAndOxygen,
    #[serde(rename = "Ammonia-rich")]
    AmmoniaRich,
    #[serde(rename = "Argon")]
    Argon,
    #[serde(rename = "Argon-rich")]
    ArgonRich,
    #[serde(rename = "Carbon dioxide")]
    CarbonDioxide,
    #[serde(rename = "Carbon dioxide-rich")]
    CarbonDioxideRich,
    #[serde(rename = "Helium")]
    Helium,
    #[serde(rename = "Hot Argon")]
    HotArgon,
    #[serde(rename = "Hot Argon-rich")]
    HotArgonRich,
    #[serde(rename = "Hot Carbon dioxide")]
    HotCarbonDioxide,
    #[serde(rename = "Hot Carbon dioxide-rich")]
    HotCarbonDioxideRich,
    #[serde(rename = "Hot Metallic vapour")]
    HotMetallicVapour,
    #[serde(rename = "Hot Silicate vapour")]
    HotSilicateVapour,
    #[serde(rename = "Hot Sulphur dioxide")]
    HotSulphurDioxide,
    #[serde(rename = "Hot Water")]
    HotWater,
    #[serde(rename = "Hot Water-rich")]
    HotWaterRich,
    #[serde(rename = "Hot thick Ammonia")]
    HotThickAmmonia,
    #[serde(rename = "Hot thick Ammonia-rich")]
    HotThickAmmoniaRich,
    #[serde(rename = "Hot thick Argon")]
    HotThickArgon,
    #[serde(rename = "Hot thick Argon-rich")]
    HotThickArgonRich,
    #[serde(rename = "Hot thick Carbon dioxide")]
    HotThickCarbonDioxide,
    #[serde(rename = "Hot thick Carbon dioxide-rich")]
    HotThickCarbonDioxideRich,
    #[serde(rename = "Hot thick Metallic vapour")]
    HotThickMetallicVapour,
    #[serde(rename = "Hot thick Methane")]
    HotThickMethane,
    #[serde(rename = "Hot thick Methane-rich")]
    HotThickMethaneRich,
    #[serde(rename = "Hot thick Nitrogen")]
    HotThickNitrogen,
    #[serde(rename = "Hot thick Silicate vapour")]
    HotThickSilicateVapour,
    #[serde(rename = "Hot thick Sulphur dioxide")]
    HotThickSulphurDioxide,
    #[serde(rename = "Hot thick Water")]
    HotThickWater,
    #[serde(rename = "Hot thick Water-rich")]
    HotThickWaterRich,
    #[serde(rename = "Hot thin Carbon dioxide")]
    HotThinCarbonDioxide,
    #[serde(rename = "Hot thin Metallic vapour")]
    HotThinMetallicVapour,
    #[serde(rename = "Hot thin Silicate vapour")]
    HotThinSilicateVapour,
    #[serde(rename = "Hot thin Sulphur dioxide")]
    HotThinSulphurDioxide,
    #[serde(rename = "Methane")]
    Methane,
    #[serde(rename = "Methane-rich")]
    MethaneRich,
    #[serde(rename = "Neon-rich")]
    NeonRich,
    #[serde(rename = "Nitrogen")]
    Nitrogen,
    #[serde(rename = "No atmosphere")]
    NoAtmosphere,
    #[serde(rename = "Oxygen")]
    Oxygen,
    #[serde(rename = "Suitable for water-based life")]
    SuitableForWaterBasedLife,
    #[serde(rename = "Sulphur dioxide")]
    SulphurDioxide,
    #[serde(rename = "Thick Ammonia")]
    ThickAmmonia,
    #[serde(rename = "Thick Ammonia and Oxygen")]
    ThickAmmoniaAndOxygen,
    #[serde(rename = "Thick Ammonia-rich")]
    ThickAmmoniaRich,
    #[serde(rename = "Thick Argon")]
    ThickArgon,
    #[serde(rename = "Thick Argon-rich")]
    ThickArgonRich,
    #[serde(rename = "Thick Carbon dioxide")]
    ThickCarbonDioxide,
    #[serde(rename = "Thick Carbon dioxide-rich")]
    ThickCarbonDioxideRich,
    #[serde(rename = "Thick Helium")]
    ThickHelium,
    #[serde(rename = "Thick Methane")]
    ThickMethane,
    #[serde(rename = "Thick Methane-rich")]
    ThickMethaneRich,
    #[serde(rename = "Thick Nitrogen")]
    ThickNitrogen,
    #[serde(rename = "Thick No atmosphere")]
    ThickNoAtmosphere,
    #[serde(rename = "Thick Suitable for water-based life")]
    ThickSuitableForWaterBasedLife,
    #[serde(rename = "Thick Sulphur dioxide")]
    ThickSulphurDioxide,
    #[serde(rename = "Thick Water")]
    ThickWater,
    #[serde(rename = "Thick Water-rich")]
    ThickWaterRich,
    #[serde(rename = "Thin Ammonia")]
    ThinAmmonia,
    #[serde(rename = "Thin Ammonia and Oxygen")]
    ThinAmmoniaAndOxygen,
    #[serde(rename = "Thin Ammonia-rich")]
    ThinAmmoniaRich,
    #[serde(rename = "Thin Argon")]
    ThinArgon,
    #[serde(rename = "Thin Argon-rich")]
    ThinArgonRich,
    #[serde(rename = "Thin Carbon dioxide")]
    ThinCarbonDioxide,
    #[serde(rename = "Thin Carbon dioxide-rich")]
    ThinCarbonDioxideRich,
    #[serde(rename = "Thin Helium")]
    ThinHelium,
    #[serde(rename = "Thin Methane")]
    ThinMethane,
    #[serde(rename = "Thin Methane-rich")]
    ThinMethaneRich,
    #[serde(rename = "Thin Neon")]
    ThinNeon,
    #[serde(rename = "Thin Neon-rich")]
    ThinNeonRich,
    #[serde(rename = "Thin Nitrogen")]
    ThinNitrogen,
    #[serde(rename = "Thin Oxygen")]
    ThinOxygen,
    #[serde(rename = "Thin Sulphur dioxide")]
    ThinSulphurDioxide,
    #[serde(rename = "Thin Water")]
    ThinWater,
    #[serde(rename = "Thin Water-rich")]
    ThinWaterRich,
    #[serde(rename = "Water")]
    Water,
    #[serde(rename = "Water-rich")]
    WaterRich,
}
