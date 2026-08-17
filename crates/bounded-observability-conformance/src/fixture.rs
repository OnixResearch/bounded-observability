//! Deterministic conformance fixtures.

pub(crate) fn admitted(
    kind: bounded_observability_core::model::EnvelopeKind,
    sampling: bounded_observability_core::policy::SamplingRule,
) -> Result<bounded_observability_core::model::SafeEnvelope, crate::ConformanceError> {
    match outcome(kind, sampling)? {
        bounded_observability_core::admit::AdmissionOutcome::Admitted { envelope, .. }
        | bounded_observability_core::admit::AdmissionOutcome::Coalesced { envelope, .. } => {
            Ok(envelope)
        }
        bounded_observability_core::admit::AdmissionOutcome::SampledOut { .. } => {
            Err(crate::ConformanceError::UnexpectedOutcome)
        }
    }
}

pub(crate) fn outcome(
    kind: bounded_observability_core::model::EnvelopeKind,
    sampling: bounded_observability_core::policy::SamplingRule,
) -> Result<bounded_observability_core::admit::AdmissionOutcome, crate::ConformanceError> {
    let observation = empty_cardinality()?;
    let entropy = if matches!(
        sampling,
        bounded_observability_core::policy::SamplingRule::Threshold { .. }
    ) {
        Some(bounded_observability_core::select::SamplingEntropy {
            seed_identity: id(b"seed")?,
            entropy_identity: id(b"entropy")?,
        })
    } else {
        None
    };
    debug_assert!(observation.active_series.is_empty());
    debug_assert_eq!(
        entropy.is_some(),
        matches!(
            sampling,
            bounded_observability_core::policy::SamplingRule::Threshold { .. }
        )
    );
    Ok(bounded_observability_core::admit::evaluate(
        &profile(kind, sampling)?,
        &draft(kind)?,
        bounded_observability_core::admit::AdmissionContext {
            cardinality: Some(&observation),
            sampling_entropy: entropy,
        },
    )?)
}

pub(crate) fn profile(
    kind: bounded_observability_core::model::EnvelopeKind,
    sampling: bounded_observability_core::policy::SamplingRule,
) -> Result<
    bounded_observability_core::policy::Profile,
    bounded_observability_identity::IdentityError,
> {
    Ok(bounded_observability_core::policy::Profile {
        schema_version: bounded_observability_core::policy::PROFILE_SCHEMA_VERSION,
        profile_identity: id(kind.as_str().as_bytes())?,
        envelope_kind: kind,
        field_rules: field_rules(),
        limits: bounded_observability_core::policy::ProfileLimits {
            max_name_bytes: crate::MAX_NAME_BYTES,
            max_fields: crate::MAX_FIELDS,
            max_envelope_bytes: crate::MAX_ENVELOPE_BYTES,
            max_active_series: crate::MAX_ACTIVE_SERIES,
            max_inventory_entries: crate::MAX_INVENTORY_ENTRIES,
        },
        sampling,
        series_overflow: bounded_observability_core::policy::SeriesOverflow::Deny,
        observation_class:
            bounded_observability_core::policy::ObservationClass::BestEffortTelemetry,
    })
}

fn field_rules() -> Vec<bounded_observability_core::policy::FieldRule> {
    vec![
        bounded_observability_core::policy::FieldRule {
            name: String::from("service"),
            value_type: bounded_observability_core::policy::FieldType::Text,
            sensitivity: bounded_observability_core::policy::Sensitivity::Identifier,
            projection: bounded_observability_core::policy::Projection::Keep,
            max_bytes: crate::MAX_FIELD_BYTES,
            cardinality_role: bounded_observability_core::policy::CardinalityRole::Series,
        },
        bounded_observability_core::policy::FieldRule {
            name: String::from("credential"),
            value_type: bounded_observability_core::policy::FieldType::Text,
            sensitivity: bounded_observability_core::policy::Sensitivity::Secret,
            projection: bounded_observability_core::policy::Projection::Remove,
            max_bytes: crate::MAX_FIELD_BYTES,
            cardinality_role: bounded_observability_core::policy::CardinalityRole::Metadata,
        },
        bounded_observability_core::policy::FieldRule {
            name: String::from("payload"),
            value_type: bounded_observability_core::policy::FieldType::Text,
            sensitivity: bounded_observability_core::policy::Sensitivity::Payload,
            projection: bounded_observability_core::policy::Projection::LengthAndIdentity,
            max_bytes: crate::MAX_FIELD_BYTES,
            cardinality_role: bounded_observability_core::policy::CardinalityRole::Metadata,
        },
    ]
}

pub(crate) fn draft(
    kind: bounded_observability_core::model::EnvelopeKind,
) -> Result<
    bounded_observability_core::model::EnvelopeDraft,
    bounded_observability_identity::IdentityError,
> {
    Ok(bounded_observability_core::model::EnvelopeDraft {
        schema_version: bounded_observability_core::model::ENVELOPE_SCHEMA_VERSION,
        subject_identity: id(b"subject")?,
        operation_identity: id(b"operation")?,
        observed_tick: crate::OBSERVED_TICK,
        body: body(kind),
        fields: vec![
            bounded_observability_core::model::FieldDraft {
                name: String::from("service"),
                value: bounded_observability_core::model::FieldValue::Text(String::from("api")),
            },
            bounded_observability_core::model::FieldDraft {
                name: String::from("credential"),
                value: bounded_observability_core::model::FieldValue::Text(String::from(
                    "never-export",
                )),
            },
            bounded_observability_core::model::FieldDraft {
                name: String::from("payload"),
                value: bounded_observability_core::model::FieldValue::Text(String::from(
                    "private-payload",
                )),
            },
        ],
    })
}

fn body(
    kind: bounded_observability_core::model::EnvelopeKind,
) -> bounded_observability_core::model::EnvelopeBody {
    match kind {
        bounded_observability_core::model::EnvelopeKind::Metric => {
            bounded_observability_core::model::EnvelopeBody::Metric {
                name: String::from("requests_total"),
                value: bounded_observability_core::model::MetricValue::Counter(crate::METRIC_VALUE),
            }
        }
        bounded_observability_core::model::EnvelopeKind::Event => {
            bounded_observability_core::model::EnvelopeBody::Event {
                name: String::from("request_completed"),
            }
        }
        bounded_observability_core::model::EnvelopeKind::Log => {
            bounded_observability_core::model::EnvelopeBody::Log {
                name: String::from("request_log"),
                level: bounded_observability_core::model::LogLevel::Info,
            }
        }
        bounded_observability_core::model::EnvelopeKind::Span => {
            bounded_observability_core::model::EnvelopeBody::Span {
                name: String::from("request_span"),
                phase: bounded_observability_core::model::SpanPhase::Complete,
            }
        }
    }
}

pub(crate) fn empty_cardinality() -> Result<
    bounded_observability_core::series::CardinalityObservation,
    bounded_observability_identity::IdentityError,
> {
    Ok(bounded_observability_core::series::CardinalityObservation {
        inventory_identity: id(b"inventory")?,
        window_identity: id(b"window")?,
        active_series: Vec::new(),
    })
}

pub(crate) fn id(
    label: &[u8],
) -> Result<bounded_observability_identity::Identity, bounded_observability_identity::IdentityError>
{
    bounded_observability_identity::Identity::derive("conformance-fixture", &[label])
}
