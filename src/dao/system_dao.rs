use crate::dao::projection::{EliteRows, Projector};
use crate::ingester_conf::IngesterConfig;
use crate::model::Numeric;
use crate::model::system::StarSystem;
use exn::{Result, ResultExt};
use postgres::{Client, Config, NoTls, Transaction};
use serde::Serialize;

#[derive(Debug)]
pub struct DaoError {
    kind: DaoErrorKind,
    message: String,
    failed_system: Option<StarSystem>,
}

#[derive(Debug)]
pub enum DaoErrorKind {
    ProjectionError,
    PostgresError,
}

impl std::error::Error for DaoError {}
impl std::fmt::Display for DaoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DAO error: {:?}", self)
    }
}

pub struct SystemDao {
    client: Client,
    projector: Projector,
}

impl SystemDao {
    /// Creates a DAO instance with a live PostgreSQL connection.
    pub fn new(ingeter_config: &IngesterConfig) -> Result<Self, DaoError> {
        let mut pg_conf: Config = Config::new();
        pg_conf
            .user(&ingeter_config.db_user)
            .password(&ingeter_config.db_password)
            .host(&ingeter_config.db_host)
            .application_name("elite");

        let client = pg_conf.connect(NoTls).or_raise(|| DaoError {
            kind: DaoErrorKind::PostgresError,
            message: "Failed to connect to the database".to_string(),
            failed_system: None,
        })?;

        Ok(SystemDao {
            client,
            projector: Projector::new(),
        })
    }

    /// Projects and inserts one `StarSystem` in a single transaction.
    ///
    /// Existing rows for the same system id are removed first (`ON DELETE CASCADE`
    /// cleans children), then all projected rows are inserted again in a deterministic
    /// order that satisfies foreign-key dependencies.
    pub fn insert(&mut self, model: &StarSystem) -> Result<(), DaoError> {
        self.projector.project_system(model).or_raise(|| DaoError {
            kind: DaoErrorKind::ProjectionError,
            message: "Failed to project system".to_string(),
            failed_system: Some(model.clone()),
        })?;

        let rows = self.projector.take_rows();

        let mut tx = self.client.transaction().or_raise(|| DaoError {
            kind: DaoErrorKind::PostgresError,
            message: "Failed to start transaction".to_string(),
            failed_system: Some(model.clone()),
        })?;

        SystemDao::write(&mut tx, rows, model)?;

        tx.commit().or_raise(|| DaoError {
            kind: DaoErrorKind::PostgresError,
            message: "Failed to commit transaction".to_string(),
            failed_system: Some(model.clone()),
        })?;

        Ok(())
    }

    /// Writes all projected row sets to PostgreSQL.
    ///
    /// Enum fields are written as text and explicitly cast to PostgreSQL enum types,
    /// which prevents mismatches between Rust type names and SQL enum labels.
    fn write(tx: &mut Transaction, rows: EliteRows, model: &StarSystem) -> Result<(), DaoError> {
        todo!()
    }
}
