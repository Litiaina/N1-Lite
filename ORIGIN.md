# N1 Lite source provenance

N1 Lite is an independent product derived from the NCX/NDX engine at
[`Litiaina/N1` commit `061a40a6d4a202c001b580857c627d542e4ee95a`](https://github.com/Litiaina/N1/commit/061a40a6d4a202c001b580857c627d542e4ee95a).
That repository retains the original development history. N1 Lite's repository
starts its own product history from this source snapshot.

The separation gives Lite its own Cargo packages, binaries, configuration,
environment keys, services, listener defaults and installation paths. Its NCX,
NDX, shard, pool and backup encodings remain unchanged. A member-root guard
refuses an N1 LINK descriptor before Lite can enroll or rewrite that directory.

N1 Lite builds from this repository alone, with its declared ECS dependency.
It does not import N1 LINK or M1 code, share runtime directories, or delegate
storage operations to either system. Each product needs its own credentials,
control directory, member directories and backup repositories.

Historical test records retain their original scope. Renaming and separating
the product does not declare it released or transfer qualification results to
the mainstream N1 LINK + M1 engine.
