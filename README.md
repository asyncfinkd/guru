# Gate 5 compact forecast · #212 evidence

All projects, user identities, campaigns and results in these images are synthetic local fixtures. The concept images were rendered before implementation using the app's design tokens. The before/after images are real Chromium captures of Gate 5 with the same data scenario and viewport, before the #212 UI changes and after them.

| State | Mobile 390 × 844 | Desktop 1440 × 900 |
| --- | --- | --- |
| Goal achievable | [Before](before-ready-390.png) · [After](after-ready-390.png) | [Before](before-ready-1440.png) · [After](after-ready-1440.png) |
| Behind goal | [Before](before-behind-390.png) · [After](after-behind-390.png) | [Before](before-behind-1440.png) · [After](after-behind-1440.png) |
| Missing data | [Before](before-unknown-390.png) · [After](after-unknown-390.png) | [Before](before-unknown-1440.png) · [After](after-unknown-1440.png) |

Pre-code mockups: [Ready mobile](concept-ready-390.png), [Behind mobile](concept-behind-390.png), [Missing mobile](concept-unknown-390.png), [Ready desktop](concept-ready-1440.png), [Behind desktop](concept-behind-1440.png), [Missing desktop](concept-unknown-1440.png).

Browser checks also verified no horizontal overflow, the summary and primary action fit within each initial viewport, product switch removes the old projection, disclosure state persists across reload, and the `#command-goal` deep link reveals its collapsed ancestors. The existing Gate 0–6 journey test passed 25 gate checks and 4 history checks.
