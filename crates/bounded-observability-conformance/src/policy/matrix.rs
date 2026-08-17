//! Retention-policy positive, negative, boundary, and release-order cases.

const CAPACITY_ENTRIES: u32 = 100;
const HIGH_PERCENT: u32 = 90;
const LOW_PERCENT: u32 = 85;
const LAZY_PROMOTION_PERCENT: u32 = 50;
const ABOVE_HIGH_ENTRIES: u32 = 100;
const EXPECTED_DROP_ENTRIES: u32 = 15;
const EXPECTED_TARGET_ENTRIES: u32 = 85;
const STORE_CAPACITY_ENTRIES: u32 = 3;
const STORE_ACTIVE_ENTRIES: u32 = 3;
const STORE_DROP_ENTRIES: u32 = 2;
const STORE_TARGET_ENTRIES: u32 = 1;
pub(crate) const POSITIVE_CASES: u32 = 6;
pub(crate) const NEGATIVE_CASES: u32 = 5;
const OUT_OF_RANGE_PERCENT: u32 = 101;

#[derive(Clone, Copy)]
struct BoundsInput {
    entry_count: u32,
    promotion_percent: u32,
    high_watermark_percent: u32,
    low_watermark_percent: u32,
}

pub(crate) fn run() -> Result<crate::RetentionConformanceReport, crate::ConformanceError> {
    let mut report = crate::RetentionConformanceReport {
        positive_cases: 0,
        negative_cases: 0,
    };
    explicit_and_in_bounds(&mut report)?;
    watermark_plan(&mut report)?;
    promotion_boundaries(&mut report)?;
    zero_capacity_boundary(&mut report)?;
    deferred_drop_order(&mut report)?;
    missing_bounds(&mut report)?;
    invalid_watermarks_and_percent(&mut report)?;
    reference_overclaim(&mut report)?;
    plan_mismatch(&mut report)?;
    debug_assert_eq!(report.positive_cases, POSITIVE_CASES);
    debug_assert_eq!(report.negative_cases, NEGATIVE_CASES);
    Ok(report)
}

