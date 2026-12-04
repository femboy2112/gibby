# The Broadcast Standard

**Gibby — powered by Gibson. Free the terminal. Hack the planet.**

All releases are transmissions from a suspiciously confident public broadcasting station. Deadpan bureaucratic announcements, technical excuses and television irony; no random animal names, no committee needed.

For MAJOR.MINOR.PATCH use **S<major> CH<minor padded to at least 2 digits> / Take <patch>: <slogan>**. The version itself is never modified by the joke. The same title is used in the release and annotated tag message. Alpha/RC adds "(Test Broadcast alpha.N)" or "(Test Broadcast rc.N)". Each number is literal (Take 0 is valid).

| Channel (minor) | Slogan |
|---:|---|
| 00, Season 0 | Please Stand By |
| 00, Season 1 and later | This Is Not a Test |
| 01 | No Signal Required |
| 02 | This Is Not a Screenshot |
| 03 | We Interrupt This Terminal |
| 04 | As Seen on TTY |
| 05 | Normal Service Has Not Resumed |
| 06 | This Feature Is Intentional |
| 07 | The Pixels Have Been Informed |
| 08 | Some Assembly Required |
| 09 | Technically Functional |
| 10 | Nothing Is on Fire |
| 11 | Do Not Adjust Your Set |
| 12 | The Problem Is Not at Your End |
| 13 | Unscheduled Programming |
| 14 | No Commercial Interruptions |
| 15 | The Terminal Has Left the Terminal |
| 16 | Rated G for Gibson |
| 17 | Please Remain Approximately Calm |
| 18 | Everything Is Under Consideration |
| 19 | Broadcast Standards Were Consulted |

Channels 20+ use "Scheduled Technical Difficulties" by default (unique season/channel/take still present). The table may be extended prospectively before a line is released; never rename published titles. Keep the canonical mapping in scripts/release/release.py and its tests in sync. No release names imply feature/security readiness.

Examples (illustrative, **not released**):

- Gibby v0.0.1 — S0 CH00 / Take 1: Please Stand By
- Gibby v0.1.0 — S0 CH01 / Take 0: No Signal Required
- Gibby v0.2.0 — S0 CH02 / Take 0: This Is Not a Screenshot
- Gibby v0.3.2 — S0 CH03 / Take 2: We Interrupt This Terminal
- Gibby v0.9.0 — S0 CH09 / Take 0: Technically Functional
- Gibby v0.9.1-rc.2 — S0 CH09 / Take 1: Technically Functional (Test Broadcast rc.2)
- Gibby v1.0.0 — S1 CH00 / Take 0: This Is Not a Test

Tags remain e.g. v0.3.2. No naming decision or version inflation is needed at release time.
