//! Read-only Passport facts from the verified Gate 4 ledger.

use std::collections::{BTreeSet, HashSet};

use chrono::NaiveDate;
use guru_domain::passport_assessment::{Role, Slice, pair, windows};
use guru_domain::passport_metrics::{Metric, Provider, Range, Timing, date};
use rust_decimal::{Decimal, prelude::ToPrimitive};
use uuid::Uuid;

use super::evaluation_business::{self, BusinessContext, BusinessPeriod, BusinessRevision};
use crate::AppState;
use crate::error::ApiResult;
use crate::extract::CurrentUser;

#[derive(Default)]
pub(super) struct Ledger {
    records: Vec<(BusinessContext, BusinessRevision)>,
    closed: Vec<BusinessPeriod>,
}

impl Ledger {
    pub async fn load(state: &AppState, user: &CurrentUser, project: Uuid) -> ApiResult<Self> {
        let records = evaluation_business::latest_records(state, user, project).await?;
        let closed = if records.is_empty() {
            Vec::new()
        } else {
            evaluation_business::passport_closed_periods(state, user, project, &records).await?
        };
        Ok(Self { records, closed })
    }

    pub fn slices(
        &self,
        timing: &Timing,
        today: NaiveDate,
        products: Option<&BTreeSet<Uuid>>,
    ) -> Vec<Slice> {
        let Some(last_complete) = today.pred_opt() else {
            return Vec::new();
        };
        if timing.planned {
            let baseline = timing.before.as_ref().and_then(|range| {
                self.slice(
                    Role::Before,
                    date(&range.start)?,
                    date(&range.end)?,
                    true,
                    products,
                )
            });
            let paired = windows(timing, today)
                .and_then(|(baseline, current)| pair(&baseline, &current, date(&current.end)?));
            let (before, after) = paired.map_or((None, None), |(before, after)| {
                let before = date(&before.start)
                    .zip(date(&before.end))
                    .and_then(|(start, end)| self.slice(Role::Before, start, end, true, products));
                let after = date(&after.start)
                    .zip(date(&after.end))
                    .and_then(|(start, end)| self.slice(Role::After, start, end, true, products));
                (before, after)
            });
            return baseline.into_iter().chain(before).chain(after).collect();
        }
        let dates = || {
            self.records
                .iter()
                .filter(|(_, row)| row.lead.has_confirmed_outcome())
                .flat_map(|(_, row)| &row.lead.orders)
                .flat_map(|order| order.financial_event_dates())
                .filter(|date| *date <= last_complete)
        };
        dates()
            .min()
            .zip(dates().max())
            .and_then(|(start, end)| self.slice(Role::Baseline, start, end, false, products))
            .into_iter()
            .collect()
    }

