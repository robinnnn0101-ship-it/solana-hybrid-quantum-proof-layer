# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

Please report security issues privately to the maintainers via GitHub Security Advisories or email (to be published).

Do **not** open public issues for vulnerabilities.

We aim to respond within 48 hours.

## Threat Model (Summary)

- Classical adversaries (today)
- Quantum adversaries (future, Shor's algorithm on elliptic curves)
- Hybrid construction resists both
- Binding prevents substitution attacks
- No reliance on unproven exotic primitives beyond NIST PQC candidates/standards

Full details in `/docs/threat-model.md`.
