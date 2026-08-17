let Contracts = import "../../contracts.ncl" in
let profile = import "../../default.ncl" in

(profile & { unexpected = true }) | Contracts.Profile
