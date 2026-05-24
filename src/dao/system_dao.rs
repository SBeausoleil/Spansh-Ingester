use crate::dao::projection::{EliteRows, Projector};
use crate::ingester_conf::IngesterConfig;
use crate::model::system::StarSystem;
use exn::{ErrorExt, Result, ResultExt};
use postgres::{Client, Config, NoTls, Transaction};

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

struct SystemDao {
    client: Client,
    projector: Projector,
}

impl SystemDao {
    pub fn new(ingeter_config: &IngesterConfig) -> Result<Self, DaoError> {
        let mut pg_conf: Config = Config::new();
        pg_conf
            .user(&ingeter_config.db_user)
            .password(&ingeter_config.db_password)
            .host(&ingeter_config.db_url)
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

    pub fn insert(&mut self, model: &StarSystem) -> Result<(), DaoError> {
        self.projector.project_system(model).or_raise(|| DaoError {
            kind: DaoErrorKind::ProjectionError,
            message: "Failed to project system".to_string(),
            failed_system: Some(model.clone()),
        })?;

        let rows = self.projector.take_rows();


        let tx = self.client.transaction().or_raise(|| DaoError {
            kind: DaoErrorKind::PostgresError,
            message: "Failed to start transaction".to_string(),
            failed_system: Some(model.clone()),
        })?;

        SystemDao::write(&tx, rows, model)?;

        tx.commit().or_raise(|| DaoError {
            kind: DaoErrorKind::PostgresError,
            message: "Failed to commit transaction".to_string(),
            failed_system: Some(model.clone()),
        })?;

        Ok(())
    }

    fn write(tx: &Transaction, rows: EliteRows, model: &StarSystem) -> Result<(), DaoError> {

        Ok(())
    }
}