    fn slice(
        &self,
        role: Role,
        start: NaiveDate,
        end: NaiveDate,
        completed: bool,
        products: Option<&BTreeSet<Uuid>>,
    ) -> Option<Slice> {
        if start > end {
            return None;
        }
        let mut orders = Some(0u64);
        let mut revenue = Some(Decimal::ZERO);
        let mut bases = BTreeSet::new();
        let mut coverage = BTreeSet::new();
        let mut ids = HashSet::new();
        let mut received_at = None;
        for (context, row) in &self.records {
            if !row.lead.has_confirmed_outcome() {
                continue;
            }
            for order in &row.lead.orders {
                let Some((count, amount)) = order.passport_outcome(start, end, products) else {
                    continue;
                };
                if !ids.insert(order.id.as_str()) {
                    continue;
                }
                orders = orders.zip(count).map(|(sum, count)| sum + count);
                revenue = revenue.zip(amount).map(|(sum, amount)| sum + amount);
                bases.insert((context.currency.as_str(), context.time_zone.as_str()));
                coverage.insert((context.period_start, context.period_end));
                received_at = received_at.max(Some(row.confirmed_at));
            }
        }
        let (currency, time_zone) = bases.first().copied()?;
        let compatible = bases.len() == 1 && !currency.is_empty() && !time_zone.is_empty();
        let revenue = revenue.filter(|_| compatible);
        let financial = compatible
            .then(|| self.closed_finance((start, end), (currency, time_zone), products, &ids))
            .flatten();
        let profit = financial.map(|(profit, _)| profit);
        let spend = financial.map(|(_, spend)| spend);
        let percentage = |numerator: Option<Decimal>, denominator: Option<Decimal>| {
            guru_domain::evaluation_view::ratio(numerator, denominator)?
                .checked_mul(Decimal::ONE_HUNDRED)?
                .to_f64()
        };
        let average = revenue
            .zip(orders.filter(|count| *count > 0))
            .and_then(|(revenue, count)| revenue.checked_div(Decimal::from(count)));
        let metrics = [
            (Metric::Orders, orders.and_then(|count| count.to_f64())),
            (Metric::Revenue, revenue.and_then(|value| value.to_f64())),
            (Metric::Profit, profit.and_then(|value| value.to_f64())),
            (Metric::Romi, percentage(profit, spend)),
            (Metric::Drr, percentage(spend, revenue)),
            (
                Metric::AverageCheck,
                average.and_then(|value| value.to_f64()),
            ),
        ]
        .into_iter()
        .filter_map(|(metric, value)| Some((metric, value?)))
        .collect::<Vec<_>>();
        if metrics.is_empty() {
            return None;
        }
        Some(Slice {
            role,
            provider: Provider::Business,
            period: Range {
                start: start.to_string(),
                end: end.to_string(),
            },
            complete: completed && compatible && covers(coverage, start, end),
            currency: if compatible {
                currency.to_owned()
            } else {
                String::new()
            },
            received_at: received_at?.to_rfc3339(),
            metrics,
        })
    }

    fn closed_finance(
        &self,
        range: (NaiveDate, NaiveDate),
        basis: (&str, &str),
        products: Option<&BTreeSet<Uuid>>,
        window_orders: &HashSet<&str>,
    ) -> Option<(Decimal, Decimal)> {
        let (start, end) = range;
        let (currency, time_zone) = basis;
        let mut covered = HashSet::new();
        let mut profit = Decimal::ZERO;
        let mut spend = Decimal::ZERO;
        for period in &self.closed {
            let context = &period.context;
            if context.period_start != start
                || context.period_end != end
                || context.currency != currency
                || context.time_zone != time_zone
            {
                continue;
            }
            let orders = || {
                period
                    .records
                    .iter()
                    .filter(|r| r.lead.has_confirmed_outcome())
                    .flat_map(|r| &r.lead.orders)
            };
            if !orders().any(|order| window_orders.contains(order.id.as_str())) {
                continue;
            }
            // The closure includes undated costs and acquisition spend. The
            // whole cohort must belong to this window and its sold-product scope.
            if products.is_some_and(|products| {
                context.product_id.is_none_or(|id| !products.contains(&id))
                    || orders().any(|order| {
                        !order.items_complete
                            || order
                                .items
                                .iter()
                                .any(|item| !products.contains(&item.product_id))
                    })
            }) || orders().any(|order| {
                !(start..=end).contains(&order.date)
                    || order
                        .financial_event_dates()
                        .any(|day| !(start..=end).contains(&day))
            }) {
                return None;
            }
            for order in orders().filter(|order| window_orders.contains(order.id.as_str())) {
                if !covered.insert(order.id.as_str()) {
                    return None;
                }
            }
            profit += period.net_profit?;
            spend += period.spend?;
        }
        (covered == *window_orders && !covered.is_empty()).then_some((profit, spend))
    }
}

