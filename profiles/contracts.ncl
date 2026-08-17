# Closed contract for human-authored bounded observability profiles.

let exact_fields = fun allowed value =>
  std.is_record value
  && std.array.length (std.record.fields value) == std.array.length allowed
  && std.array.all (fun field => std.array.elem field allowed) (std.record.fields value)
in
let field = fun name value => std.record.get name value in
let positive = fun value => std.is_number value && value > 0 in
let one_of = fun values value => std.is_string value && std.array.elem value values in
let valid_field = fun value =>
  exact_fields ["name", "value_type", "sensitivity", "projection", "max_bytes", "cardinality_role"] value
  && std.is_string (field "name" value)
  && std.string.is_match "^[a-z][a-z0-9_]*$" (field "name" value)
  && one_of ["text", "signed", "unsigned", "boolean"] (field "value_type" value)
  && one_of ["public", "identifier", "secret", "payload", "forbidden"] (field "sensitivity" value)
  && one_of ["keep", "remove", "length_and_identity", "deny"] (field "projection" value)
  && positive (field "max_bytes" value)
  && one_of ["series", "metadata"] (field "cardinality_role" value)
  && (
    ((field "sensitivity" value == "public" || field "sensitivity" value == "identifier")
      && field "projection" value == "keep")
    || (field "sensitivity" value == "secret"
      && field "projection" value == "remove"
      && field "cardinality_role" value == "metadata")
    || (field "sensitivity" value == "payload"
      && (field "projection" value == "remove" || field "projection" value == "length_and_identity")
      && field "cardinality_role" value == "metadata")
    || (field "sensitivity" value == "forbidden"
      && field "projection" value == "deny"
      && field "cardinality_role" value == "metadata")
  )
in
let valid_limits = fun value =>
  exact_fields ["max_name_bytes", "max_fields", "max_envelope_bytes", "max_active_series", "max_inventory_entries"] value
  && positive (field "max_name_bytes" value)
  && positive (field "max_fields" value)
  && positive (field "max_envelope_bytes" value)
  && positive (field "max_active_series" value)
  && positive (field "max_inventory_entries" value)
  && field "max_inventory_entries" value >= field "max_active_series" value
in
let valid_sampling = fun value =>
  exact_fields ["mode", "numerator", "denominator"] value
  && one_of ["all", "threshold"] (field "mode" value)
  && std.is_number (field "numerator" value)
  && field "numerator" value >= 0
  && positive (field "denominator" value)
  && field "numerator" value <= field "denominator" value
  && (field "mode" value == "threshold" || field "numerator" value == field "denominator" value)
in
let valid_profile = fun value =>
  exact_fields [
    "schema_version",
    "profile_id",
    "envelope_kind",
    "fields",
    "limits",
    "sampling",
    "series_overflow",
    "observation_class",
    "non_claims",
  ] value
  && field "schema_version" value == 1
  && std.is_string (field "profile_id" value)
  && std.string.is_match "^[a-z][a-z0-9._-]*$" (field "profile_id" value)
  && one_of ["metric", "event", "log", "span"] (field "envelope_kind" value)
  && std.is_array (field "fields" value)
  && std.array.all valid_field (field "fields" value)
  && valid_limits (field "limits" value)
  && valid_sampling (field "sampling" value)
  && one_of ["deny", "coalesce"] (field "series_overflow" value)
  && one_of ["best_effort_telemetry", "mandatory_evidence"] (field "observation_class" value)
  && field "non_claims" value == [
    "does not prove event truth",
    "does not prove product health",
    "does not prove exporter delivery",
    "does not replace Valence or Cairn evidence",
  ]
in
{
  Profile = std.contract.from_predicate valid_profile,
}
