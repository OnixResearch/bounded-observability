let Contracts = import "../../contracts.ncl" in
let profile = import "../../default.ncl" in

(profile & { limits.max_fields = 0 }) | Contracts.Profile
