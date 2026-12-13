import { withListKeys } from '../../lib/list-keys';
import { useQuery } from '@tanstack/react-query';
import { Fragment, useMemo } from 'react';
import { useTranslation } from 'react-i18next';

import { Alert, Skeleton } from '../../components/ui';
import { errorMessage, projectQuery } from '../../lib/api';
import { type Block, type Inline, parseMarkdown } from './markdown';
import { stepGuideQuery } from './traffic-query';

const link = 'font-medium underline underline-offset-2';

function Inlines({ parts }: { parts: Inline[] }) {
  return (
    <>
      {withListKeys(parts).map(({ item: p, key }) =>
        p.kind === 'text' ? (
          <Fragment key={key}>{p.text}</Fragment>
        ) : p.kind === 'strong' ? (
          <strong key={key}>{p.text}</strong>
        ) : p.kind === 'code' ? (
          <code key={key} className='rounded bg-canvas px-1 text-xs'>
            {p.text}
          </code>
        ) : (
          <a
            key={key}
            href={p.href}
            target='_blank'
            rel='noopener noreferrer'
            className={`${link} break-all`}
          >
            {p.label}
          </a>
        ),
      )}
    </>
  );
}

function Lines({ lines }: { lines: Inline[][] }) {
  return (
    <>
      {withListKeys(lines).map(({ item: l, key }, i) => (
        <Fragment key={key}>
          {i > 0 && <br />}
          <Inlines parts={l} />
        </Fragment>
      ))}
    </>
  );
}

const headingClass: Record<number, string> = {
  3: 'text-base font-semibold',
  4: 'text-sm font-semibold',
  5: 'text-sm font-semibold',
  6: 'text-sm font-medium',
};

/** «Данные выбранного проекта»: the project name and passport website, then the step's note. */
function ProjectBox({
  note,
  projectId,
  website,
}: {
  note: string;
  projectId: string;
  website: string;
}) {
  const { t } = useTranslation();
  const project = useQuery(projectQuery(projectId));
  return (
    <section className='flex flex-col gap-1 rounded-lg border border-line bg-canvas px-3 py-2'>
      <h5 className='text-sm font-semibold'>{t('traffic.project.title')}</h5>
      <p>
        {t('traffic.project.name', {
          name: project.data?.name || t('traffic.project.none'),
        })}
      </p>
      <p>
        {t('traffic.project.website', {
          website: website || t('traffic.project.none'),
        })}
      </p>
      {note && <p>{note}</p>}
    </section>
  );
}

function Blocks({
  blocks,
  projectId,
  website,
}: {
  blocks: Block[];
  projectId: string;
  website: string;
}) {
  return (
    <>
      {withListKeys(blocks).map(({ item: b, key }) => {
        switch (b.kind) {
          case 'heading': {
            const Tag = `h${b.level}` as 'h3';
            return (
              <Tag key={key} className={headingClass[b.level]}>
                <Inlines parts={b.text} />
              </Tag>
            );
          }
          case 'paragraph':
            return (
              <p key={key}>
                <Lines lines={b.lines} />
              </p>
            );
          case 'code':
            return (
              <pre
                key={key}
                className='overflow-x-auto rounded bg-canvas p-3 text-xs'
              >
                <code>{b.text}</code>
              </pre>
            );
          case 'project':
            return (
              <ProjectBox
                key={key}
                note={b.note}
                projectId={projectId}
                website={website}
              />
            );
          case 'table':
            return (
              <div key={key} className='overflow-x-auto'>
                <table className='w-full border-collapse text-left text-xs'>
                  <thead>
                    <tr>
                      {b.head.map((c, j) => (
                        <th
                          key={j}
                          className='border-b border-line px-2 py-1 font-semibold'
                        >
                          <Inlines parts={c} />
                        </th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {b.rows.map((r, j) => (
                      <tr key={j}>
                        {r.map((c, n) => (
                          <td
                            key={n}
                            className='border-b border-line px-2 py-1 align-top'
                          >
                            <Inlines parts={c} />
                          </td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            );
          case 'list': {
            const items = b.items.map((item, j) => (
              <li key={j}>
                <Inlines parts={item.text} />
                {item.children.length > 0 && (
                  <div className='mt-1 flex flex-col gap-1'>
                    <Blocks
                      blocks={item.children}
                      projectId={projectId}
                      website={website}
                    />
                  </div>
                )}
              </li>
            ));
            return b.ordered ? (
              <ol
                key={key}
                start={b.start}
                className='flex list-decimal flex-col gap-1 pl-5'
              >
                {items}
              </ol>
            ) : (
              <ul key={key} className='flex list-disc flex-col gap-1 pl-5'>
                {items}
              </ul>
            );
          }
        }
      })}
    </>
  );
}

/** A step's «Как сделать» written as Markdown on live, loaded when it is first shown. */
export function MarkdownGuide({
  serviceId,
  stepId,
  projectId,
  website,
}: {
  serviceId: string;
  stepId: string;
  projectId: string;
  website: string;
}) {
  const { t } = useTranslation();
  const guide = useQuery(stepGuideQuery(serviceId, stepId));
  const source = guide.data?.markdown ?? '';
  const blocks = useMemo(() => parseMarkdown(source), [source]);
  if (guide.isPending) return <Skeleton className='h-24' />;
  if (guide.isError)
    return <Alert>{errorMessage(guide.error, t('errors.generic'))}</Alert>;
  return (
    <div className='flex flex-col gap-2 text-sm'>
      <Blocks blocks={blocks} projectId={projectId} website={website} />
    </div>
  );
}
