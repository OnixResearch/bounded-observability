//! Additional fail-closed conformance edges.

pub(crate) fn run(report: &mut crate::ConformanceReport) -> Result<(), crate::ConformanceError> {
    let starting_cases = report.negative_cases;
    rejects_unknown_version(report)?;
    rejects_variant_mismatch(report)?;
    rejects_missing_entropy(report)?;
    rejects_cardinality_limit(report)?;
    rejects_forbidden_field(report)?;
    rejects_duplicate_field(report)?;
    rejects_full_sink(report)?;
    preserves_partial_delivery(report)?;
    let added_cases = report
        .negative_cases
        .checked_sub(starting_cases)
        .ok_or(crate::ConformanceError::CountOverflow)?;
    debug_assert!(report.negative_cases >= starting_cases);
    debug_assert_eq!(added_cases, crate::EDGE_NEGATIVE_CASES);
    Ok(())
}

fn rejects_unknown_version(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let mut draft = crate::fixture::draft(bounded_observability_core::model::EnvelopeKind::Metric)?;
    draft.schema_version = crate::UNSUPPORTED_SCHEMA_VERSION;
    let observation = crate::fixture::empty_cardinality()?;
    debug_assert_eq!(draft.schema_version, crate::UNSUPPORTED_SCHEMA_VERSION);
    debug_assert!(observation.active_series.is_empty());
    crate::cases::expect_admission_error(
        bounded_observability_core::admit::evaluate(
            &crate::fixture::profile(
                bounded_observability_core::model::EnvelopeKind::Metric,
                bounded_observability_core::policy::SamplingRule::All,
            )?,
            &draft,
            bounded_observability_core::admit::AdmissionContext {
                cardinality: Some(&observation),
                sampling_entropy: None,
            },
        ),
        bounded_observability_core::admit::AdmissionError::UnsupportedVersion,
        report,
    )
}

fn rejects_variant_mismatch(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let draft = crate::fixture::draft(bounded_observability_core::model::EnvelopeKind::Event)?;
    let observation = crate::fixture::empty_cardinality()?;
    crate::cases::expect_admission_error(
        bounded_observability_core::admit::evaluate(
            &crate::fixture::profile(
                bounded_observability_core::model::EnvelopeKind::Metric,
                bounded_observability_core::policy::SamplingRule::All,
            )?,
            &draft,
            bounded_observability_core::admit::AdmissionContext {
                cardinality: Some(&observation),
                sampling_entropy: None,
            },
        ),
        bounded_observability_core::admit::AdmissionError::VariantMismatch,
        report,
    )
}

fn rejects_missing_entropy(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let draft = crate::fixture::draft(bounded_observability_core::model::EnvelopeKind::Metric)?;
    let observation = crate::fixture::empty_cardinality()?;
    debug_assert_eq!(
        draft.body.kind(),
        bounded_observability_core::model::EnvelopeKind::Metric
    );
    debug_assert!(observation.active_series.is_empty());
    crate::cases::expect_admission_error(
        bounded_observability_core::admit::evaluate(
            &crate::fixture::profile(
                bounded_observability_core::model::EnvelopeKind::Metric,
                bounded_observability_core::policy::SamplingRule::Threshold {
                    numerator: crate::SAMPLE_NONE_NUMERATOR,
                    denominator: crate::SAMPLE_DENOMINATOR,
                },
            )?,
            &draft,
            bounded_observability_core::admit::AdmissionContext {
                cardinality: Some(&observation),
                sampling_entropy: None,
            },
        ),
        bounded_observability_core::admit::AdmissionError::Sampling(
            bounded_observability_core::select::SamplingError::MissingEntropy,
        ),
        report,
    )
}

fn rejects_cardinality_limit(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let mut profile = crate::fixture::profile(
        bounded_observability_core::model::EnvelopeKind::Metric,
        bounded_observability_core::policy::SamplingRule::All,
    )?;
    profile.limits.max_active_series = 1;
    let observation = bounded_observability_core::series::CardinalityObservation {
        inventory_identity: crate::fixture::id(b"full-inventory")?,
        window_identity: crate::fixture::id(b"window")?,
        active_series: vec![crate::fixture::id(b"other-series")?],
    };
    debug_assert_eq!(profile.limits.max_active_series, 1);
    debug_assert_eq!(observation.active_series.len(), 1);
    crate::cases::expect_admission_error(
        bounded_observability_core::admit::evaluate(
            &profile,
            &crate::fixture::draft(bounded_observability_core::model::EnvelopeKind::Metric)?,
            bounded_observability_core::admit::AdmissionContext {
                cardinality: Some(&observation),
                sampling_entropy: None,
            },
        ),
        bounded_observability_core::admit::AdmissionError::CardinalityDenied,
        report,
    )
}

