# Gate 3 approved creatives

Schema version 1.

`implementation_creative_versions` is append-only. The ID identifies the
approved revision of the company or one catalogue position. `scope` has the
existing implementation-message format `company` or `product:<uuid>`.
`source_revision` identifies the scoped Gate 0–2 evidence used during approval.
Approvals compare the preceding version and the reviewed source revision.

`content` contains `headline`, `description`, `call_to_action`, `media_kind`
(`photo` or `video`), `media_url`, and `landing_url`. The media reference is a
prepared asset URL, independent of publication.

`calendar_creative_materials` associates an existing calendar event with an
approved creative. `material` contains the selected `row` and `platform`, edited
`headline`, `description`, `call_to_action`, `media_kind`, `media_url` and
`landing_url`. Calendar date, scope, status and preparation stay on the original
event. A saved material retains its source version even when the next creative
version is approved. Material context optionally stores the selected scoped
segment and JTBD IDs, the intended audience condition and the material
objective. A recommendation uses these selected sources and an existing scope
goal. Mixed or incomplete context has no recommended stage. An optional explicit
`stage` overrides the recommendation for this material alone. Legacy versions
without these fields remain readable and have no inferred stage. The intended
audience is an editorial input, independent of measured customer behavior.

`content_plan_creative_links` associates an existing promotion activity with an
approved version without replacing the activity's old text, date or tool.

Historical calendar binding offers only the recorded format and compatible
platforms. A calendar entry with several named platforms can explicitly be
associated with one of those platforms while retaining its saved calendar labels
and date. An unconfirmed historical format or platform requires clarification in
the existing calendar before linking. Re-approval of an unchanged material
preserves the original calendar title, details, format and tool.

New promotion activities require an approved, current creative version. Legacy
activities retain their dates and text and can still be read, scheduled and
explicitly linked to an approved version.
