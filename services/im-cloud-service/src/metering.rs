//! Usage metering at (tenant, organization, application, environment) scope.

use chrono::Utc;
use postgres::GenericClient;

use crate::db::{CloudService, new_id, validate_app_scope};
use crate::error::CloudError;
use crate::model::{AppScope, UsageMetricView, UsageSummaryView};

impl CloudService {
    pub fn usage_summary_sync(
        &self,
        app: &AppScope,
        period: Option<&str>,
    ) -> Result<UsageSummaryView, CloudError> {
        validate_app_scope(app)?;
        let period = normalize_period(period)?;
        let mut client = self.connection()?;
        let rows = client.query(
            "SELECT metric, SUM(quantity)::BIGINT FROM im_cloud_usage_records \
             WHERE tenant_id = $1 AND organization_id = $2 AND application_id = $3 \
               AND environment = $4 AND period = $5 \
             GROUP BY metric ORDER BY metric ASC",
            &[
                &app.tenant_id,
                &app.organization_id,
                &app.application_id,
                &app.environment,
                &period,
            ],
        )?;
        let metrics = rows
            .iter()
            .map(|row| UsageMetricView {
                metric: row.get(0),
                quantity: row.get::<_, i64>(1).to_string(),
            })
            .collect();
        Ok(UsageSummaryView { period, metrics })
    }
}

/// Records one usage unit inside the caller's transaction. The period is the
/// UTC calendar month of the event.
pub(crate) fn record_usage(
    client: &mut impl GenericClient,
    app: &AppScope,
    metric: &str,
    quantity: i64,
) -> Result<(), CloudError> {
    if quantity <= 0 {
        return Ok(());
    }
    let period = Utc::now().format("%Y-%m").to_string();
    client.execute(
        "WITH inserted AS ( \
         INSERT INTO im_cloud_usage_records \
         (tenant_id, organization_id, application_id, environment, usage_id, metric, quantity, \
          period) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         RETURNING tenant_id, organization_id, application_id, environment, usage_id, \
            metadata_json, occurred_at) \
         INSERT INTO im_cloud_usage_records_detail \
         (tenant_id, organization_id, application_id, environment, usage_id, metadata_json, \
          occurred_at) \
         SELECT tenant_id, organization_id, application_id, environment, usage_id, \
            metadata_json, occurred_at FROM inserted \
         WHERE inserted.tenant_id = $1 AND inserted.organization_id = $2",
        &[
            &app.tenant_id,
            &app.organization_id,
            &app.application_id,
            &app.environment,
            &new_id("imuse", 24),
            &metric,
            &quantity,
            &period,
        ],
    )?;
    Ok(())
}

fn normalize_period(period: Option<&str>) -> Result<String, CloudError> {
    match period.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(Utc::now().format("%Y-%m").to_string()),
        Some(value) => {
            let bytes = value.as_bytes();
            let valid = bytes.len() == 7
                && bytes[0..4].iter().all(u8::is_ascii_digit)
                && bytes[4] == b'-'
                && bytes[5..7].iter().all(u8::is_ascii_digit)
                && matches!(&value[5..7], "01" | "02" | "03" | "04" | "05" | "06" | "07" | "08" | "09" | "10" | "11" | "12");
            if !valid {
                return Err(CloudError::bad_request(
                    "period must use the YYYY-MM calendar month format",
                ));
            }
            Ok(value.to_owned())
        }
    }
}
