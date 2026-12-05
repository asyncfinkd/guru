import { ApiError, type ProjectProfile, unwrap } from "@guru/api-client";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";

import { Alert, Button, Card, SelectField, TextAreaField, TextField } from "../../components/ui";
import { api, errorMessage, profileQuery } from "../../lib/api";
import { fieldError, validationField } from "./field-error";

/** IANA zones offered in the select; a saved value outside the list is kept as an extra option. */
const TIMEZONES = [
  "Europe/Kaliningrad",
  "Europe/Moscow",
  "Europe/Samara",
  "Asia/Yekaterinburg",
  "Asia/Omsk",
  "Asia/Novosibirsk",
  "Asia/Krasnoyarsk",
  "Asia/Irkutsk",
  "Asia/Yakutsk",
  "Asia/Vladivostok",
  "Asia/Magadan",
  "Asia/Kamchatka",
  "Europe/Minsk",
  "Asia/Almaty",
  "Asia/Tbilisi",
];

type Draft = {
  description: string;
  niche: string;
  website: string;
  what_we_sell: string;
  geography: string;
  owner: string;
  average_check: string;
  start_date: string;
  timezone: string;
};

function toDraft(p: ProjectProfile): Draft {
  return {
    description: p.description ?? "",
    niche: p.niche ?? "",
    website: p.website ?? "",
    what_we_sell: p.what_we_sell ?? "",
    geography: p.geography ?? "",
    owner: p.owner ?? "",
    average_check: p.average_check ?? "",
    start_date: p.start_date ?? "",
    timezone: p.timezone,
  };
}

const orNull = (v: string) => (v.trim() === "" ? null : v);

export function PassportCard({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const profile = useQuery(profileQuery(projectId));
  const [notice, setNotice] = useState<"saved" | "conflict" | null>(null);
  if (profile.isError) return <Alert>{errorMessage(profile.error, t("errors.generic"))}</Alert>;
  if (!profile.data) return null;
  return (
    <Card className="p-6">
      <h2 className="mb-1 text-lg font-semibold">{t("startingPoint.passport.title")}</h2>
      {profile.data.version === 0 && <p className="text-sm text-ink-muted">{t("startingPoint.passport.notSaved")}</p>}
      {notice === "conflict" && (
        <div className="mt-3">
          <Alert>{t("startingPoint.passport.conflict")}</Alert>
        </div>
      )}
      {/* Re-mount on every new server version so the draft starts from it. */}
      <PassportForm
        key={profile.data.version}
        projectId={projectId}
        profile={profile.data}
        saved={notice === "saved"}
        onEdit={() => setNotice(null)}
        onSaved={() => setNotice("saved")}
        onConflict={() => setNotice("conflict")}
      />
    </Card>
  );
}

function PassportForm({
  projectId,
  profile,
  saved,
  onEdit,
  onSaved,
  onConflict,
}: {
  projectId: string;
  profile: ProjectProfile;
  saved: boolean;
  onEdit: () => void;
  onSaved: () => void;
  onConflict: () => void;
}) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const [draft, setDraft] = useState<Draft>(() => toDraft(profile));
  const set = (key: keyof Draft) => (e: { target: { value: string } }) => {
    if (saved) onEdit();
    setDraft({ ...draft, [key]: e.target.value });
  };

  const save = useMutation({
    mutationFn: () =>
      unwrap(
        api.PUT("/api/projects/{id}/profile", {
          params: { path: { id: projectId }, header: { "If-Match": String(profile.version) } },
          body: {
            description: orNull(draft.description),
            niche: orNull(draft.niche),
            website: orNull(draft.website),
            what_we_sell: orNull(draft.what_we_sell),
            geography: orNull(draft.geography),
            owner: orNull(draft.owner),
            average_check: orNull(draft.average_check.replace(",", ".").replace(/\s/g, "")),
            start_date: orNull(draft.start_date),
            timezone: draft.timezone,
          },
        }),
      ),
    onSuccess: (next) => {
      onSaved();
      queryClient.setQueryData(profileQuery(projectId).queryKey, next);
    },
    onError: (err) => {
      if (err instanceof ApiError && err.status === 409) {
        onConflict();
        void queryClient.invalidateQueries({ queryKey: profileQuery(projectId).queryKey });
      }
    },
  });

  const submit = (e: FormEvent) => {
    e.preventDefault();
    save.mutate();
  };
  const err = save.error;
  const fe = (field: string) => fieldError(err, field);
  const generalError = err && !(err instanceof ApiError && err.status === 409) && !validationField(err);
  const zones = TIMEZONES.includes(draft.timezone) ? TIMEZONES : [draft.timezone, ...TIMEZONES];

  return (
    <>
      <form onSubmit={submit} className="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-2" noValidate>
        <TextAreaField
          className="sm:col-span-2"
          label={t("startingPoint.passport.description")}
          value={draft.description}
          error={fe("description")}
          onChange={set("description")}
        />
        <TextField label={t("startingPoint.passport.niche")} value={draft.niche} error={fe("niche")} onChange={set("niche")} />
        <TextField
          label={t("startingPoint.passport.website")}
          type="url"
          inputMode="url"
          placeholder="https://"
          value={draft.website}
          error={fe("website")}
          onChange={set("website")}
        />
        <TextField
          label={t("startingPoint.passport.whatWeSell")}
          value={draft.what_we_sell}
          error={fe("what_we_sell")}
          onChange={set("what_we_sell")}
        />
        <TextField label={t("startingPoint.passport.geography")} value={draft.geography} error={fe("geography")} onChange={set("geography")} />
        <TextField label={t("startingPoint.passport.owner")} value={draft.owner} error={fe("owner")} onChange={set("owner")} />
        <TextField
          label={t("startingPoint.passport.averageCheck")}
          inputMode="decimal"
          value={draft.average_check}
          error={fe("average_check")}
          onChange={set("average_check")}
        />
        <TextField
          label={t("startingPoint.passport.startDate")}
          type="date"
          value={draft.start_date}
          error={fe("start_date")}
          onChange={set("start_date")}
        />
        <SelectField label={t("startingPoint.passport.timezone")} value={draft.timezone} error={fe("timezone")} onChange={set("timezone")}>
          {zones.map((z) => (
            <option key={z} value={z}>
              {z}
            </option>
          ))}
        </SelectField>
        <div className="flex items-center gap-3 sm:col-span-2">
          <Button type="submit" disabled={save.isPending}>
            {t("startingPoint.passport.save")}
          </Button>
          {saved && (
            <span role="status" className="text-sm text-ink-muted">
              {t("startingPoint.passport.saved")}
            </span>
          )}
        </div>
        {generalError && (
          <div className="sm:col-span-2">
            <Alert>{errorMessage(err, t("errors.generic"))}</Alert>
          </div>
        )}
      </form>
    </>
  );
}