fn rejects_forbidden_field(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let mut profile = crate::fixture::profile(
        bounded_observability_core::model::EnvelopeKind::Metric,
        bounded_observability_core::policy::SamplingRule::All,
    )?;
    profile
        .field_rules
        .push(bounded_observability_core::policy::FieldRule {
            name: String::from("forbidden"),
            value_type: bounded_observability_core::policy::FieldType::Text,
            sensitivity: bounded_observability_core::policy::Sensitivity::Forbidden,
            projection: bounded_observability_core::policy::Projection::Deny,
            max_bytes: crate::MAX_FIELD_BYTES,
            cardinality_role: bounded_observability_core::policy::CardinalityRole::Metadata,
        });
    let mut draft = crate::fixture::draft(bounded_observability_core::model::EnvelopeKind::Metric)?;
    draft
        .fields
        .push(bounded_observability_core::model::FieldDraft {
            name: String::from("forbidden"),
            value: bounded_observability_core::model::FieldValue::Text(String::from("denied")),
        });
    debug_assert!(profile.field_rules.iter().any(|rule| {
        rule.sensitivity == bounded_observability_core::policy::Sensitivity::Forbidden
    }));
    debug_assert!(draft.fields.iter().any(|field| field.name == "forbidden"));
    let observation = crate::fixture::empty_cardinality()?;
    crate::cases::expect_admission_error(
        bounded_observability_core::admit::evaluate(
            &profile,
            &draft,
            bounded_observability_core::admit::AdmissionContext {
                cardinality: Some(&observation),
                sampling_entropy: None,
            },
        ),
        bounded_observability_core::admit::AdmissionError::ForbiddenField,
        report,
    )
}

fn rejects_duplicate_field(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let mut draft = crate::fixture::draft(bounded_observability_core::model::EnvelopeKind::Metric)?;
    let original_count = draft.fields.len();
    let duplicate = draft
        .fields
        .first()
        .cloned()
        .ok_or(crate::ConformanceError::UnexpectedOutcome)?;
    draft.fields.push(duplicate);
    debug_assert_eq!(draft.fields.len(), original_count.saturating_add(1));
    debug_assert_eq!(
        draft.fields.first().map(|field| field.name.as_str()),
        Some("service")
    );
    let observation = crate::fixture::empty_cardinality()?;
    crate::cases::expect_admission_error(
        bounded_observability_core::admit::evaluate(
            &crate::fixture::profile(
                bounded_observability_core::model::EnvelopeKind::Metric,
                bounded_observability_core::policy::SamplingRule::All,
            )?,
            &draft,
            bounded_observability_core::admit::AdmissionContext {
                cardinality: Some(&observation),
                sampling_entropy: None,
            },
        ),
        bounded_observability_core::admit::AdmissionError::DuplicateField,
        report,
    )
}

fn rejects_full_sink(report: &mut crate::ConformanceReport) -> Result<(), crate::ConformanceError> {
    let metric = crate::admitted_metric_fixture()?;
    let mut sink = bounded_observability::InMemorySink::new(1, crate::BYTE_CAPACITY)
        .map_err(|_| crate::ConformanceError::Sink)?;
    bounded_observability::SinkPort::emit(&mut sink, &metric)
        .map_err(|_| crate::ConformanceError::Sink)?;
    if bounded_observability::SinkPort::emit(&mut sink, &metric)
        != Err(bounded_observability::SinkError::Full)
    {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    record(report)
}

fn preserves_partial_delivery(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let first = crate::admitted_metric_fixture()?;
    let mut second_draft =
        crate::fixture::draft(bounded_observability_core::model::EnvelopeKind::Metric)?;
    second_draft.operation_identity = crate::fixture::id(b"second-operation")?;
    let observation = crate::fixture::empty_cardinality()?;
    let second = match bounded_observability_core::admit::evaluate(
        &crate::fixture::profile(
            bounded_observability_core::model::EnvelopeKind::Metric,
            bounded_observability_core::policy::SamplingRule::All,
        )?,
        &second_draft,
        bounded_observability_core::admit::AdmissionContext {
            cardinality: Some(&observation),
            sampling_entropy: None,
        },
    )? {
        bounded_observability_core::admit::AdmissionOutcome::Admitted { envelope, .. }
        | bounded_observability_core::admit::AdmissionOutcome::Coalesced { envelope, .. } => {
            envelope
        }
        bounded_observability_core::admit::AdmissionOutcome::SampledOut { .. } => {
            return Err(crate::ConformanceError::UnexpectedOutcome);
        }
    };
    let batch = bounded_observability_core::export::AdmittedBatch::new(
        vec![first.clone(), second],
        crate::BATCH_CAPACITY,
        crate::BATCH_BYTE_CAPACITY,
    )?;
    let outcome = bounded_observability_core::export::classify(
        &batch,
        &bounded_observability_core::export::AdapterObservation {
            exporter_identity: crate::fixture::id(b"partial-exporter")?,
            exported_members: vec![first.envelope_identity()],
            failed_members: Vec::new(),
            is_terminal: true,
            failure_class: None,
        },
        bounded_observability_core::policy::ObservationClass::BestEffortTelemetry,
    )?;
    if outcome.receipt.delivered_count != 1 {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    if outcome.receipt.unknown_count != 1 {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    debug_assert_eq!(outcome.receipt.delivered_count, 1);
    debug_assert_eq!(outcome.receipt.unknown_count, 1);
    record(report)
}

fn record(report: &mut crate::ConformanceReport) -> Result<(), crate::ConformanceError> {
    report.negative_cases = report
        .negative_cases
        .checked_add(1)
        .ok_or(crate::ConformanceError::CountOverflow)?;
    Ok(())
}
