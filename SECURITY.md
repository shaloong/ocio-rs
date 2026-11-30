# Security Policy

## Supported Versions

Security fixes are handled on a best-effort basis.

| Version | Supported |
| --- | --- |
| `main` (release line) / `develop` (integration) | Yes |
| `0.5.x` | Best-effort fixes |
| `0.4.x` | Best-effort fixes; upgrade to 0.5 where practical |
| `0.3.x` and earlier | Superseded; upgrade to 0.5 |

## Reporting a Vulnerability

Installed builds use the system's OpenColorIO and its security updates.
Bundled builds use pinned native sources; an upstream fix may require a new
`ocio-sys` release.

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
