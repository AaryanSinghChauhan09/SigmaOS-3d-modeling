# SigmaOS-3d-modeling

3D modeling component for SigmaOS

## Overview

`SigmaOS-3d-modeling` — Wavefront OBJ mesh parser & validator. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-3d-modeling` provides 3D mesh tooling used by Debian-track desktop/graphics flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-3d-modeling`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] 3d-modeling runs on Debian trixie with Mesa/Vulkan graphics support.

## Maintenance & R&D (Debian-like stability)

- Track Debian 3D/graphics library stable releases and backport safe mesh-parsing semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every 3d-modeling command vs. Debian reference behavior, with exit-code fidelity notes.
- Regression watch: run 3d-modeling tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible mesh/asset output for deterministic desktop/graphics fixtures.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
