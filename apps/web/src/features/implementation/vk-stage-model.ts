import type { TFunction } from 'i18next';
import type { VkAdsOption } from '@guru/api-client';
import { vk } from './vk-query';

/** «Основной · Заказать» for a CTA, the value otherwise. */
export const optionLabel = (t: TFunction, o: VkAdsOption) =>
  o.role ? `${t(`${vk}.cta.${o.role}`)} · ${o.value}` : o.value;
