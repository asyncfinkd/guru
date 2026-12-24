// Shared fixture of the G01Ad checks: two portraits which are linked to Gate 0
// segments (with and without an offer), one with its own offer text, and an
// approved second version of a company offer.

export const OFFER = {
  rational: 'Готово за две недели; без предоплаты',
  irrational: 'Спокойствие перед свадьбой',
  social: '',
  unified: 'Платье по фигуре к вашей дате',
  cta_primary: 'Записаться на примерку',
  cta_secondary: '',
  cta_alternative: 'Задать вопрос',
};

/** `call(path, method, data, version)` is a signed-in API request. */
export async function seedSegments(call, root) {
  const segments = [];
  for (const body of [
    {
      name: 'Невесты',
      demographics: 'Женщины 25–35',
      geography: 'Москва и область',
    },
    { name: 'Мамы невест' },
    { name: 'Подруги' },
    {},
  ])
    segments.push((await call(root + '/segments', 'POST', body)).id);
  const offer = await call(root + '/offers', 'POST');
  await call(
    `${root}/offers/${offer.id}`,
    'PATCH',
    { ...OFFER, segment_id: segments[0] },
    offer.version,
  );
  return { segments, offer: offer.id };
}

export async function seedPortraits(call, root, { segments }) {
  const audience = root + '/target-audience';
  const add = async (company_segment_id = null) => {
    const next = await call(audience + '/segments', 'POST', {
      company_segment_id,
    });
    return company_segment_id
      ? next.segments.find((s) => s.company_segment_id === company_segment_id)
          .id
      : next.segments.at(-1).id;
  };
  const set = async (id, fields) => {
    for (const [field, value] of Object.entries(fields))
      await call(`${audience}/segments/${id}`, 'PATCH', { field, value });
  };
  const brides = await add();
  await set(brides, {
    value: 'Свой прежний оффер',
    jtbd: 'Платье без суеты\n платье  без суеты ; Уверенность;Красивые фото',
    problem: 'Мало времени',
    criteria: 'цена\nсроки; отзывы;посадка\nадрес',
  });
  await call(`${audience}/segments/${brides}/link`, 'PUT', {
    company_segment_id: segments[0],
  });
  const own = await add();
  await set(own, { name: 'Гости', value: 'Наряд для гостя\nи аксессуары' });
  const mothers = await add(segments[1]);
  await call(`${audience}/segments/${brides}/approve`, 'POST', {
    field: 'unified',
    value: 'Платье по фигуре точно к вашей дате',
    reason: 'После интервью',
  });
  return [brides, own, mothers];
}
