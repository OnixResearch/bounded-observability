//! Reusable positive and negative conformance cases.

#![forbid(unsafe_code)]

mod cases;
mod edge;
mod fixture;
mod policy {
    pub(crate) mod matrix;
}

pub(crate) const MAX_NAME_BYTES: u32 = 64;
pub(crate) const MAX_FIELDS: u32 = 8;
pub(crate) const MAX_FIELD_BYTES: u32 = 64;
pub(crate) const MAX_ENVELOPE_BYTES: u64 = 1_024;
pub(crate) const MAX_ACTIVE_SERIES: u32 = 4;
pub(crate) const MAX_INVENTORY_ENTRIES: u32 = 8;
pub(crate) const METRIC_VALUE: u64 = 9;
pub(crate) const OBSERVED_TICK: u64 = 100;
pub(crate) const SAMPLE_NONE_NUMERATOR: u32 = 0;
pub(crate) const SAMPLE_DENOMINATOR: u32 = 2;
pub(crate) const SINK_CAPACITY: u32 = 1;
pub(crate) const QUEUE_CAPACITY: u32 = 1;
pub(crate) const BATCH_CAPACITY: u32 = 4;
pub(crate) const BYTE_CAPACITY: u64 = 4_096;
pub(crate) const BATCH_BYTE_CAPACITY: u64 = 2_048;
pub(crate) const MAX_BATCHES: u32 = 1;
pub(crate) const MAX_AGE_TICKS: u64 = 10;
pub(crate) const EXPECTED_POSITIVE_CASES: u32 = 8;
pub(crate) const EDGE_NEGATIVE_CASES: u32 = 8;
pub(crate) const UNSUPPORTED_SCHEMA_VERSION: u16 = 2;
pub(crate) const EXPECTED_NEGATIVE_CASES: u32 = 19;

/// Conformance execution failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConformanceError {
    /// `bounded_observability_identity::Identity` fixture construction failed.
    Identity(bounded_observability_identity::IdentityError),
    /// Admission fixture failed unexpectedly.
    Admission(bounded_observability_core::admit::AdmissionError),
    /// Delivery fixture failed unexpectedly.
    Delivery(bounded_observability_core::export::DeliveryError),
    /// Queue fixture failed unexpectedly.
    Queue,
    /// Sink fixture failed unexpectedly.
    Sink,
    /// `OpenMetrics` fixture failed unexpectedly.
    OpenMetrics(bounded_observability_openmetrics::ProjectionError),
    /// Expected outcome did not occur.
    UnexpectedOutcome,
    /// Case counter overflowed.
    CountOverflow,
}

impl From<bounded_observability_identity::IdentityError> for ConformanceError {
    fn from(error: bounded_observability_identity::IdentityError) -> Self {
        Self::Identity(error)
    }
}

impl From<bounded_observability_core::admit::AdmissionError> for ConformanceError {
    fn from(error: bounded_observability_core::admit::AdmissionError) -> Self {
        Self::Admission(error)
    }
}

impl From<bounded_observability_core::export::DeliveryError> for ConformanceError {
    fn from(error: bounded_observability_core::export::DeliveryError) -> Self {
        Self::Delivery(error)
    }
}

impl From<bounded_observability_openmetrics::ProjectionError> for ConformanceError {
    fn from(error: bounded_observability_openmetrics::ProjectionError) -> Self {
        Self::OpenMetrics(error)
    }
}

/// Bounded conformance report.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConformanceReport {
    /// Passing positive cases.
    pub positive_cases: u32,
    /// Passing negative cases.
    pub negative_cases: u32,
}

/// Retention-policy conformance counts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RetentionConformanceReport {
    /// Passing positive and boundary cases.
    pub positive_cases: u32,
    /// Passing negative cases.
    pub negative_cases: u32,
}

/// Runs the retention-policy conformance matrix.
///
/// # Errors
///
/// Returns [`ConformanceError`] on the first unexpected result.
pub fn run_retention_conformance() -> Result<RetentionConformanceReport, ConformanceError> {
    crate::policy::matrix::run()
}

/// Builds one admitted metric fixture for downstream adapter tests.
///
/// # Errors
///
/// Returns [`ConformanceError`] when fixture identities or admission fail.
pub fn admitted_metric_fixture()
-> Result<bounded_observability_core::model::SafeEnvelope, ConformanceError> {
    crate::fixture::admitted(
        bounded_observability_core::model::EnvelopeKind::Metric,
        bounded_observability_core::policy::SamplingRule::All,
    )
}

/// Runs reusable positive and negative conformance cases.
///
/// # Errors
///
/// Returns [`ConformanceError`] on the first unexpected case outcome.
pub fn run_conformance() -> Result<ConformanceReport, ConformanceError> {
    let mut report = ConformanceReport {
        positive_cases: 0,
        negative_cases: 0,
    };
    crate::cases::positive_envelope_variants(&mut report)?;
    crate::cases::positive_adapters_and_delivery(&mut report)?;
    crate::cases::negative_admission(&mut report)?;
    crate::cases::negative_capacity_and_delivery(&mut report)?;
    crate::edge::run(&mut report)?;
    if report.positive_cases != EXPECTED_POSITIVE_CASES {
        return Err(ConformanceError::UnexpectedOutcome);
    }
    if report.negative_cases != EXPECTED_NEGATIVE_CASES {
        return Err(ConformanceError::UnexpectedOutcome);
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    #[test]
    fn positive_conformance_cases_pass() -> Result<(), super::ConformanceError> {
        let report = super::run_conformance()?;
        assert_eq!(report.positive_cases, super::EXPECTED_POSITIVE_CASES);
        Ok(())
    }

    #[test]
    fn negative_conformance_cases_pass() -> Result<(), super::ConformanceError> {
        let report = super::run_conformance()?;
        assert_eq!(report.negative_cases, super::EXPECTED_NEGATIVE_CASES);
        Ok(())
    }

    #[test]
    fn retention_positive_cases_pass() -> Result<(), super::ConformanceError> {
        let report = super::run_retention_conformance()?;
        assert_eq!(report.positive_cases, super::policy::matrix::POSITIVE_CASES);
        Ok(())
    }

    #[test]
    fn retention_negative_cases_pass() -> Result<(), super::ConformanceError> {
        let report = super::run_retention_conformance()?;
        assert_eq!(report.negative_cases, super::policy::matrix::NEGATIVE_CASES);
        Ok(())
    }
}
