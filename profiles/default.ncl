let Contracts = import "contracts.ncl" in

{
  schema_version = 1,
  profile_id = "bounded-observability.default.metric.v1",
  envelope_kind = "metric",
  fields = [
    {
      name = "service",
      value_type = "text",
      sensitivity = "identifier",
      projection = "keep",
      max_bytes = 64,
      cardinality_role = "series",
    },
    {
      name = "credential",
      value_type = "text",
      sensitivity = "secret",
      projection = "remove",
      max_bytes = 256,
      cardinality_role = "metadata",
    },
    {
      name = "payload",
      value_type = "text",
      sensitivity = "payload",
      projection = "length_and_identity",
      max_bytes = 4096,
      cardinality_role = "metadata",
    },
  ],
  limits = {
    max_name_bytes = 128,
    max_fields = 16,
    max_envelope_bytes = 8192,
    max_active_series = 1024,
    max_inventory_entries = 2048,
  },
  sampling = {
    mode = "all",
    numerator = 1,
    denominator = 1,
  },
  series_overflow = "deny",
  observation_class = "best_effort_telemetry",
  non_claims = [
    "does not prove event truth",
    "does not prove product health",
    "does not prove exporter delivery",
    "does not replace Valence or Cairn evidence",
  ],
} | Contracts.Profile
