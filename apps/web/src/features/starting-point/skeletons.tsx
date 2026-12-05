import { useTranslation } from "react-i18next";

import { Skeleton } from "../../components/ui";

/** Placeholders that match the loaded blocks 1:1, shown while their data loads. */

function Loading({ children, className = "" }: { children: React.ReactNode; className?: string }) {
  const { t } = useTranslation();
  return (
    <div role="status" aria-busy="true" aria-label={t("startingPoint.gate.loading")} className={className}>
      {children}
    </div>
  );
}

/** A labelled field: label, control, hint. `area` mirrors a 2-row TextAreaField. */
function FieldSkeleton({ area = false, className = "" }: { area?: boolean; className?: string }) {
  return (
    <div className={`flex flex-col gap-1.5 ${className}`}>
      <Skeleton className="h-4 w-32" />
      <Skeleton className={area ? "h-[58px] rounded-lg" : "h-10 rounded-lg"} />
      <Skeleton className="h-3 w-3/4" />
    </div>
  );
}

const SaveLineSkeleton = () => <Skeleton className="h-3 w-48" />;

function ScopeSkeleton() {
  return (
    <div className="flex flex-col gap-1.5">
      <Skeleton className="h-4 w-40" />
      <Skeleton className="h-4 w-full" />
    </div>
  );
}

export function BasicInfoSkeleton({ labels }: { labels: string[] }) {
  return (
    <dl className="grid grid-cols-1 gap-x-6 gap-y-3 text-sm sm:grid-cols-[12rem_1fr]">
      {labels.map((label) => (
        <div key={label} className="contents">
          <dt className="text-ink-muted">{label}</dt>
          <dd className="flex items-center">
            <Skeleton className="h-4 w-2/3" />
          </dd>
        </div>
      ))}
    </dl>
  );
}

export function BrandPurposeSkeleton() {
  return (
    <Loading className="flex flex-col gap-4">
      <ScopeSkeleton />
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <FieldSkeleton area />
        <FieldSkeleton area />
        <FieldSkeleton area className="sm:col-span-2" />
      </div>
      <SaveLineSkeleton />
    </Loading>
  );
}

export function PositioningSkeleton() {
  return (
    <Loading className="flex flex-col gap-4">
      <ScopeSkeleton />
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <FieldSkeleton area />
        <FieldSkeleton area />
        <FieldSkeleton area className="sm:col-span-2" />
        <FieldSkeleton area className="sm:col-span-2" />
      </div>
      <SaveLineSkeleton />
    </Loading>
  );
}

export function SegmentationSkeleton() {
  return (
    <Loading className="flex flex-col gap-4">
      <Skeleton className="h-4 w-full" />
      <div className="flex flex-col gap-1.5">
        <Skeleton className="h-4 w-40" />
        <Skeleton className="h-3 w-24" />
      </div>
      <div className="flex flex-wrap gap-2">
        <Skeleton className="h-6 w-14 rounded-full" />
        <Skeleton className="h-6 w-32 rounded-full" />
      </div>
      <div className="flex flex-col gap-4 rounded-lg border border-line p-4">
        <div className="flex items-center justify-between gap-2">
          <Skeleton className="h-4 w-40" />
          <span className="flex items-center gap-2">
            <Skeleton className="h-6 w-20 rounded-full" />
            <Skeleton className="h-8 w-20 rounded-lg" />
          </span>
        </div>
        <FieldSkeleton />
        <Skeleton className="h-3 w-56" />
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          {Array.from({ length: 5 }, (_, i) => (
            <FieldSkeleton key={i} area />
          ))}
        </div>
        <FieldSkeleton area />
        <SaveLineSkeleton />
      </div>
      <Skeleton className="h-10 w-44 rounded-lg" />
    </Loading>
  );
}

export function ProjectGoalSkeleton() {
  return (
    <Loading className="flex flex-col gap-4">
      <div className="flex flex-col gap-4 rounded-lg border border-line p-4">
        <div className="flex items-center justify-between gap-2">
          <Skeleton className="h-4 w-36" />
          <Skeleton className="h-6 w-20 rounded-full" />
        </div>
        <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
          <FieldSkeleton area className="sm:col-span-2" />
          {Array.from({ length: 6 }, (_, i) => (
            <FieldSkeleton key={i} />
          ))}
        </div>
        <SaveLineSkeleton />
      </div>
      <Skeleton className="h-10 w-40 rounded-lg" />
      <Skeleton className="h-10 w-full rounded-lg" />
      <Skeleton className="h-3 w-2/3" />
    </Loading>
  );
}

export function EconomicsSkeleton() {
  return (
    <Loading className="flex flex-col gap-3">
      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2">
        <FieldSkeleton />
        <FieldSkeleton />
      </div>
      <SaveLineSkeleton />
    </Loading>
  );
}

/** The gate header line and the list of company blocks, before the status arrives. */
export function CompanyBlocksSkeleton() {
  return (
    <Loading className="flex flex-col gap-2">
      {Array.from({ length: 5 }, (_, i) => (
        <div
          key={i}
          className="flex items-center justify-between gap-4 rounded-xl border border-line bg-surface px-5 py-4"
        >
          <Skeleton className="h-4 w-48" />
          <Skeleton className="h-5 w-20 rounded-full" />
        </div>
      ))}
    </Loading>
  );
}

export function ProductPickerSkeleton() {
  return (
    <Loading className="flex flex-col gap-4 rounded-xl border border-line bg-surface p-5">
      <FieldSkeleton />
      <FieldSkeleton />
    </Loading>
  );
}
