import type { GateDefinition, PlanPriority } from '@guru/api-client';
import { useLocation } from '@tanstack/react-router';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Card } from '../../components/ui';
import { ProductPicker } from '../starting-point/product-picker';
import { ContentPlanBlock } from './content-plan';
import { VisualizationBlock } from './content-plan-visualization';
import { MarketingCalendarBlock } from './marketing-calendar';
import { MessageBlock } from './message-block';
import { GateExports } from '../gates/gate-exports';
import { directCardHash, revealProductDirectCard } from './product-direct-link';

const k = 'implementation';

/** Gate 3 «Реализация» (docs/domain/02-gates-3-5.md «Gate 3 · Реализация»): the company section and the product
 * section (the shared «категория → позиция» selector), each opening with «Что мы доносим до клиента», then the
 * «Маркетинговый календарь событий» (docs/domain/03-calendar-reports-tools.md). */
export function Gate3Page({
  gate,
  projectId,
}: {
  gate: GateDefinition;
  projectId: string;
}) {
  const { t } = useTranslation();
  const page = useRef<HTMLDivElement>(null);
  const target = useLocation({ select: ({ hash }) => directCardHash(hash) });
  useEffect(() => {
    if (target && page.current)
      return revealProductDirectCard(page.current, target);
  }, [projectId, target]);
  // «Приоритеты продвижения» is a view setting shared by the content plan and its visualization.
  const [priority, setPriority] = useState<PlanPriority>('base');
  return (
    <div ref={page} className='flex flex-col gap-10'>
      <header>
        <p className='text-sm font-medium text-ink-muted'>
          {t('gates.number', { n: gate.display_number })}
        </p>
        <h1 className='mt-1 text-2xl font-semibold'>{gate.title}</h1>
        <GateExports gate={gate} projectId={projectId} />
      </header>
      <section>
        <div className='mb-4'>
          <h2 className='text-lg font-semibold'>{t(`${k}.company`)}</h2>
          <p className='mt-1 text-sm text-ink-muted'>{t(`${k}.companyLead`)}</p>
        </div>
        <div className='flex flex-col gap-2'>
          <MessageBlock projectId={projectId} />
          <ContentPlanBlock
            scope={{ projectId }}
            priority={priority}
            onPriority={setPriority}
          />
          <VisualizationBlock
            scope={{ projectId }}
            priority={priority}
            onPriority={setPriority}
          />
          <Card className='px-6 py-6'>
            <p className='text-sm text-ink-muted'>{t(`${k}.notBuilt`)}</p>
          </Card>
        </div>
      </section>
      <section>
        <div className='mb-4'>
          <h2 className='text-lg font-semibold'>{t(`${k}.product`)}</h2>
          <p className='mt-1 text-sm text-ink-muted'>{t(`${k}.productLead`)}</p>
        </div>
        <ProductPicker
          projectId={projectId}
          readiness={() => 'not_started'}
          suffix={() => ''}
        >
          {(selected) =>
            selected && (
              <div className='mt-2 flex flex-col gap-2'>
                <MessageBlock
                  key={selected.id}
                  projectId={projectId}
                  productId={selected.id}
                  productName={selected.name}
                />
                <ProductPlan
                  key={`plan-${selected.id}`}
                  projectId={projectId}
                  productId={selected.id}
                />
                <Card className='px-6 py-6'>
                  <p className='text-sm text-ink-muted'>{t(`${k}.notBuilt`)}</p>
                </Card>
              </div>
            )
          }
        </ProductPicker>
      </section>
      <MarketingCalendarBlock projectId={projectId} />
    </div>
  );
}

/** «Контент-план · Продукт/Услуга» and its visualization for the selected product; each product's plan keeps its own
 * «Приоритеты продвижения» (legacy keys the view setting by project and product). */
function ProductPlan({
  projectId,
  productId,
}: {
  projectId: string;
  productId: string;
}) {
  const [priority, setPriority] = useState<PlanPriority>('base');
  const scope = { projectId, productId };
  return (
    <>
      <ContentPlanBlock
        scope={scope}
        priority={priority}
        onPriority={setPriority}
      />
      <VisualizationBlock
        scope={scope}
        priority={priority}
        onPriority={setPriority}
      />
    </>
  );
}
