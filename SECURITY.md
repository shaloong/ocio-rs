# Security Policy

## Supported Versions

`ocio-rs` is still experimental, so security fixes are handled on a best-effort
basis for the current release line and development branch.

| Version | Supported |
| --- | --- |
| `main` (release line) / `develop` (integration) | Yes |
| `0.5.x` | Best-effort fixes |
| `0.4.x` | Best-effort fixes; upgrade to 0.5 where practical |
| `0.3.x` and earlier | Superseded; upgrade to 0.5 |

## Reporting a Vulnerability

Version 0.5 supports OpenColorIO `>= 2.4.1, < 2.7`; older crate versions
may support a narrower range. Installed builds
use the distribution's library and security updates; bundled builds contain
the pinned OpenColorIO and transitive sources, so native fixes may require a
new `ocio-sys` release. Stub tests cannot validate real native processing.

Please avoid posting full exploit details in a public issue.

Preferred reporting path:

1. Use GitHub's private vulnerability reporting flow for this repository, if it
   is enabled.
2. If private reporting is not available, open a minimal public issue such as
   `Security contact requested` without proof-of-concept details, and note that
   you have a security report to share privately.

Please include:

- Affected crate version or commit
- Whether the issue affects stub mode, installed real-OCIO mode, bundled mode,
  or packaging
- Reproduction steps
- Impact assessment
- Any suggested fix or mitigation

We will try to acknowledge reports promptly and coordinate a fix before
requesting full public disclosure.
