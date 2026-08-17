//! Positive and negative conformance cases.

use bounded_observability::{QueuePort, SinkPort};

pub(crate) fn positive_envelope_variants(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    for kind in [
        bounded_observability_core::model::EnvelopeKind::Metric,
        bounded_observability_core::model::EnvelopeKind::Event,
        bounded_observability_core::model::EnvelopeKind::Log,
        bounded_observability_core::model::EnvelopeKind::Span,
    ] {
        let envelope =
            crate::fixture::admitted(kind, bounded_observability_core::policy::SamplingRule::All)?;
        if envelope.kind() != kind {
            return Err(crate::ConformanceError::UnexpectedOutcome);
        }
        increment_positive(report)?;
    }
    Ok(())
}

pub(crate) fn positive_adapters_and_delivery(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let metric = crate::admitted_metric_fixture()?;
    let mut sink =
        bounded_observability::InMemorySink::new(crate::SINK_CAPACITY, crate::BYTE_CAPACITY)
            .map_err(|_| crate::ConformanceError::Sink)?;
    sink.emit(&metric)
        .map_err(|_| crate::ConformanceError::Sink)?;
    if sink.envelopes() != [metric.clone()] {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    increment_positive(report)?;

    let mut queue =
        bounded_observability::InMemoryQueue::new(crate::QUEUE_CAPACITY, crate::BYTE_CAPACITY)
            .map_err(|_| crate::ConformanceError::Queue)?;
    queue
        .enqueue(metric.clone())
        .map_err(|_| crate::ConformanceError::Queue)?;
    if queue.is_empty() {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    increment_positive(report)?;

    let sample = bounded_observability_openmetrics::project(
        &metric,
        bounded_observability_openmetrics::ProjectionLimits {
            max_labels: crate::MAX_FIELDS,
            max_output_bytes: crate::BYTE_CAPACITY,
        },
    )?;
    if !sample.rendered().contains("requests_total") {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    increment_positive(report)?;

    let batch = bounded_observability_core::export::AdmittedBatch::new(
        vec![metric.clone()],
        crate::BATCH_CAPACITY,
        crate::BATCH_BYTE_CAPACITY,
    )?;
    let observation = bounded_observability_core::export::AdapterObservation {
        exporter_identity: crate::fixture::id(b"exporter")?,
        exported_members: vec![metric.envelope_identity()],
        failed_members: Vec::new(),
        is_terminal: true,
        failure_class: None,
    };
    let outcome = bounded_observability_core::export::classify(
        &batch,
        &observation,
        bounded_observability_core::policy::ObservationClass::MandatoryEvidence,
    )?;
    if outcome.completion != bounded_observability_core::export::CompletionDecision::Continue {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    debug_assert_eq!(sink.envelopes().len(), 1);
    debug_assert!(!queue.is_empty());
    increment_positive(report)
}

pub(crate) fn negative_admission(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    negative_shape(report)?;
    negative_sampling_and_redaction(report)
}

fn negative_shape(report: &mut crate::ConformanceReport) -> Result<(), crate::ConformanceError> {
    let observation = crate::fixture::empty_cardinality()?;
    let context = bounded_observability_core::admit::AdmissionContext {
        cardinality: Some(&observation),
        sampling_entropy: None,
    };

    let mut unknown =
        crate::fixture::draft(bounded_observability_core::model::EnvelopeKind::Metric)?;
    unknown
        .fields
        .push(bounded_observability_core::model::FieldDraft {
            name: String::from("unknown"),
            value: bounded_observability_core::model::FieldValue::Text(String::from("value")),
        });
    expect_admission_error(
        bounded_observability_core::admit::evaluate(
            &crate::fixture::profile(
                bounded_observability_core::model::EnvelopeKind::Metric,
                bounded_observability_core::policy::SamplingRule::All,
            )?,
            &unknown,
            context,
        ),
        bounded_observability_core::admit::AdmissionError::UnknownField,
        report,
    )?;

    let mut wrong_type =
        crate::fixture::draft(bounded_observability_core::model::EnvelopeKind::Metric)?;
    wrong_type.fields[0].value = bounded_observability_core::model::FieldValue::Boolean(true);
    expect_admission_error(
        bounded_observability_core::admit::evaluate(
            &crate::fixture::profile(
                bounded_observability_core::model::EnvelopeKind::Metric,
                bounded_observability_core::policy::SamplingRule::All,
            )?,
            &wrong_type,
            context,
        ),
        bounded_observability_core::admit::AdmissionError::WrongFieldType,
        report,
    )?;

    let mut oversized =
        crate::fixture::draft(bounded_observability_core::model::EnvelopeKind::Metric)?;
    let oversized_bytes = usize::try_from(crate::MAX_FIELD_BYTES)
        .map_err(|_| crate::ConformanceError::UnexpectedOutcome)?
        .checked_add(1)
        .ok_or(crate::ConformanceError::UnexpectedOutcome)?;
    oversized.fields[0].value =
        bounded_observability_core::model::FieldValue::Text("x".repeat(oversized_bytes));
    expect_admission_error(
        bounded_observability_core::admit::evaluate(
            &crate::fixture::profile(
                bounded_observability_core::model::EnvelopeKind::Metric,
                bounded_observability_core::policy::SamplingRule::All,
            )?,
            &oversized,
            context,
        ),
        bounded_observability_core::admit::AdmissionError::FieldOverBound,
        report,
    )?;
    debug_assert!(observation.active_series.is_empty());
    debug_assert!(context.sampling_entropy.is_none());
    Ok(())
}

fn negative_sampling_and_redaction(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let sampled = crate::fixture::outcome(
        bounded_observability_core::model::EnvelopeKind::Metric,
        bounded_observability_core::policy::SamplingRule::Threshold {
            numerator: crate::SAMPLE_NONE_NUMERATOR,
            denominator: crate::SAMPLE_DENOMINATOR,
        },
    )?;
    if !matches!(
        sampled,
        bounded_observability_core::admit::AdmissionOutcome::SampledOut { .. }
    ) {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    increment_negative(report)?;

    let metric = crate::admitted_metric_fixture()?;
    if metric
        .fields()
        .iter()
        .any(|field| matches!(field.value(), bounded_observability_core::model::SafeValue::Text(value) if value == "never-export"))
    {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    debug_assert!(
        metric
            .fields()
            .iter()
            .all(|field| field.name() != "credential")
    );
    debug_assert!(metric.fields().iter().all(|field| {
        !matches!(field.value(), bounded_observability_core::model::SafeValue::Text(value) if value == "never-export")
    }));
    increment_negative(report)
}

pub(crate) fn negative_capacity_and_delivery(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    negative_queue_and_projection(report)?;
    negative_delivery_and_receipt(report)
}

fn negative_queue_and_projection(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let metric = crate::admitted_metric_fixture()?;
    let queue_limits = bounded_observability_core::buffer::QueueLimits {
        max_events: crate::QUEUE_CAPACITY,
        max_bytes: crate::BYTE_CAPACITY,
        max_batches: crate::MAX_BATCHES,
        max_batch_events: crate::QUEUE_CAPACITY,
        max_batch_bytes: crate::BYTE_CAPACITY,
        max_age_ticks: crate::MAX_AGE_TICKS,
    };
    let full_queue = bounded_observability_core::buffer::QueueObservation {
        queued_events: crate::QUEUE_CAPACITY,
        queued_bytes: metric.estimated_bytes(),
        queued_batches: crate::MAX_BATCHES,
        current_batch_events: crate::QUEUE_CAPACITY,
        current_batch_bytes: metric.estimated_bytes(),
        oldest_age_ticks: 0,
    };
    let dropped = bounded_observability_core::buffer::plan_enqueue(
        &metric,
        bounded_observability_core::policy::ObservationClass::BestEffortTelemetry,
        bounded_observability_core::buffer::OverflowAction::Drop,
        full_queue,
        queue_limits,
    )
    .map_err(|_| crate::ConformanceError::Queue)?;
    if dropped != bounded_observability_core::buffer::QueueDecision::Dropped {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    increment_negative(report)?;

    let blocking = bounded_observability_core::buffer::plan_enqueue(
        &metric,
        bounded_observability_core::policy::ObservationClass::MandatoryEvidence,
        bounded_observability_core::buffer::OverflowAction::Drop,
        full_queue,
        queue_limits,
    )
    .map_err(|_| crate::ConformanceError::Queue)?;
    if blocking != bounded_observability_core::buffer::QueueDecision::BlockingFailure {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    increment_negative(report)?;

    let event = crate::fixture::admitted(
        bounded_observability_core::model::EnvelopeKind::Event,
        bounded_observability_core::policy::SamplingRule::All,
    )?;
    if bounded_observability_openmetrics::project(
        &event,
        bounded_observability_openmetrics::ProjectionLimits {
            max_labels: crate::MAX_FIELDS,
            max_output_bytes: crate::BYTE_CAPACITY,
        },
    ) != Err(bounded_observability_openmetrics::ProjectionError::WrongEnvelopeKind)
    {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    increment_negative(report)?;
    debug_assert_eq!(
        dropped,
        bounded_observability_core::buffer::QueueDecision::Dropped
    );
    debug_assert_eq!(
        blocking,
        bounded_observability_core::buffer::QueueDecision::BlockingFailure
    );
    Ok(())
}

fn negative_delivery_and_receipt(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let metric = crate::admitted_metric_fixture()?;
    let batch = bounded_observability_core::export::AdmittedBatch::new(
        vec![metric.clone()],
        crate::BATCH_CAPACITY,
        crate::BATCH_BYTE_CAPACITY,
    )?;
    let failed = bounded_observability_core::export::AdapterObservation {
        exporter_identity: crate::fixture::id(b"exporter")?,
        exported_members: Vec::new(),
        failed_members: vec![metric.envelope_identity()],
        is_terminal: true,
        failure_class: Some(bounded_observability_core::export::ExporterFailureClass::Unavailable),
    };
    let failed_outcome = bounded_observability_core::export::classify(
        &batch,
        &failed,
        bounded_observability_core::policy::ObservationClass::MandatoryEvidence,
    )?;
    if failed_outcome.completion
        != bounded_observability_core::export::CompletionDecision::BlockingFailure
    {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    increment_negative(report)?;

    let unknown = bounded_observability_core::export::AdapterObservation {
        exporter_identity: crate::fixture::id(b"exporter")?,
        exported_members: Vec::new(),
        failed_members: Vec::new(),
        is_terminal: false,
        failure_class: Some(
            bounded_observability_core::export::ExporterFailureClass::TransportUnknown,
        ),
    };
    let unknown_outcome = bounded_observability_core::export::classify(
        &batch,
        &unknown,
        bounded_observability_core::policy::ObservationClass::BestEffortTelemetry,
    )?;
    if unknown_outcome.receipt.unknown_count != 1 {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    increment_negative(report)?;

    let overclaim = bounded_observability_core::evidence::ReceiptDraft {
        claims: vec![bounded_observability_core::evidence::ReceiptClaim::BehavioralCorrectness],
        has_raw_payload: false,
        has_secret: false,
    };
    if bounded_observability_core::evidence::validate_draft(&overclaim)
        != Err(bounded_observability_core::evidence::ReceiptError::Overclaim)
    {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    debug_assert_eq!(
        failed_outcome.completion,
        bounded_observability_core::export::CompletionDecision::BlockingFailure
    );
    debug_assert_eq!(unknown_outcome.receipt.unknown_count, 1);
    increment_negative(report)
}

pub(crate) fn expect_admission_error(
    result: Result<
        bounded_observability_core::admit::AdmissionOutcome,
        bounded_observability_core::admit::AdmissionError,
    >,
    expected: bounded_observability_core::admit::AdmissionError,
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    match result {
        Err(actual) if actual == expected => increment_negative(report),
        Ok(_unexpected) => Err(crate::ConformanceError::UnexpectedOutcome),
        Err(_unexpected) => Err(crate::ConformanceError::UnexpectedOutcome),
    }
}

fn increment_positive(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    report.positive_cases = report
        .positive_cases
        .checked_add(1)
        .ok_or(crate::ConformanceError::CountOverflow)?;
    Ok(())
}

fn increment_negative(
    report: &mut crate::ConformanceReport,
) -> Result<(), crate::ConformanceError> {
    report.negative_cases = report
        .negative_cases
        .checked_add(1)
        .ok_or(crate::ConformanceError::CountOverflow)?;
    Ok(())
}