fn covers(ranges: BTreeSet<(NaiveDate, NaiveDate)>, start: NaiveDate, end: NaiveDate) -> bool {
    let mut next = start;
    for (from, to) in ranges {
        if from > next {
            return false;
        }
        if to >= end {
            return true;
        }
        if to >= next {
            next = to.succ_opt().unwrap_or(to);
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::DateTime;
    use serde_json::json;

    fn day(n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, n).unwrap()
    }

    fn revision(lead: serde_json::Value) -> (BusinessContext, BusinessRevision) {
        let context: BusinessContext = serde_json::from_value(json!({
            "target": {"campaign_id": Uuid::from_u128(10), "report_id": Uuid::from_u128(11), "placement": "yandex_search", "page_key": "product:entry"},
            "account_id":"synthetic", "campaign":"QA", "external_campaign_id":"1", "page_url":"https://example.test/entry",
            "period_start":day(1), "period_end":day(7), "product_id":Uuid::from_u128(1),
            "currency":"RUB", "time_zone":"Europe/Moscow", "vat":"included", "coverage":"search", "attribution":"last"
        })).unwrap();
        let row = BusinessRevision {
            target: context.target.clone(),
            version: 1,
            lead: serde_json::from_value(lead).unwrap(),
            confirmed_at: DateTime::from_timestamp(0, 0).unwrap(),
        };
        (context, row)
    }

    fn value(slice: &Slice, metric: Metric) -> Option<f64> {
        slice
            .metrics
            .iter()
            .find(|(key, _)| *key == metric)
            .map(|(_, value)| *value)
    }

    #[test]
    fn dates_and_sold_positions_control_facts_across_overlapping_report_origins() {
        let goat = Uuid::from_u128(1);
        let hat = Uuid::from_u128(2);
        let mixed = revision(json!({
            "source":"workshop", "lead_id":"mixed", "date":day(2), "qualification":"qualified",
            "orders":[{"id":"mixed-order", "date":day(2), "status":"confirmed", "costs":{}, "items_complete":true,
              "items":[{"id":"g", "product_id":goat, "quantity":"1", "amount":"600"},{"id":"h", "product_id":hat, "quantity":"1", "amount":"400"}],
              "payments":[{"id":"paid", "date":day(3), "amount":"1000", "refunds":[]}]}]
        }));
        let mut duplicate = mixed.clone();
        duplicate.0.target.report_id = Uuid::from_u128(12);
        let refund = revision(json!({
            "source":"workshop", "lead_id":"refund", "date":day(2), "qualification":"qualified",
            "orders":[{"id":"refund-order", "date":day(2), "status":"confirmed", "costs":{}, "items_complete":true,
              "items":[{"id":"g2", "product_id":goat, "quantity":"1"}],
              "payments":[{"id":"paid2", "date":day(3), "amount":"800", "refunds":[{"id":"credit", "date":day(12), "amount":"300"}]}]}]
        }));
        let mut pending = refund.clone();
        pending.1.lead.qualification = guru_domain::evaluation_business::Qualification::Unverified;
        pending.1.lead.orders[0].id = "unverified-order".into();
        let ledger = Ledger {
            records: vec![pending, mixed, duplicate, refund],
            closed: Vec::new(),
        };
        let scope = |products| {
            ledger
                .slice(Role::Before, day(1), day(7), true, products)
                .unwrap()
        };
        let company = scope(None);
        assert_eq!(value(&company, Metric::Orders), Some(2.0));
        assert_eq!(value(&company, Metric::Revenue), Some(1800.0));
        assert_eq!(value(&company, Metric::AverageCheck), Some(900.0));
        assert_eq!(value(&company, Metric::Profit), None);
        assert!(company.complete);
        let goats = BTreeSet::from([goat]);
        let hats = BTreeSet::from([hat]);
        let category = BTreeSet::from([goat, hat]);
        assert_eq!(value(&scope(Some(&goats)), Metric::Revenue), Some(1400.0));
        assert_eq!(value(&scope(Some(&hats)), Metric::Revenue), Some(400.0));
        assert_eq!(value(&scope(Some(&hats)), Metric::Orders), Some(1.0));
        assert_eq!(value(&scope(Some(&category)), Metric::Orders), Some(2.0));
        let adjacent = ledger
            .slice(Role::After, day(8), day(14), true, Some(&goats))
            .unwrap();
        assert_eq!(value(&adjacent, Metric::Revenue), Some(-300.0));
        assert_eq!(value(&adjacent, Metric::Orders), Some(0.0));
        assert_eq!(value(&adjacent, Metric::AverageCheck), None);
        assert!(!adjacent.complete);
    }

    #[test]
    fn profit_and_ratios_require_a_matching_verified_closure() {
        let goat = Uuid::from_u128(1);
        let (context, row) = revision(json!({
            "source":"workshop", "lead_id":"closed", "date":day(2), "qualification":"qualified",
            "orders":[{"id":"order", "date":day(2), "status":"confirmed", "costs":{}, "items_complete":true,
              "items":[{"id":"g", "product_id":goat, "quantity":"1"}],
              "payments":[{"id":"paid", "date":day(3), "amount":"1000", "refunds":[]}]}]
        }));
        let period = BusinessPeriod {
            context: context.clone(),
            records: vec![row.clone()],
            spend: Some(200.into()),
            net_profit: Some(400.into()),
            metrics: Default::default(),
            clicks: None,
            economics: None,
            accepts_new: true,
            scope_sales: None,
            sold_products: Default::default(),
            profit_basis: Some("closed".into()),
            period_costs: Some(50.into()),
        };
        let ledger = Ledger {
            records: vec![(context, row)],
            closed: vec![period],
        };
        let in_scope = BTreeSet::from([goat]);
        let exact = ledger
            .slice(Role::Before, day(1), day(7), true, Some(&in_scope))
            .unwrap();
        assert_eq!(value(&exact, Metric::Profit), Some(400.0));
        assert_eq!(value(&exact, Metric::Romi), Some(200.0));
        assert_eq!(value(&exact, Metric::Drr), Some(20.0));
        let expanded = ledger
            .slice(Role::Before, day(1), day(14), true, None)
            .unwrap();
        assert_eq!(value(&expanded, Metric::Revenue), Some(1000.0));
        assert_eq!(value(&expanded, Metric::Profit), None);
        assert_eq!(value(&expanded, Metric::Romi), None);
    }

    #[sqlx::test(migrator = "guru_db::MIGRATOR")]
    async fn passport_reads_latest_confirmed_ledger_facts_without_connected_sources(
        pool: sqlx::PgPool,
    ) {
        use crate::routes::passport_metrics::{PassportScope, get_passport_metrics};
        use axum::extract::{Path, State};
        use chrono::{Days, Utc};
        use guru_db::evaluation_business::{self as db, Write};
        use guru_db::passport_periods;
        use guru_domain::passport_metrics::control_day;

        let member = guru_db::users::create_with_personal_org(
            &pool,
            "ledger-passport@example.test",
            "Synthetic Ledger",
            "unused",
        )
        .await
        .unwrap();
        let org: Uuid =
            sqlx::query_scalar("select organization_id from memberships where user_id = $1")
                .bind(member.id)
                .fetch_one(&pool)
                .await
                .unwrap();
        let project = guru_db::projects::create(&pool, org, member.id, "Synthetic ledger passport")
            .await
            .unwrap()
            .id;
        let category = Uuid::new_v4();
        let entry = Uuid::new_v4();
        let sold = Uuid::new_v4();
        sqlx::query("insert into categories (id, project_id, name) values ($1, $2, 'Category')")
            .bind(category)
            .bind(project)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("insert into products (id, project_id, name) values ($1, $3, 'Entry'), ($2, $3, 'Sold')")
            .bind(entry).bind(sold).bind(project).execute(&pool).await.unwrap();
        sqlx::query("insert into product_categories (product_id, category_id, is_primary) values ($1, $3, true), ($2, $3, true)")
            .bind(entry).bind(sold).bind(category).execute(&pool).await.unwrap();
        let date = |days| {
            control_day(Utc::now())
                .checked_sub_days(Days::new(days))
                .unwrap()
        };
        let start = date(22);
        let end = date(16);
        let change = date(15);
        let after = date(14);
        for scope in [
            "company".to_owned(),
            entry.to_string(),
            sold.to_string(),
            format!("category:{category}"),
        ] {
            passport_periods::save(
                &pool,
                project,
                &passport_periods::Row {
                    scope,
                    change: change.to_string(),
                    duration: "7".into(),
                    custom: "7".into(),
                    from_date: start.to_string(),
                    after_date: after.to_string(),
                },
            )
            .await
            .unwrap();
        }
        let context = json!({
            "target": {"campaign_id": Uuid::new_v4(), "report_id": Uuid::new_v4(), "placement":"yandex_search", "page_key":format!("product:{entry}")},
            "campaign":"QA", "external_campaign_id":"42", "account_id":"synthetic", "product_id":entry, "page_url":"https://example.test/entry",
            "period_start":start, "period_end":end, "currency":"RUB", "time_zone":"Europe/Moscow", "attribution":"last", "vat":"included", "coverage":"search"
        });
        let lead = json!({
            "source":"workshop", "lead_id":"confirmed", "date":date(21), "qualification":"qualified",
            "orders":[{"id":"paid", "date":date(21), "status":"confirmed", "costs":{}, "items_complete":true,
              "items":[{"id":"sold", "product_id":sold, "quantity":"1"}],
              "payments":[{"id":"receipt", "date":date(20), "amount":"1000", "refunds":[{"id":"refund", "date":date(12), "amount":"300"}]}]}]
        });
        let mut first = lead.clone();
        first["orders"][0]["payments"][0]["refunds"] = json!([]);
        let mut pending = lead.clone();
        pending["lead_id"] = json!("pending");
        pending["qualification"] = json!("unverified");
        pending["orders"][0]["id"] = json!("pending-order");
        pending["orders"][0]["payments"][0]["id"] = json!("pending-receipt");
        pending["orders"][0]["payments"][0]["refunds"][0]["id"] = json!("pending-refund");
        let mut revised_context = context.clone();
        revised_context["target"]["report_id"] = json!(Uuid::new_v4());
        let mut tx = db::lock(&pool, member.id, project).await.unwrap().unwrap();
        for (lead_id, version, context, lead) in [
            ("confirmed", 1, context.clone(), first),
            ("confirmed", 2, revised_context, lead),
            ("pending", 1, context, pending),
        ] {
            db::append(
                &mut tx,
                member.id,
                project,
                Write {
                    source: "workshop",
                    lead_id,
                    version,
                    context,
                    lead,
                },
            )
            .await
            .unwrap();
        }
        tx.commit().await.unwrap();
        let state = AppState {
            pool,
            config: crate::HttpConfig {
                allow_signup: false,
                cookie_secure: false,
                cors_origins: Vec::new(),
            },
            integrations: Default::default(),
        };
        let user = CurrentUser {
            id: member.id,
            email: member.email,
            name: member.name,
            role: member.role,
        };
        let metrics = get_passport_metrics(State(state), user, Path(project))
            .await
            .unwrap()
            .0;
        let read = |scope: &PassportScope, metric, after| {
            let row = scope.rows.iter().find(|row| row.metric == metric).unwrap();
            (if after { &row.right } else { &row.left })
                .as_ref()
                .map(|fact| (fact.value, fact.provider))
        };
        let expected = |value| Some((value, Provider::Business));
        let scope = |key: &str| {
            metrics
                .scopes
                .iter()
                .find(|scope| scope.scope == key)
                .unwrap()
        };
        for scope in [
            &metrics.company,
            scope(&sold.to_string()),
            scope(&format!("category:{category}")),
        ] {
            assert_eq!(read(scope, Metric::Orders, false), expected(1.0));
            assert_eq!(read(scope, Metric::Revenue, false), expected(1000.0));
            assert_eq!(read(scope, Metric::AverageCheck, false), expected(1000.0));
            assert_eq!(read(scope, Metric::Revenue, true), expected(-300.0));
            assert_eq!(read(scope, Metric::Profit, false), None);
            assert_eq!(read(scope, Metric::Leads, false), None);
        }
        assert_eq!(read(scope(&entry.to_string()), Metric::Orders, false), None);
        assert_eq!(
            read(scope(&entry.to_string()), Metric::Revenue, false),
            None
        );
    }
}
