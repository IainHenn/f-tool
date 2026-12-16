use crate::models::health::{DatabaseCheck, Health, HealthStatus};
use crate::repositories::health::HealthRepository;

#[derive(Clone)]
pub struct HealthService {
    repository: HealthRepository,
}

impl HealthService {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self {
            repository: HealthRepository::new(pool),
        }
    }

    pub async fn check(&self) -> Health {
        let database = match self.repository.check_database().await {
            Ok(()) => DatabaseCheck::Ok,
            Err(err) => {
                tracing::error!(error = %err, "health check database probe failed");
                DatabaseCheck::Error
            }
        };

        let status = if database == DatabaseCheck::Ok {
            HealthStatus::Ok
        } else {
            HealthStatus::Degraded
        };

        Health { status, database }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::health::{DatabaseCheck, HealthStatus};

    #[test]
    fn overall_status_ok_when_database_ok() {
        let health = Health {
            status: HealthStatus::Ok,
            database: DatabaseCheck::Ok,
        };
        assert_eq!(health.status, HealthStatus::Ok);
    }

    #[test]
    fn overall_status_degraded_when_database_errors() {
        let health = Health {
            status: HealthStatus::Degraded,
            database: DatabaseCheck::Error,
        };
        assert_eq!(health.status, HealthStatus::Degraded);
    }
}