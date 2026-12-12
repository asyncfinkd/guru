// Shared header + gate sidebar for the README mockups. <body data-gate="2" data-crumb="…">
const GATES = [
  ['0', 'Точка отсчёта', 9, 89],
  ['1', 'Аналитика', 18, 72],
  ['2', 'Готовность к трафику', 14, 64],
  ['3', 'Реализация', 19, 41],
  ['4', 'Оценка и оптимизация', 6, 58],
  ['5', 'Стратегия и прогнозирование', 5, 50],
  ['6', 'Отчёты и журнал', 7, 29],
];
const STEPS = {
  0: [
    ['f', 'Базовые сведения · Компания'],
    ['f', 'Цель и бизнес-модель · Компания'],
    ['f', 'Каталог: 3 категории, 12 позиций'],
    ['w', 'Фундамент ключевых слов · Компания'],
  ],
  2: [
    ['f', 'Яндекс Метрика · счётчик'],
    ['f', 'Яндекс Метрика · конверсионная цель'],
    ['w', 'Яндекс Вебмастер · Компания'],
    ['p', 'CRM и учёт заявок · Компания'],
    ['', 'Cookie-баннер с согласием'],
  ],
  3: [
    ['f', 'Что мы доносим до клиента'],
    ['f', 'Яндекс Директ · Поиск'],
    ['w', 'Яндекс Директ · РСЯ'],
    ['', 'Таргет · VK Реклама'],
  ],
  4: [
    ['f', 'Настройка отчётности'],
    ['f', 'Импорт данных и снимки периодов'],
    ['f', 'Рекламная оценка'],
    ['w', 'Связка с бизнесом'],
    ['w', 'Финансовая оценка'],
    ['', 'Журнал изменений'],
  ],
  5: [
    ['f', 'Aware · Узнал'],
    ['f', 'Appeal · Понравился'],
    ['w', 'Ask · Изучает'],
    ['w', 'Act · Покупает'],
    ['', 'Advocate · Рекомендует'],
  ],
};
const b = document.body;
const active = b.dataset.gate;
const header = `<div class="hdr">
  <div class="logo"><i>Г</i>ГУРУ</div>
  <div class="crumb">/ <span>Проекты</span> / <b>Обжарка «Северное зерно»</b> ${b.dataset.crumb ? '/ <span>' + b.dataset.crumb + '</span>' : ''}</div>
  <div class="sp"></div>
  <span class="pill">Продукт: <b style="color:var(--ink);font-weight:600">Эспрессо-смесь «Полярная» · 1 кг</b> ▾</span>
  <span class="pill">◐ Тема</span>
  <div class="avatar">АК</div></div>`;
const side = `<aside class="side"><h6>Ворота методологии</h6>${GATES.map(
  ([n, name, k, x]) => `
  <div class="gate ${n === active ? 'on' : ''}">
    <div class="t"><span>${n}. ${name}</span><span>${n === active ? '▾' : '›'}</span></div>
    <div class="m num">${k} блоков, прогресс ${x}%</div>
    <div class="bar"><b style="width:${x}%"></b></div>
    ${n === active && STEPS[n] ? `<div class="steps">${STEPS[n].map(([s, t]) => `<div><i class="dot ${s}"></i>${t}</div>`).join('')}</div>` : ''}
  </div>`,
).join('')}</aside>`;
const main = b.innerHTML;
b.innerHTML =
  header + `<div class="app">${side}<main class="main">${main}</main></div>`;