fn explicit_and_in_bounds(
    report: &mut crate::RetentionConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let bounds = bounds(BoundsInput {
        entry_count: CAPACITY_ENTRIES,
        promotion_percent: LAZY_PROMOTION_PERCENT,
        high_watermark_percent: HIGH_PERCENT,
        low_watermark_percent: LOW_PERCENT,
    })?;
    let plan = bounded_observability_core::hysteresis::plan_trim(bounds, LOW_PERCENT)
        .map_err(|_| crate::ConformanceError::UnexpectedOutcome)?;
    if plan.drop_entries != 0 {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    record_positive(report)
}

fn watermark_plan(
    report: &mut crate::RetentionConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let bounds = bounds(BoundsInput {
        entry_count: CAPACITY_ENTRIES,
        promotion_percent: LAZY_PROMOTION_PERCENT,
        high_watermark_percent: HIGH_PERCENT,
        low_watermark_percent: LOW_PERCENT,
    })?;
    let plan = bounded_observability_core::hysteresis::plan_trim(bounds, ABOVE_HIGH_ENTRIES)
        .map_err(|_| crate::ConformanceError::UnexpectedOutcome)?;
    if plan.drop_entries != EXPECTED_DROP_ENTRIES {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    if plan.target_entries != EXPECTED_TARGET_ENTRIES {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    record_positive(report)
}

fn promotion_boundaries(
    report: &mut crate::RetentionConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let strict = bounds(BoundsInput {
        entry_count: CAPACITY_ENTRIES,
        promotion_percent: 0,
        high_watermark_percent: HIGH_PERCENT,
        low_watermark_percent: LOW_PERCENT,
    })?;
    let fifo = bounds(BoundsInput {
        entry_count: CAPACITY_ENTRIES,
        promotion_percent: bounded_observability_core::hysteresis::MAX_PERCENT,
        high_watermark_percent: HIGH_PERCENT,
        low_watermark_percent: LOW_PERCENT,
    })?;
    let strict_mode = bounded_observability_core::hysteresis::promotion_mode(strict);
    let fifo_mode = bounded_observability_core::hysteresis::promotion_mode(fifo);
    if strict_mode != Ok(bounded_observability_core::hysteresis::PromotionMode::StrictLru) {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    if fifo_mode != Ok(bounded_observability_core::hysteresis::PromotionMode::Fifo) {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    debug_assert_eq!(
        strict_mode,
        Ok(bounded_observability_core::hysteresis::PromotionMode::StrictLru)
    );
    debug_assert_eq!(
        fifo_mode,
        Ok(bounded_observability_core::hysteresis::PromotionMode::Fifo)
    );
    record_positive(report)?;
    record_positive(report)
}

fn zero_capacity_boundary(
    report: &mut crate::RetentionConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let bounds = bounds(BoundsInput {
        entry_count: 0,
        promotion_percent: 0,
        high_watermark_percent: HIGH_PERCENT,
        low_watermark_percent: LOW_PERCENT,
    })?;
    let plan = bounded_observability_core::hysteresis::plan_trim(bounds, 0)
        .map_err(|_| crate::ConformanceError::UnexpectedOutcome)?;
    if plan.drop_entries != 0 || plan.target_entries != 0 {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    record_positive(report)
}

fn deferred_drop_order(
    report: &mut crate::RetentionConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let store = bounded_observability::DeferredStore::new(STORE_CAPACITY_ENTRIES)
        .map_err(|_| crate::ConformanceError::Sink)?;
    let boundary_probe = store.boundary_probe();
    let destructor_saw_unlocked = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    for _entry in 0..STORE_ACTIVE_ENTRIES {
        store
            .push(DropProbe {
                boundary_probe: boundary_probe.clone(),
                destructor_saw_unlocked: std::sync::Arc::clone(&destructor_saw_unlocked),
            })
            .map_err(|_| crate::ConformanceError::Sink)?;
    }
    let plan = bounded_observability_core::hysteresis::TrimPlan {
        active_entries: STORE_ACTIVE_ENTRIES,
        drop_entries: STORE_DROP_ENTRIES,
        target_entries: STORE_TARGET_ENTRIES,
    };
    let observation = store
        .execute_trim(plan, drop)
        .map_err(|_| crate::ConformanceError::Sink)?;
    if observation.remaining_entries != STORE_TARGET_ENTRIES {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    if !destructor_saw_unlocked.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    debug_assert_eq!(observation.dropped_entries, STORE_DROP_ENTRIES);
    debug_assert!(!boundary_probe.is_active());
    record_positive(report)
}

pub(crate) fn missing_bounds(
    report: &mut crate::RetentionConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let missing = bounded_observability_core::hysteresis::RetentionDraft {
        capacity_entries: None,
        promotion_percent: Some(LAZY_PROMOTION_PERCENT),
        high_watermark_percent: Some(HIGH_PERCENT),
        low_watermark_percent: Some(LOW_PERCENT),
    };
    if bounded_observability_core::hysteresis::admit(missing)
        != Err(bounded_observability_core::hysteresis::RetentionError::MissingBound)
    {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    record_negative(report)
}

fn invalid_watermarks_and_percent(
    report: &mut crate::RetentionConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let reversed = bounded_observability_core::hysteresis::RetentionDraft {
        capacity_entries: Some(CAPACITY_ENTRIES),
        promotion_percent: Some(LAZY_PROMOTION_PERCENT),
        high_watermark_percent: Some(LOW_PERCENT),
        low_watermark_percent: Some(HIGH_PERCENT),
    };
    let reversed_result = bounded_observability_core::hysteresis::admit(reversed);
    if reversed_result
        != Err(bounded_observability_core::hysteresis::RetentionError::ReversedWatermarks)
    {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    record_negative(report)?;
    let out_of_range = bounded_observability_core::hysteresis::RetentionDraft {
        capacity_entries: Some(CAPACITY_ENTRIES),
        promotion_percent: Some(OUT_OF_RANGE_PERCENT),
        high_watermark_percent: Some(HIGH_PERCENT),
        low_watermark_percent: Some(LOW_PERCENT),
    };
    let out_of_range_result = bounded_observability_core::hysteresis::admit(out_of_range);
    if out_of_range_result
        != Err(bounded_observability_core::hysteresis::RetentionError::PercentOutOfRange)
    {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    debug_assert_eq!(
        reversed_result,
        Err(bounded_observability_core::hysteresis::RetentionError::ReversedWatermarks)
    );
    debug_assert_eq!(
        out_of_range_result,
        Err(bounded_observability_core::hysteresis::RetentionError::PercentOutOfRange)
    );
    record_negative(report)
}

pub(crate) fn reference_overclaim(
    report: &mut crate::RetentionConformanceReport,
) -> Result<(), crate::ConformanceError> {
    if bounded_observability_core::hysteresis::validate_reference_claim(
        bounded_observability_core::hysteresis::ReferenceClaim::BehavioralParity,
    ) != Err(bounded_observability_core::hysteresis::RetentionError::ReferenceOverclaim)
    {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    record_negative(report)
}

fn plan_mismatch(
    report: &mut crate::RetentionConformanceReport,
) -> Result<(), crate::ConformanceError> {
    let store = bounded_observability::DeferredStore::<u32>::new(STORE_CAPACITY_ENTRIES)
        .map_err(|_| crate::ConformanceError::Sink)?;
    let plan = bounded_observability_core::hysteresis::TrimPlan {
        active_entries: STORE_ACTIVE_ENTRIES,
        drop_entries: STORE_DROP_ENTRIES,
        target_entries: STORE_TARGET_ENTRIES,
    };
    if store.execute_trim(plan, drop) != Err(bounded_observability::StoreError::PlanMismatch) {
        return Err(crate::ConformanceError::UnexpectedOutcome);
    }
    record_negative(report)
}

fn bounds(
    input: BoundsInput,
) -> Result<bounded_observability_core::hysteresis::RetentionBounds, crate::ConformanceError> {
    bounded_observability_core::hysteresis::admit(
        bounded_observability_core::hysteresis::RetentionDraft {
            capacity_entries: Some(input.entry_count),
            promotion_percent: Some(input.promotion_percent),
            high_watermark_percent: Some(input.high_watermark_percent),
            low_watermark_percent: Some(input.low_watermark_percent),
        },
    )
    .map_err(|_| crate::ConformanceError::UnexpectedOutcome)
}

fn record_positive(
    report: &mut crate::RetentionConformanceReport,
) -> Result<(), crate::ConformanceError> {
    report.positive_cases = report
        .positive_cases
        .checked_add(1)
        .ok_or(crate::ConformanceError::CountOverflow)?;
    Ok(())
}

fn record_negative(
    report: &mut crate::RetentionConformanceReport,
) -> Result<(), crate::ConformanceError> {
    report.negative_cases = report
        .negative_cases
        .checked_add(1)
        .ok_or(crate::ConformanceError::CountOverflow)?;
    Ok(())
}

struct DropProbe {
    boundary_probe: bounded_observability::BoundaryProbe,
    destructor_saw_unlocked: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Drop for DropProbe {
    fn drop(&mut self) {
        let is_unlocked = !self.boundary_probe.is_active();
        self.destructor_saw_unlocked
            .store(is_unlocked, std::sync::atomic::Ordering::SeqCst);
    }
}
