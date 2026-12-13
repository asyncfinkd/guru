import { type ProductDescription, unwrap } from '@guru/api-client';
import { useQuery } from '@tanstack/react-query';
import { useRef, useState, useLayoutEffect } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Button, TextAreaField } from '../../components/ui';
import { api, errorMessage, productDescriptionQuery } from '../../lib/api';
import {
  conflictDetails,
  isFieldError,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import { fieldError } from './field-error';
import { PositioningSkeleton } from './skeletons';
import { StatusPill } from './status-pill';

/** «Описание продукта/услуги»: a draft synthesised from the product analysis, edited and approved once for every channel. */
export function ProductDescriptionSection({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const { t } = useTranslation();
  const description = useQuery(productDescriptionQuery(projectId, productId));
  if (description.isPending) return <PositioningSkeleton />;
  if (description.isError)
    return (
      <Alert>{errorMessage(description.error, t('errors.generic'))}</Alert>
    );
  return (
    <DescriptionForm
      projectId={projectId}
      productId={productId}
      data={description.data}
    />
  );
}

function DescriptionForm({
  projectId,
  productId,
  data,
}: {
  projectId: string;
  productId: string;
  data: ProductDescription;
}) {
  const { t } = useTranslation();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [server, setServer] = useState(data);
  const [seen, setSeen] = useState(data);
  const [text, setText] = useState(data.draft);
  const [error, setError] = useState<unknown>(null);
  const [conflict, setConflict] = useState(false);
  const version = useRef(data.version);
  const path = { id: projectId, product_id: productId };

  // A refetch (sources changed elsewhere) replaces the text only while it is not being edited.
  if (data !== seen) {
    setSeen(data);
    setServer(data);
    if (text === server.draft) setText(data.draft);
  }

  useLayoutEffect(() => {
    version.current = Math.max(version.current, data.version);
  }, [data.version]);

  const adopt = (next: ProductDescription, replaceText: boolean) => {
    version.current = next.version;
    setServer(next);
    if (replaceText) setText(next.draft);
  };
  const run = (
    request: () => Promise<ProductDescription>,
    replaceText: boolean,
  ) => {
    setError(null);
    void serial(async () => {
      try {
        adopt(await request(), replaceText);
      } catch (e) {
        const conflict = conflictDetails<ProductDescription>(e);
        if (conflict) {
          if (conflict.current) adopt(conflict.current, true);
          setConflict(true);
        } else {
          setError(e);
        }
      }
      await invalidate();
    });
  };
  const header = () => ({ 'If-Match': String(version.current) });
  const save = (next: string) => {
    if (
      next === server.draft &&
      (server.version > 0 || next === server.proposal)
    )
      return;
    run(
      () =>
        unwrap(
          api.PUT('/api/projects/{id}/products/{product_id}/description', {
            params: { path, header: header() },
            body: { text: next },
          }),
        ),
      false,
    );
  };
  const approve = () =>
    run(
      () =>
        unwrap(
          api.POST(
            '/api/projects/{id}/products/{product_id}/description/approve',
            {
              params: { path, header: header() },
              body: { text },
            },
          ),
        ),
      true,
    );
  const generate = () => {
    const proposal = server.proposal;
    if (!proposal) return;
    const current = text.trim();
    if (
      current &&
      current !== proposal &&
      current !== (server.approved ?? '') &&
      !window.confirm(t('startingPoint.product.description.replace'))
    )
      return;
    setConflict(false);
    setText(proposal);
    save(proposal);
  };

  const dirty = text !== server.draft;
  const status = dirty
    ? text.trim()
      ? 'in_progress'
      : 'not_started'
    : server.status;
  const note = dirty
    ? t(
        `startingPoint.product.description.notes.${server.approved ? 'edited' : 'typed'}`,
      )
    : t(`startingPoint.product.description.notes.${server.note}`);
  const canApprove = !!text.trim() && (dirty || server.needs_approval);
  return (
    <section className='flex flex-col gap-3'>
      <div className='flex items-start justify-between gap-2'>
        <div>
          <strong className='text-sm'>
            {t('startingPoint.product.description.title')}
          </strong>
          <p className='text-xs text-ink-muted'>
            {t('startingPoint.product.description.hint')}
          </p>
        </div>
        <StatusPill status={status} />
      </div>
      <p className='text-xs text-ink-faint'>
        {server.sources.length
          ? t('startingPoint.product.description.from', {
              sources: server.sources.join(' · '),
            })
          : t('startingPoint.product.description.noSources')}
      </p>
      {conflict && (
        <Alert>{t('startingPoint.product.description.conflict')}</Alert>
      )}
      <div className='flex flex-col gap-1'>
        <TextAreaField
          rows={3}
          label={t('startingPoint.product.description.label')}
          placeholder={t('startingPoint.product.description.placeholder')}
          value={text}
          error={fieldError(error, 'text')}
          onChange={(e) => {
            setConflict(false);
            setText(e.target.value);
          }}
          onBlur={() => save(text)}
        />
        <p className='text-xs text-ink-faint' aria-hidden='true'>
          {t('startingPoint.product.description.meter', {
            count: [...text].length,
          })}
        </p>
      </div>
      <DescriptionActions
        note={note}
        server={server}
        generate={generate}
        canApprove={canApprove}
        approve={approve}
      />
      {!!error && !isFieldError(error) && (
        <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
      )}
    </section>
  );
}

function DescriptionActions({
  note,
  server,
  generate,
  canApprove,
  approve,
}: {
  note: string;
  server: ProductDescription;
  generate: () => void;
  canApprove: boolean;
  approve: () => void;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex flex-wrap items-center justify-between gap-2'>
      <p className='text-xs text-ink-muted' aria-live='polite'>
        {note}
      </p>
      <div className='flex gap-2'>
        <Button
          variant='secondary'
          className='!h-8'
          disabled={!server.sources.length}
          onClick={generate}
        >
          {t('startingPoint.product.description.generate')}
        </Button>
        <Button className='!h-8' disabled={!canApprove} onClick={approve}>
          {server.approved && !canApprove
            ? t('startingPoint.product.description.approved')
            : t('startingPoint.product.description.approve')}
        </Button>
      </div>
    </div>
  );
}
