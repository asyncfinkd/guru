import type { GateDefinition } from '@guru/api-client';
import { useTranslation } from 'react-i18next';

import { ProductPicker } from '../starting-point/product-picker';
import { ReportBaseline } from './report-baseline';
import { ReportSections } from './report-sections';
import { TaskJournal } from './task-journal';
import { GateExports } from '../gates/gate-exports';
import { WorkflowGroup } from '../gates/workflow-group';

/**
 * Gate 6 «Отчёты и журнал выполнения» (docs/domain/03-calendar-reports-tools.md): the company report («Точка
 * отсчёта» … «Журнал и выводы» with «Все задачи проекта») and the same report for the product chosen in «Продукт/
 * Услуга».
 */
export function Gate6Page({
  gate,
  projectId,
}: {
  gate: GateDefinition;
  projectId: string;
}) {
  const { t } = useTranslation();
  const gateLabel = `${gate.display_number}. ${gate.title}`;
  return (
    <div className='flex flex-col gap-10'>
      <header>
        <p className='text-sm font-medium text-ink-muted'>
          {t('gates.number', { n: gate.display_number })}
        </p>
        <h1 className='mt-1 text-2xl font-semibold'>{gate.title}</h1>
        <GateExports gate={gate} projectId={projectId} />
      </header>
      <section className='flex flex-col gap-4'>
        <h2 className='text-lg font-semibold'>{t('reports.company')}</h2>
        <WorkflowGroup
          title={t('gates.workflow.reportBaseline')}
          scope='company'
        >
          <ReportBaseline projectId={projectId} />
        </WorkflowGroup>
        <ReportSections
          projectId={projectId}
          gateLabel={gateLabel}
          journal={<TaskJournal projectId={projectId} gateLabel={gateLabel} />}
        />
      </section>
      <section className='flex flex-col gap-4'>
        <h2 className='text-lg font-semibold'>{t('reports.product')}</h2>
        <ProductPicker
          projectId={projectId}
          readiness={() => 'not_started'}
          suffix={() => ''}
        >
          {(selected) =>
            selected ? (
              <div key={selected.id} className='mt-2 flex flex-col gap-4'>
                <WorkflowGroup
                  title={t('gates.workflow.reportBaseline')}
                  scope='product'
                >
                  <ReportBaseline
                    projectId={projectId}
                    productId={selected.id}
                  />
                </WorkflowGroup>
                <ReportSections
                  projectId={projectId}
                  productId={selected.id}
                  gateLabel={gateLabel}
                />
              </div>
            ) : (
              <p className='text-sm text-ink-muted'>
                {t('reports.pickProduct')}
              </p>
            )
          }
        </ProductPicker>
      </section>
    </div>
  );
}
