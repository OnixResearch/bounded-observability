let Contracts = import "../../contracts.ncl" in
let profile = import "../../default.ncl" in
let unsafe_field = {
  name = "credential",
  value_type = "text",
  sensitivity = "secret",
  projection = "remove",
  max_bytes = 256,
  cardinality_role = "series",
} in

(profile & { fields = [unsafe_field] }) | Contracts.Profile
