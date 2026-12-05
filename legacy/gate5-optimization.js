/* Gate 4 (stable gate-5): adapters over the native reports, snapshots, links,
   iterations and shared assistant. No external campaign writes. */
const G5_EVAL_TOOLS = Object.freeze({
  yandex_metrika:['Яндекс','Яндекс Метрика','measurement'],google_analytics:['Google','Google Analytics 4','measurement'],yandex_direct:['Яндекс','Яндекс Директ','paid'],yandex_search:['Яндекс','Директ · Поиск','paid'],yandex_rsya:['Яндекс','Директ · РСЯ','paid'],yandex_organic:['Яндекс','Органический поиск','organic'],
  google_search:['Google','Google Ads · Search','paid'],google_display:['Google','Google Ads · Display','paid'],google_organic:['Google','Органический поиск','organic'],
  youtube_content:['Google','YouTube · Контент','organic'],youtube_video:['Google','YouTube · Видеореклама','paid'],
  meta_ads:['Meta','Meta Ads','paid'],instagram_content:['Meta','Instagram · Контент','organic'],facebook_content:['Meta','Facebook · Контент','organic'],
  vk_ads:['ВКонтакте','VK Реклама','paid'],vk_content:['ВКонтакте','Контент сообщества','organic'],
  telegram_ads:['Telegram','Telegram Ads','paid'],telegram_seeding:['Telegram','Посевы','paid'],telegram_content:['Telegram','Контент канала','organic'],
  email:['Email-рассылка','Рассылки','owned'],site:['Сайт и контент','Сайт и контент','owned'],pr:['PR','Публикации','earned'],yandex_business:['Яндекс','Яндекс Бизнес / Карты / Отзывы','owned'],google_business:['Google','Google Business Profile','owned'],articles_cases:['Сайт и контент','Статьи / кейсы','owned'],online_chat:['Сайт и контент','Онлайн-чат','owned'],online_payment:['Сайт и контент','Онлайн-оплата','owned'],abandoned_cart:['Email-рассылка','Письма о брошенной корзине','owned'],review_collection:['Яндекс','Сбор отзывов','owned'],referral:['Удержание и рекомендации','Реферальная программа','owned'],loyalty:['Удержание и рекомендации','Программа лояльности','owned'],crm:['Удержание и рекомендации','Удержание','owned'],other:['Другие направления','Другой инструмент','other'],
});
const G5_EVAL_METRICS = Object.freeze({impressions:'Показы',reach:'Охват',clicks:'Клики',visits:'Визиты',conversions:'Конверсии',spend:'Расход',orders:'Заказы / продажи',actualRevenue:'Выручка',margin:'Маржа, %',sent:'Отправлено',delivered:'Доставлено',opens:'Открытия',unsubscribes:'Отписки',bounces:'Недоставлено',views:'Просмотры',likes:'Реакции',comments:'Комментарии',shares:'Репосты',calls:'Звонки',routes:'Построения маршрута'});
const G5_EVAL_ALIASES = {
  date:['date','дата','день','дата заказа'],campaignId:['campaign id','id кампании','№ кампании','номер кампании','№ компании','id campaign','publication id','post id','page','страница','id публикации','url'],campaignName:['campaign name','название кампании','кампания','название'],
  groupId:['ad group id','group id','id группы','№ группы','номер группы','id group'],adId:['ad id','id объявления','№ объявления','номер объявления','id ad'],query:['search query','search term','поисковый запрос','запрос'],placement:['название площадки','placement','площадка','условие показа','место размещения','ключевая фраза','фраза','keyword','condition'],
  impressions:['impressions','показы'],reach:['reach','охват'],clicks:['clicks','клики'],visits:['visits','sessions','визиты','сеансы'],conversions:['conversions','конверсии','leads','лиды','заявки','purchases','покупки'],
  position:['position','average position','avg position','позиция','средняя позиция','ср. позиция'],ctr:['ctr','ctr %','ctr, %'],spend:['cost','spend','расход','расходы','затраты','расход всего','total cost','total spend'],orders:['оплаченные продажи','оплаченные заказы','paid orders','заказы','orders','количество заказов'],actualRevenue:['revenue','выручка','доход','сумма заказа','сумма заказов'],margin:['margin','маржа','маржинальность'],
  productId:['product id','product_id','id продукта','id товара'],currency:['currency','валюта'],timeZone:['timezone','time zone','часовой пояс'],accountId:['account id','account_id','id кабинета','аккаунт'],campaignType:['campaign type','тип кампании'],tool:['tool','instrument','инструмент'],platform:['platform','платформа'],
  sent:['sent','отправлено'],delivered:['delivered','доставлено'],opens:['opens','unique opens','открытия'],unsubscribes:['unsubscribes','отписки'],bounces:['bounces','недоставлено'],views:['views','просмотры'],likes:['likes','reactions','реакции','лайки'],comments:['comments','комментарии'],shares:['shares','репосты'],calls:['calls','звонки'],routes:['routes','маршруты'],companyId:['company id','project id','company_id','project_id'],periodStart:['period start','periodstart','начало периода'],periodEnd:['period end','periodend','конец периода'],
};
function g5EvalText(value){return String(value??'').trim();}
function g5EvalStable(value){if(Array.isArray(value))return JSON.stringify(value.map(x=>JSON.parse(g5EvalStable(x))));if(value&&typeof value==='object')return JSON.stringify(Object.fromEntries(Object.keys(value).sort().map(k=>[k,JSON.parse(g5EvalStable(value[k]))])));return JSON.stringify(value??null);}
function g5EvalNumber(value){if(value===null||value===undefined||/^(?:[-–—−])?$/.test(g5EvalText(value)))return null;const text=g5EvalText(value).replace(/[\s\u00a0]/g,'').replace(',','.').replace(/(?:₽|руб\.?|%)$/i,'');if(!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)$/.test(text))throw Error(`Не число: ${g5EvalText(value)}`);const n=Number(text);if(!Number.isFinite(n)||n<0)throw Error('Нужны конечные неотрицательные показатели');return n;}
function g5EvalDate(value){const text=g5EvalText(value);const m=text.match(/^(\d{2})[./](\d{2})[./](\d{4})$/);const iso=m?`${m[3]}-${m[2]}-${m[1]}`:text.slice(0,10);const date=new Date(iso+'T00:00:00Z');return /^\d{4}-\d\d-\d\d$/.test(iso)&&Number.isFinite(date.getTime())&&date.toISOString().slice(0,10)===iso?iso:'';}
function g5EvalTool(text){const t=g5EvalText(text).toLowerCase();if(G5_EVAL_TOOLS[t])return t;if(/метрик|metrika/.test(t))return 'yandex_metrika';if(/google.*analytics|ga4/.test(t))return 'google_analytics';if(/google.*ads/.test(t)&&!/search|поиск|display|медий/.test(t))return '';if(/яндекс|yandex/.test(t)&&/бизнес|карт|отзыв|business|maps/.test(t))return 'yandex_business';if(/google.*business/.test(t))return 'google_business';return /youtube/.test(t)?(/pre.?roll|ads|платн|реклам/.test(t)?'youtube_video':'youtube_content'):/google.*(?:search|поиск)/.test(t)?'google_search':/google.*(?:display|медий)/.test(t)?'google_display':/google|search console/.test(t)?'google_organic':/яндекс|yandex/.test(t)?(/рся|rsya/.test(t)?'yandex_rsya':/директ|direct|платн|реклам/.test(t)?(/поиск|search/.test(t)?'yandex_search':'yandex_direct'):'yandex_organic'):/meta.*ads|facebook.*ads/.test(t)?'meta_ads':/instagram|инстаграм/.test(t)?'instagram_content':/facebook/.test(t)?'facebook_content':/vk|вконтакте|вк\b/.test(t)?(/ads|реклам/.test(t)?'vk_ads':'vk_content'):/telegram|телеграм/.test(t)?(/посев/.test(t)?'telegram_seeding':/ads/.test(t)?'telegram_ads':'telegram_content'):/email|e-mail|рассыл/.test(t)?'email':/\bpr\b|публикац/.test(t)?'pr':'';}
function g5EvalHeader(value){return g5EvalText(value).toLowerCase().replace(/ё/g,'е').replace(/["«»]/g,'').replace(/(?:\s*[,()]?\s*(?:руб\.?|₽|rub|usd|eur)\s*\)?)$/i,'').replace(/[.,;:()]/g,' ').replace(/\s+/g,' ').trim();}
function g5EvalColumns(row){const headers=(row||[]).map(g5EvalHeader);const map=Object.fromEntries(Object.entries(G5_EVAL_ALIASES).map(([key,names])=>[key,headers.findIndex(h=>names.map(g5EvalHeader).includes(h))]));const conversions=headers.map((h,i)=>({h,i})).filter(({h})=>/конверс|conversions|лиды|leads/.test(h)&&!/%|cpa|цена|стоимость|rate/.test(h));if(map.conversions<0&&conversions.length===1)map.conversions=conversions[0].i;map.ambiguousConversions=conversions.length>1;return map;}
function g5EvalBeforePeriod(createdAt,start,timeZone){const date=new Date(createdAt);if(!Number.isFinite(date.getTime())||!start||!timeZone)return false;try{const parts=Object.fromEntries(new Intl.DateTimeFormat('en-CA',{timeZone,year:'numeric',month:'2-digit',day:'2-digit'}).formatToParts(date).map(p=>[p.type,p.value]));return `${parts.year}-${parts.month}-${parts.day}`<start;}catch{return false;}}
function g5EvalPlatformEvidence(text){
  const t=g5EvalText(text).toLowerCase();const tool=g5EvalTool(t);if(G5_EVAL_TOOLS[t])return G5_EVAL_TOOLS[t][0];
  return /яндекс|yandex|метрика|metrika/.test(t)?'Яндекс':/google|youtube|search console|ga4/.test(t)?'Google':/vk|вконтакте/.test(t)?'ВКонтакте':/meta|facebook|instagram/.test(t)?'Meta':/telegram|телеграм/.test(t)?'Telegram':G5_EVAL_TOOLS[tool]?.[0]||'';
}
function g5DirectPreamble(source, headers, columns) {
  const values = source.flat().map(g5EvalText);
  const title = values.find(value => /^отч[её]т\s*:/iu.test(value));
  const client = values.find(value => /^клиент\s*:/iu.test(value));
  if (!title || !client || columns.campaignId < 0) return null;
  const rubles = columns.spend >= 0 && /₽|руб\.?$/iu.test(g5EvalText(headers[columns.spend]));
  const period = values.find(value => /^период\s*:/iu.test(value));
  const dates = period?.match(/\d{2}\.\d{2}\.\d{4}|\d{4}-\d{2}-\d{2}/g) || [];
  const login = client.match(/\(([a-z\d][a-z\d._-]*)\)\s*$/i)?.[1] || "";
  const inferred = columns.query >= 0 || /размещени[ея] в поиске/iu.test(title) ? "yandex_search" :
    /(?:^|[\\s:])рся(?:$|[\\s,.])|рекламн\S* сет[ьи] яндекса/iu.test(title) ? "yandex_rsya" : "";
  const datesValid = dates.length === 2 && g5EvalDate(dates[0]) && g5EvalDate(dates[1]);
  const readSetting = label => values.find(value => label.test(value))?.replace(/^[^:]+:\s*/u, '') || '';
  return { title, client, login, currency: rubles ? "RUB" : "", tool: inferred,
    timeZone:readSetting(/^часовой пояс\s*:/iu), attributionModel:readSetting(/^(?:модель )?атрибуци[яи]\s*:/iu),
    conversionDefinition:readSetting(/^цел[ьи]\s*:/iu), vatMode:readSetting(/^(?:режим )?ндс\s*:/iu),
    coverage:readSetting(/^(?:фильтры отч[её]та|отбор)\s*:/iu),
    from: datesValid ? g5EvalDate(dates[0]) : "", to: datesValid ? g5EvalDate(dates[1]) : "" };
}

const G5_DIRECT_EXTRA_METRICS = {
  directRevenue: ["Доход", "Revenue"], directOrders:["Заказы","Оплаченные заказы","Orders"], directProfit: ["Прибыль", "PurchaseProfit"],
  directRoi: ["ROI"], directDrr: ["ДРР, %", "ДРР"], bounceRate: ["Отказы, %", "Отказы"],
  directCr: ["CR, %", "CR"], directCpa: ["CPA"], directCpc: ["CPC"],
};

function g5EvalParse(fileName,sheets){
  const metricNames = Object.keys(G5_EVAL_METRICS);
  const headerIndex=rows=>{
    const scan=rows.slice(0,40);
    const first=scan.findIndex(row=>{const columns=g5EvalColumns(row);return metricNames.some(key=>columns[key]>=0);});
    if(first<0)return -1;
    const campaignHeader=scan.findIndex(row=>{
      const columns=g5EvalColumns(row);
      return columns.campaignId>=0&&metricNames.some(key=>columns[key]>=0);
    });
    if(campaignHeader<=first)return first;
    const values=scan.slice(0,campaignHeader).flat().map(g5EvalText);
    const direct=values.some(value=>/^клиент\s*:/iu.test(value))&&values.some(value=>/^отч[её]т\s*:/iu.test(value));
    // “Цель: Лиды” in the preamble is not the metrics table. Without a
    // campaign header keep the generic CSV/XLSX path (e.g. CRM receipts).
    return direct?campaignHeader:first;
  };
  const candidates = Object.entries(sheets).filter(([,rows]) => headerIndex(rows)>=0);
  if (candidates.length > 1) throw Error('Несколько листов показателей: сохраните нужный лист отдельно, чтобы не смешать срезы.');
  const [sheetName, source] = candidates[0] || Object.entries(sheets)[0] || ["", []];
  const hi = headerIndex(source);
  if (hi < 0) throw Error('Не найдены заголовки показателей. Используйте CSV/XLSX со строкой заголовков.');
  const headers = source[hi].map(g5EvalText);
  const normalizedHeaders = headers.map(g5EvalHeader);
  const columns = g5EvalColumns(headers);
  const direct = g5DirectPreamble(source.slice(0, hi), headers, columns);
  // Revenue attributed by Direct is not payment evidence from a store or CRM.
  if (direct) columns.actualRevenue=columns.orders=-1;
  const extras = Object.fromEntries(Object.entries(G5_DIRECT_EXTRA_METRICS).map(([key, names]) =>
    [key, normalizedHeaders.findIndex(name => names.map(g5EvalHeader).includes(name))]));
  const cell = (row, key) => g5EvalText(row[columns[key]]);
  const numeric = (row, col, key) => {
    if (col < 0) return null;
    const value = g5EvalText(row[col]);
    if ((key === 'directRoi' || key === 'directProfit') && /^-\s*\d/u.test(value)) {
      return -g5EvalNumber(value.slice(1));
    }
    return g5EvalNumber(value);
  };
  const metricColumns = new Set([...metricNames, 'position', 'ctr'].map(key => columns[key]));
  if (direct) Object.values(extras).forEach(col => metricColumns.add(col));
  const isDimension = (header, i) => header && !metricColumns.has(i) && !/^(?:ctr|cr|cpa|cpc|взвешенный ctr|ср[. ]|средн)/i.test(header);
  const records = [], totals = [], errors = [];
  if (columns.ambiguousConversions) errors.push('В файле несколько определений конверсии. Сохраните выбранную цель отдельно; остальные исходные показатели не подменяются.');
  for (let i = hi + 1; i < source.length; i++) {
    const row = source[i] || [];
    const lead = row.find(value => g5EvalText(value));
    if (lead === undefined) continue;
    const isTotal = /^(?:итого|total)(?:\s*[:.]\s*)?$/iu.test(g5EvalText(lead));
    if (isTotal && !direct) continue;
    try {
      const values = Object.fromEntries(metricNames.map(key => [key, numeric(row, columns[key])]));
      if (Object.values(values).every(value => value === null) && !(direct && (isTotal || cell(row,'campaignId')))) continue;
      const metrics = direct ? Object.fromEntries(Object.entries(extras).map(([key, col]) => [key, numeric(row, col, key)])) : {};
      const sourceFields = Object.fromEntries(headers.flatMap((header, j) => header ? [[header,row[j] ?? '']] : []));
      const sourceCells=direct?{sourceCells:headers.map((_,j)=>row[j]??'')}:{};
      if (isTotal) {
        totals.push({ sourceRow: i + 1, ...values, ...metrics, ctr: numeric(row, columns.ctr), sourceFields,...sourceCells });
        continue;
      }
      const date = cell(row, 'date');
      if (date && !g5EvalDate(date)) throw Error('Некорректная дата');
      if (values.margin !== null && values.margin > 100) throw Error('Маржа должна быть от 0 до 100%');
      records.push({campaignId:cell(row,'campaignId'),campaignName:cell(row,'campaignName'),groupId:cell(row,'groupId'),
        adId:cell(row,'adId'),query:cell(row,'query'),conditionName:cell(row,'placement'),date:g5EvalDate(date),
        productId:cell(row,'productId'),...values,...metrics,sourceRow:i+1,position:numeric(row,columns.position),
        ctr:numeric(row,columns.ctr),sourceFields,...sourceCells,
        dimensions:Object.fromEntries(headers.flatMap((header,j) => isDimension(header,j) ? [[header,row[j] ?? '']] : []))});
    } catch (error) {
      errors.push(`Строка${i+1}: ${error.message}`);
    }
  }
  if (!records.length && !errors.length) throw Error('В файле нет показателей, включая подтверждённые нули.');
  const unique = key => [...new Set(source.slice(hi+1).map(row => cell(row,key)).filter(Boolean))];
  const first = key => unique(key).length === 1 ? unique(key)[0] : '';
  for (const key of ['campaignType','tool','platform','accountId','currency','timeZone','periodStart','periodEnd','companyId'])
    if (unique(key).length > 1) errors.push('В файле несколько значений '+key+'. Разделите несовместимые источники и периоды перед импортом.');
  const dates = records.map(row => row.date).filter(Boolean).sort();
  const preamble = source.slice(0,hi).flat().map(g5EvalText).join(' ');
  const tool = direct?.tool || g5EvalTool(first('tool') || first('platform') || preamble);
  const conversionHeader = g5EvalText(headers[columns.conversions]);
  const hasScope = !direct && first('productId');
  const meta = {campaignType:first('campaignType'),tool,accountId:first('accountId') || direct?.login || '',
    currency:first('currency').toUpperCase() || direct?.currency || '',timeZone:first('timeZone') || direct?.timeZone || '',
    periodStart:g5EvalDate(first('periodStart')) || direct?.from || dates[0] || '',
    periodEnd:g5EvalDate(first('periodEnd')) || direct?.to || dates.at(-1) || '',
    productId:hasScope || '', scope:hasScope ? 'product' : 'company',objectId:'',campaignMappings:{},
    conversionDefinition:direct?.conversionDefinition || (direct && /^конверсии$/iu.test(conversionHeader) ? '' : conversionHeader),
    ...(direct ? {attributionModel:direct.attributionModel,vatMode:direct.vatMode,coverage:direct.coverage} : {}),
    conversionKind:/^(?:leads|лиды|заявки)$/i.test(conversionHeader)?'lead':'',source:fileName,
    detectedTool:direct ? direct.tool : g5EvalTool(first('tool') || preamble),
    detectedPlatform:direct ? 'Яндекс' : g5EvalPlatformEvidence(first('platform') || first('tool') || preamble),
    salesDefinition:/paid|оплачен/.test(g5EvalText(headers[columns.orders]).toLowerCase())?'paid_sales':'orders',
    companyId:first('companyId'),confirmed:false};
  const siteColumn=normalizedHeaders.some(name=>['название площадки','площадка','placement'].includes(name));
  const shorthand = direct && columns.placement>=0 && !siteColumn;
  const type = (columns.orders>=0||columns.actualRevenue>=0)&&![columns.impressions,columns.clicks,columns.spend,columns.visits].some(i=>i>=0)
    ? 'business' : columns.query>=0 ? 'query' : columns.placement>=0 && !shorthand ? 'placement' : 'perf';
  return {type,typeLabel:'Отчёт по показателям',fileName,records,meta:{from:meta.periodStart,to:meta.periodEnd},
    counts:{rows:records.length,campaigns:new Set(records.map(row=>row.campaignId).filter(Boolean)).size},
    evaluationV1:meta,errors,sourceColumns:headers,
    ...(direct ? { directReportV1: {...direct, sheetName, headerRow:hi+1, preamble:source.slice(0,hi),totals,
      dimensions:headers.filter(isDimension), kind:type==='query' ? 'queries' : type==='placement' ? 'sites' :
        direct.tool==='yandex_search' ? 'search' : direct.tool==='yandex_rsya' ? 'rsya' :
        /перф[оё]р?манс.кампани/iu.test(direct.title) ? 'summary' : 'unknown'} } : {})};
}
function g5EvalFamily(tool){return /^yandex_(?:direct|search|rsya)$/.test(tool)?'yandex_direct':tool;}
function g5EvalToolMatches(actual,selected){return !selected||actual===selected||selected==='yandex_direct'&&g5EvalFamily(actual)===selected;}
let g5EvalEntry=null;
let g5EvalView=null;
function g5EvalEntryPayload(payload,e=g5EvalEntry){
  if(!e)return payload;
  payload.entryContext={...e};
  if(payload.evaluationV1&&!payload.evaluationV1.tool)payload.evaluationV1.tool=e.tool;
  const c=payload.evaluationV1;
  if(c&&!c.periodStart&&!c.periodEnd&&g5EvalDate(e.periodStart)&&g5EvalDate(e.periodEnd)&&e.periodStart<=e.periodEnd){c.periodStart=e.periodStart;c.periodEnd=e.periodEnd;payload.meta={...payload.meta,from:c.periodStart,to:c.periodEnd};payload.contextPeriod=true;}
  if(c&&e.scope==='product'&&!c.productId&&c.accountId&&(!e.accountId||c.accountId===e.accountId)&&g5EvalToolMatches(c.tool,e.tool)){
    const rows=payload.records||[];
    const known=rows.length&&rows.every(r=>{
      const external=r.campaignId||c.objectId;if(!external||r.productId&&r.productId!==e.productId)return false;
      const matches=(state.gate5?.campaignRegistry||[]).filter(x=>String(x.cabinetId)===String(external)&&x.evaluation?.accountId===c.accountId&&g5EvalFamily(x.evaluation.tool)===g5EvalFamily(c.tool));
      const campaign=matches.length===1?matches[0]:null,ids=[campaign?.product_id,campaign?.productId].filter(Boolean);
      return campaign&&(!e.campaignId||campaign.id===e.campaignId)&&ids.length&&ids.every(id=>id===e.productId);
    });
    if(known&&guruV194Product(e.productId,state)){c.scope='product';c.productId=e.productId;payload.contextAttribution=true;}
  }
  return payload;
}
function g5EvalProvenanceIssues(payload){
  const c=payload.evaluationV1;if(!c||!G5_EVAL_TOOLS[c.tool])return [];
  if(c.detectedPlatform&&c.detectedPlatform!==G5_EVAL_TOOLS[c.tool][0])return ['Платформа отчёта не соответствует выбранному инструменту; исходная принадлежность не изменяется.'];
  if(c.detectedTool&&c.detectedTool!==c.tool&&!(c.detectedTool==='yandex_direct'&&g5EvalFamily(c.tool)==='yandex_direct'))return ['Распознанный инструмент источника не соответствует выбранному инструменту. Уточнение не может переназначить подтверждённый источник.'];
  return [];
}
function g5EvalEntryIssues(payload){
  const e=payload.entryContext,c=payload.evaluationV1;if(!e)return [];
  if(!c)return e.tool!=='yandex_direct'?['Структура Директа не соответствует выбранному инструменту. Откройте подраздел «Яндекс Директ · кампании и все места показа».']:[];
  const issues=[];
  if(c.detectedTool&&!g5EvalToolMatches(c.detectedTool,e.tool)||!g5EvalToolMatches(c.tool,e.tool))issues.push('Отчёт не соответствует выбранному инструменту. Выберите соответствующий подраздел; источник не переназначен.');
  if(e.scope==='product'&&(c.scope!=='product'||c.productId!==e.productId))issues.push('Для подраздела продукта подтвердите принадлежность по product_id в файле или явной связи. Выбор продукта сам по себе не подтверждает кампанию; неатрибутированные данные загружайте в соответствующий инструмент уровня «Компания».');
  return issues;
}
function g5EvalIssues(payload,workspace=state){
  const c=payload.evaluationV1||{},issues=[...(payload.errors||[]),...g5EvalEntryIssues(payload),...g5EvalProvenanceIssues(payload)];if(!G5_EVAL_TOOLS[c.tool])issues.push('Выберите инструмент: платформа не определяется по одному имени файла.');if(!c.accountId)issues.push('Укажите ID кабинета/счётчика/канала источника.');if(((payload.records||[]).some(r=>r.spend!==null&&r.spend!==undefined||r.actualRevenue!==null&&r.actualRevenue!==undefined)||c.currency)&&!/^[A-Z]{3}$/.test(c.currency||''))issues.push('Укажите валюту ISO (RUB, USD и т.д.).');if(c.timeZone||!payload.searchTemplateV1)try{if(!c.timeZone)throw Error();new Intl.DateTimeFormat('ru',{timeZone:c.timeZone});}catch{issues.push('Укажите часовой пояс IANA, например Europe/Moscow.');}
  if(!g5EvalDate(c.periodStart)||!g5EvalDate(c.periodEnd)||c.periodStart>c.periodEnd)issues.push('Подтвердите корректный отчётный период.');
  if(c.companyId&&c.companyId!==workspace.project?.id)issues.push('ID компании в отчёте не совпадает с текущим проектом.');if(!payload.directReportV1&&(payload.records||[]).some(r=>r.conversions!==null&&r.conversions!==undefined)&&!c.conversionDefinition)issues.push('Уточните определение конверсии.');
  const direct = payload.directReportV1;
  if (direct?.login && c.accountId !== direct.login) issues.push('Логин не совпадает с логином в шапке отчёта.');
  if (direct?.from && (c.periodStart !== direct.from || c.periodEnd !== direct.to)) issues.push('Период импорта должен совпадать с периодом выгрузки.');
  if (direct?.currency && c.currency !== direct.currency) issues.push('Валюта должна совпадать с валютой выгрузки.');
  const productIds=new Set((workspace.project?.catalogItemsV189||[]).map(p=>p.id));if(c.scope==='product'&&!productIds.has(c.productId))issues.push('Выберите существующий product_id; сходство имени не подтверждает принадлежность.');
  for(const row of payload.records||[]){if(!row.campaignId&&!c.objectId)issues.push(`Строка${row.sourceRow}: нет ID кампании/публикации. Укажите ID объекта источника.`);if(row.date&&(row.date<c.periodStart||row.date>c.periodEnd))issues.push(`Строка${row.sourceRow}: дата за пределами периода.`);const legacy=(workspace.gate5?.campaignRegistry||[]).filter(x=>!x.sourceKey&&x.cabinetId===(row.campaignId||c.objectId));if(legacy.length&&!legacy.some(x=>x.id===c.campaignMappings?.[row.campaignId||c.objectId]))issues.push('ID '+(row.campaignId||c.objectId)+' уже существует без подтверждённого кабинета/инструмента. Подтвердите связь с прежним внутренним ID в предпросмотре.');if(row.productId&&(!productIds.has(row.productId)||c.scope==='product'&&row.productId!==c.productId))issues.push(`Строка${row.sourceRow}: product_id не соответствует подтверждённой принадлежности.`);}
  const ids=g5EvalEntityIds(payload);for(const doc of workspace.gate5?.yandexDirect?.imports||[]){if(!doc.supersededBy&&doc.evaluationAxis===g5EvalImportAxis(payload)&&doc.entityIds?.some(id=>ids.includes(id))&&g5EvalStable(doc.entityIds)!==g5EvalStable(ids))issues.push('Набор ID частично пересекается с прежним отчётом. Для обновления используйте тот же набор кампаний или отдельный непересекающийся период; прежние данные не заменены.');}
  if(!c.confirmed)issues.push('Подтвердите источник, определения показателей и принадлежность перед импортом.');return [...new Set(issues)];
}
function g5EvalImportAxis(payload){
  const c=payload.evaluationV1;
  const axis=[c.tool,c.accountId,payload.type,c.periodStart,c.periodEnd,c.currency,c.timeZone,c.conversionDefinition,c.conversionKind||''];
  if(payload.directReportV1||c.attributionModel||c.vatMode) axis.push(c.attributionModel||'',c.vatMode||'',c.coverage||'',payload.directReportV1?.kind||'',
    payload.directReportV1?.dimensions.map(g5EvalHeader).sort()||[]);
  if(c.directCompanyAnalysis)axis.push('direct-company');
  if(payload.searchTemplateV1&&!c.coverage)axis.push('search-template-without-export-filters');
  return g5EvalStable(axis);
}
function g5EvalEntityIds(payload){return [...new Set((payload.records||[]).map(r=>r.campaignId||payload.evaluationV1.objectId))].sort();}
function g5EvalImportKey(payload){return g5EvalStable([g5EvalImportAxis(payload),g5EvalEntityIds(payload)]);}
function g5EvalDuplicates(payload,workspace=state){if(!payload?.evaluationV1)return[];const key=g5EvalImportKey(payload);return(workspace.gate5?.yandexDirect?.imports||[]).filter(doc=>doc.evaluationKey===key&&!doc.supersededBy);}
function g5EvalBase(workspace=state){const blank=typeof gate5BlankState==='function'?gate5BlankState():{};const old=structuredClone(workspace.gate5||{});return {...blank,...old,reports:{perf:[],query:[],placement:[],...(old.reports||{})},yandexDirect:{imports:[],...(old.yandexDirect||{})},campaignRegistry:old.campaignRegistry||[],periodSnapshots:old.periodSnapshots||[],links:old.links||[],iterations:old.iterations||[]};}
function g5EvalImport(payload,mode='skip',workspace=state){
  const issues=g5EvalIssues(payload,workspace);if(issues.length)throw Error(issues.join('\n'));const g5=g5EvalBase(workspace),c=structuredClone(payload.evaluationV1),key=g5EvalImportKey(payload),duplicates=g5EvalDuplicates(payload,workspace);
  const normalized=[...payload.records].sort(payload.searchTemplateV1?(a,b)=>a.sourceRow-b.sourceRow:(a,b)=>g5EvalStable(a).localeCompare(g5EvalStable(b)));if(!payload.searchTemplateV1&&duplicates.some(d=>g5EvalStable(d.sourceRecords)===g5EvalStable(normalized)&&g5EvalStable(d.directReportV1)===g5EvalStable(payload.directReportV1)))return{skipped:true,unchanged:true,changes:0};if(duplicates.length&&mode!=='update')return{skipped:true,changes:0};
  if(duplicates.length&&payload.directReportV1&&!c.coverage&&!(payload.searchTemplateV1?.revisionConfirmed&&duplicates.every(doc=>doc.searchTemplateV1)))
    throw Error('Для замены укажите охват и настройки отбора. Новый срез с другими фильтрами сохранится отдельно.');
  const now=new Date().toISOString(),id=makeId('g5-import');for(const doc of duplicates){doc;const stored=g5.yandexDirect.imports.find(x=>x.id===doc.id);stored.supersededBy=id;stored.status='Заменён после подтверждения';stored.previousData={reports:Object.fromEntries(Object.entries(g5.reports).map(([k,rows])=>[k,rows.filter(r=>r.importId===doc.id)])),snapshots:g5.periodSnapshots.filter(s=>s.importId===doc.id),links:g5.links.filter(s=>s.importId===doc.id)};for(const k of Object.keys(g5.reports))g5.reports[k]=g5.reports[k].filter(r=>r.importId!==doc.id);g5.periodSnapshots=g5.periodSnapshots.filter(r=>r.importId!==doc.id);g5.links=g5.links.filter(r=>r.importId!==doc.id);}
  const rows=new Map();for(const row of payload.records){const identity=payload.searchTemplateV1?row.sourceRow:g5EvalStable([row.campaignId||c.objectId,row.date,row.groupId,row.adId,row.query,row.conditionName,row.dimensions]);const previous=rows.get(identity);if(previous&&g5EvalStable(Object.fromEntries(Object.keys(G5_EVAL_METRICS).map(k=>[k,previous[k]])))!==g5EvalStable(Object.fromEntries(Object.keys(G5_EVAL_METRICS).map(k=>[k,row[k]]))))throw Error('Несколько различных строк одного среза: добавьте недостающие измерения отчёта.');rows.set(identity,row);}
  const grouped=new Map();for(const row of rows.values()){const external=row.campaignId||c.objectId,sourceKey=g5EvalStable([g5EvalFamily(c.tool),c.accountId,external]);const compatible=g5.campaignRegistry.filter(x=>x.cabinetId===external&&x.evaluation?.accountId===c.accountId&&g5EvalFamily(x.evaluation.tool)===g5EvalFamily(c.tool));if(compatible.length>1)throw Error('Ранее сохранены разные внутренние ID одной кампании. Нужна явная сверка; автоматическое слияние запрещено.');let campaign=compatible[0]||g5.campaignRegistry.find(x=>x.sourceKey===sourceKey)||g5.campaignRegistry.find(x=>!x.sourceKey&&x.id===c.campaignMappings?.[external]&&x.cabinetId===external);const centralized=c.directCompanyAnalysis===true;
    const existingOwner=campaign&&gate5CampaignProductIdV230(campaign)||'';
    const productId=row.productId||(c.scope==='product'?c.productId:'');
    if(campaign&&!centralized&&existingOwner!==productId)throw Error('Изменение атрибуции существующей кампании требует отдельного подтверждённого сопоставления.');if(!campaign){campaign={id:makeId('g5-campaign'),cabinetId:external,name:row.campaignName||external,platform:G5_EVAL_TOOLS[c.tool][0],type:c.campaignType||(g5EvalFamily(c.tool)==='yandex_direct'?'Тип кампании не подтверждён':G5_EVAL_TOOLS[c.tool][1]),sourceKey,product_id:centralized?'':productId,productId:centralized?'':productId,createdAt:now,status:'Импортирована',campaignType:c.campaignType||'',evaluation:{tool:c.tool,accountId:c.accountId}};g5.campaignRegistry.push(campaign);}if(!campaign.sourceKey){campaign.sourceKey=sourceKey;campaign.evaluation={tool:c.tool,accountId:c.accountId};}if(g5EvalFamily(campaign.evaluation?.tool)!==g5EvalFamily(c.tool))throw Error('Одна кампания имеет разные инструменты. Проверьте ID или инструмент отчёта.');if((g5.periodSnapshots||[]).some(s=>s.campaignId===campaign.id&&s.evaluation&&(s.evaluation.currency!==c.currency||s.evaluation.timeZone!==c.timeZone&&(!payload.searchTemplateV1||s.evaluation.timeZone&&c.timeZone))))throw Error('Валюта или часовой пояс кампании отличаются от прежнего источника. Нужна явная нормализация вне импорта.');const stored={...structuredClone(row),campaignId:external,campaignInternalId:campaign.id,product_id:productId,importId:id,sourceFile:payload.fileName,periodStart:c.periodStart,periodEnd:c.periodEnd,evaluation:structuredClone(c)};if(payload.type!=='business')g5.reports[payload.type==='search_placement'?'placement':payload.type].push(stored);const group=grouped.get(campaign.id)||{campaign,rows:[]};group.rows.push(stored);grouped.set(campaign.id,group);}
  for(const {campaign,rows}of grouped.values()){const totals={};for(const metric of Object.keys(G5_EVAL_METRICS)){const values=rows.map(r=>r[metric]);totals[metric]=values.every(v=>v!==null&&v!==undefined)?values.reduce((a,b)=>a+b,0):null;}totals.reach=rows.length===1?rows[0].reach:null;if(!c.directCompanyAnalysis&&(payload.type==='business'||rows.some(r=>r.actualRevenue!==null||r.orders!==null))){const margins=[...new Set(rows.map(r=>r.margin).filter(v=>v!==null))];g5.links.push({id:makeId('g5-business'),campaignId:campaign.id,importId:id,createdAt:now,periodStart:c.periodStart,periodEnd:c.periodEnd,orders:totals.orders,actualRevenue:totals.actualRevenue,margin:margins.length===1?margins[0]:null,leads:totals.conversions,sourceFile:payload.fileName,evaluation:c});}if(payload.type!=='business') g5.periodSnapshots.push({id:makeId('g5-snapshot'),campaignId:campaign.id,importId:id,createdAt:now,periodStart:c.periodStart,periodEnd:c.periodEnd,reportType:payload.type,source:payload.fileName,...totals,evaluation:c});}
  g5.yandexDirect.imports.push({id,importedAt:now,fileName:payload.fileName,type:payload.type,typeLabel:`${G5_EVAL_TOOLS[c.tool][0]} · ${G5_EVAL_TOOLS[c.tool][1]}`,evaluationKey:key,evaluationAxis:g5EvalImportAxis(payload),entityIds:g5EvalEntityIds(payload),evaluation:c,status:duplicates.length?'Обновлён с историей':'Импортирован',sourceRecords:structuredClone(normalized),counts:{rows:rows.size,campaigns:grouped.size},sourceColumns:payload.sourceColumns||[],...(payload.directReportV1?{directReportV1:structuredClone(payload.directReportV1)}:{})});workspace.gate5=g5;return{changes:grouped.size,importId:id,skipped:false};
}
function g5EvalMetric(snapshot,key){if(snapshot.evaluation)return snapshot[key]??null;return Object.prototype.hasOwnProperty.call(snapshot,key)?g5EvalNumber(snapshot[key]):key==='conversions'&&snapshot.leads!==undefined?g5EvalNumber(snapshot.leads):null;}
function g5EvalObservations(workspace=state,productId='',tool=''){
  const g5=workspace.gate5||{};const rows=[];
  for(const campaign of g5.campaignRegistry||[]){if(productId&&gate5CampaignProductIdV230(campaign)!==productId)continue;const source=(g5.periodSnapshots||[]).filter(x=>!x.evaluation?.directCompanyAnalysis&&x.campaignId===campaign.id&&g5EvalToolMatches(x.evaluation?.tool||campaign.evaluation?.tool||g5EvalTool(campaign.platform+' '+campaign.type)||'other',tool));
    const streams=new Map();for(const item of source){const c=item.evaluation;const key=c?g5EvalStable([c.tool,c.currency,c.timeZone,c.conversionDefinition,c.conversionKind||'']):'legacy';const list=streams.get(key)||[];list.push(item);streams.set(key,list);}
    const chosen=[];for(const stream of streams.values()){
      const canonical=g5CanonicalPeriodSnapshots(g5,campaign.id,stream),selected=[];
      for(const item of [...canonical].sort((a,b)=>(GATE5_SNAPSHOT_REPORT_PRIORITY[b.reportType]||0)-(GATE5_SNAPSHOT_REPORT_PRIORITY[a.reportType]||0)||String(b.createdAt).localeCompare(String(a.createdAt)))){if(selected.some(x=>item.periodStart<=x.periodEnd&&item.periodEnd>=x.periodStart))continue;selected.push(item);}chosen.push(...selected);
    }
    for(const snapshot of chosen.filter(s=>s.evaluation?.tool==='yandex_direct'||!chosen.some(t=>t.evaluation?.tool==='yandex_direct'&&s.periodStart===t.periodStart&&s.periodEnd===t.periodEnd&&t.evaluation.currency===s.evaluation?.currency&&t.evaluation.timeZone===s.evaluation?.timeZone&&t.evaluation.conversionDefinition===s.evaluation?.conversionDefinition))){const c=snapshot.evaluation||{},tool=c.tool||campaign.evaluation?.tool||g5EvalTool(campaign.platform+' '+campaign.type)||'other';rows.push({campaign,snapshot,tool,platform:G5_EVAL_TOOLS[tool]?.[0]||campaign.platform||'Другие направления',productId:gate5CampaignProductIdV230(campaign),periodStart:snapshot.periodStart,periodEnd:snapshot.periodEnd,currency:c.currency||'',timeZone:c.timeZone||'',definition:c.conversionDefinition||'',metrics:Object.fromEntries(Object.keys(G5_EVAL_METRICS).map(k=>[k,g5EvalMetric(snapshot,k)])),source:snapshot.source||'',verifiedMetadata:!!snapshot.evaluation});}
  }
  for(const link of g5.links||[]){
    if(!link.evaluation||link.evaluation.directCompanyAnalysis||!g5EvalToolMatches(link.evaluation.tool,tool)||rows.some(o=>o.campaign.id===link.campaignId&&o.periodStart===link.periodStart&&o.periodEnd===link.periodEnd&&o.currency===link.evaluation.currency&&o.timeZone===link.evaluation.timeZone&&o.tool===link.evaluation.tool))continue;
    const campaign=(g5.campaignRegistry||[]).find(c=>c.id===link.campaignId);if(!campaign||productId&&gate5CampaignProductIdV230(campaign)!==productId)continue;
    const newer=(g5.links||[]).some(l=>l!==link&&l.campaignId===link.campaignId&&l.periodStart===link.periodStart&&l.periodEnd===link.periodEnd&&l.evaluation?.currency===link.evaluation.currency&&l.evaluation?.timeZone===link.evaluation.timeZone&&l.evaluation?.tool===link.evaluation.tool&&String(l.createdAt)>String(link.createdAt));if(newer)continue;
    const c=link.evaluation;rows.push({campaign,snapshot:link,tool:c.tool,platform:G5_EVAL_TOOLS[c.tool][0],productId:gate5CampaignProductIdV230(campaign),periodStart:link.periodStart,periodEnd:link.periodEnd,currency:c.currency,timeZone:c.timeZone,definition:c.conversionDefinition,metrics:Object.fromEntries(Object.keys(G5_EVAL_METRICS).map(k=>[k,link[k]??null])),source:link.sourceFile,verifiedMetadata:true});
  }
  return rows;
}
function g5EvalRatio(a,b){return a!==null&&b!==null&&b>0?g5Div(a,b):null;}
function g5EvalFinance(observation,workspace=state){const m=observation.metrics;const link=(workspace.gate5?.links||[]).filter(x=>x.campaignId===observation.campaign.id&&x.periodStart===observation.periodStart&&x.periodEnd===observation.periodEnd&&x.evaluation?.currency===observation.currency&&x.evaluation?.timeZone===observation.timeZone&&x.evaluation?.tool===observation.tool).sort((a,b)=>String(b.createdAt).localeCompare(String(a.createdAt)))[0];const revenue=link?.actualRevenue??null,orders=link?.evaluation?.salesDefinition==='paid_sales'?(link.orders??null):null,margin=link?.margin??null;const gross=revenue!==null&&margin!==null?revenue*margin/100:null;return{revenue,orders,gross,profit:gross!==null&&m.spend!==null?gross-m.spend:null,cpa:g5EvalRatio(m.spend,m.conversions),cac:g5EvalRatio(m.spend,orders),roas:g5EvalRatio(revenue,m.spend),drr:g5EvalRatio(m.spend,revenue),romi:g5EvalRatio(gross!==null&&m.spend!==null?gross-m.spend:null,m.spend)};}
function g5EvalCampaignTools(workspace,campaignId){return new Set((workspace.gate5?.periodSnapshots||[]).filter(s=>s.campaignId===campaignId&&s.evaluation&&!s.evaluation.directCompanyAnalysis).map(s=>s.evaluation.tool));}
function g5EvalForecastScope(row,o,workspace){
  if(row.tool)return row.tool===o.tool;
  const snapshots=(row.sourceSnapshotIds||[]).map(id=>(workspace.gate5?.periodSnapshots||[]).find(s=>s.id===id));
  if(snapshots.length)return snapshots.every(s=>s?.evaluation?.tool===o.tool);
  return g5EvalCampaignTools(workspace,o.campaign.id).size<=1;
}
function g5EvalForecast(observation,workspace=state){const data=workspace.gate8Forecast?.byProduct?.[observation.productId]||workspace.gate8Forecast||{};const history=[...(data.history||[]),...(workspace.gate8WorkbenchV3?.history||[])];return history.filter(row=>row.product_id===observation.productId&&row.campaignId===observation.campaign.id&&row.forecastPeriod?.start===observation.periodStart&&row.forecastPeriod?.end===observation.periodEnd&&g5EvalBeforePeriod(row.createdAt,observation.periodStart,observation.timeZone)&&row.currency===observation.currency&&row.timeZone===observation.timeZone&&row.metricDefinition===observation.definition&&g5EvalForecastScope(row,observation,workspace)).sort((a,b)=>String(b.createdAt).localeCompare(String(a.createdAt)))[0]||null;}
function g5EvalPlan(observation,workspace=state){
  const campaign=observation.campaign,maps=campaign.implementationKeysByTool||{},explicit=Object.hasOwn(maps,observation.tool),key=explicit?maps[observation.tool]:campaign.implementationKey;
  const source=key&&workspace.gate4Production?.campaigns?.[key];
  if(!source)return{key:key||'',source:null,comparable:false,reason:'Нет подтверждённой связи с планом Gate3 по ID кампании и инструменту.'};
  const scopeConfirmed=source.tool?source.tool===observation.tool:explicit||g5EvalCampaignTools(workspace,campaign.id).size<=1;
  const comparable=scopeConfirmed&&source.periodStart===observation.periodStart&&source.periodEnd===observation.periodEnd&&source.currency===observation.currency&&source.timeZone===observation.timeZone&&source.conversionDefinition===observation.definition;
  return{key,source,comparable,reason:comparable?'':scopeConfirmed?'Период, валюта, часовой пояс или определение не совпадают.':'Область плана не подтверждена для этого места показа. Установите отдельную ссылку по инструменту; прежняя ссылка сохранена.'};
}
function g5EvalDeviation(plan,actual){return plan===null||actual===null?{absolute:null,relative:null}:{absolute:actual-plan,relative:plan!==0?(actual-plan)/Math.abs(plan):null};}
function g5EvalDynamics(current,workspace=state){const days=o=>(Date.parse(o.periodEnd)-Date.parse(o.periodStart))/86400000+1;const previous=g5EvalObservations(workspace,current.productId).filter(o=>o.campaign.id===current.campaign.id&&o.periodEnd<current.periodStart&&days(o)===days(current)&&o.currency===current.currency&&o.timeZone===current.timeZone&&o.definition===current.definition&&o.tool===current.tool).sort((a,b)=>b.periodEnd.localeCompare(a.periodEnd))[0];return previous?{periodStart:previous.periodStart,periodEnd:previous.periodEnd,metrics:Object.fromEntries(Object.keys(G5_EVAL_METRICS).map(key=>[key,g5EvalDeviation(previous.metrics[key],current.metrics[key])]))}:null;}
function g5EvalContext(workspace=state,productId='',includeObservations=true){
  const product=(workspace.project?.catalogItemsV189||[]).find(p=>p.id===productId);
  const matches=row=>{if(!productId)return true;const owners=[row?.product_id,row?.productId,row?.product].filter(id=>g5EvalText(id));if(owners.length)return owners.every(id=>id===productId);return !!row?.campaignId&&(workspace.gate5?.campaignRegistry||[]).some(c=>c.id===row.campaignId&&gate5CampaignProductIdV230(c)===productId);};
  const painMaps=workspace.painV130?.productMaps||[];
  const gate1=productId?painMaps.flatMap(row=>{
    const {items,legacyPageItems,legacyPageItemsV237,...shared}=row;
    if(Object.prototype.hasOwnProperty.call(items||{},productId)){
      const item=items[productId];if(item?.product_id&&item.product_id!==productId)return [];
      return [{...shared,items:{[productId]:item}}];
    }
    return matches(row)?[shared]:[];
  }):painMaps;
  const legacyGoals=workspace.project?.goals||workspace.goals||[];
  const productBuckets=store=>productId?(store?.byProduct?.[productId]||null):(store?.byProduct||{});
  const nativeModel=productBuckets(workspace.gate3Gate4StructureV290);
  return {
    projectId:workspace.project?.id,productId,
    companyGoals:workspace.project?.companyGoalsV360||[],
    goals:(workspace.gate5?.goals||[]).filter(matches),
    legacyGoals:Array.isArray(legacyGoals)?legacyGoals.filter(r=>!r?.product_id&&!r?.productId&&!r?.product&&!r?.campaignId||matches(r)):legacyGoals,
    strategy:(workspace.project?.gate0ScopedValuesV194||[]).filter(r=>!productId||(r.product_id?r.product_id===productId:!r.category_id||r.category_id===product?.categoryId)),
    gate1,
    unitEconomics:(workspace.unitV130?.items||[]).filter(r=>!productId||r.product_id===productId)
      .map(row=>typeof uv130EconomicsSourceView==='function'?uv130EconomicsSourceView(row,workspace):row),
    fiveA:nativeModel,
    implementation:{platforms:productBuckets(workspace.gate4FiveAV523),smm:productBuckets(workspace.gate4ProductSmmV523),company:workspace.gate4FiveAV523?.company||{}},
    readiness:workspace.gates?.find(g=>g.id==='gate-2')?.cards?.map(c=>({id:c.id,status:c.status}))||[],
    campaigns:Object.entries(workspace.gate4Production?.campaigns||{}).filter(([,c])=>!productId||c.product===productId),
    observations:!includeObservations?[]:g5EvalObservations(workspace,productId).map(o=>({...o,finance:g5EvalFinance(o,workspace),plan:g5EvalPlan(o,workspace),forecast:g5EvalForecast(o,workspace),dynamics:g5EvalDynamics(o,workspace)})),
  };
}

function g5EvalTotals(workspace=state,productId='',observations=null){
  const groups=new Map();
  for(const o of observations||g5EvalObservations(workspace,productId)){
    if(!o.verifiedMetadata)continue;
    const key=g5EvalStable([o.tool,o.periodStart,o.periodEnd,o.currency,o.timeZone,o.definition]);
    const group=groups.get(key)||{tool:o.tool,periodStart:o.periodStart,periodEnd:o.periodEnd,currency:o.currency,timeZone:o.timeZone,definition:o.definition,observations:[]};group.observations.push(o);groups.set(key,group);
  }
  return [...groups.values()].map(group=>{
    const sum=(values)=>values.every(x=>x!==null&&x!==undefined)?values.reduce((a,b)=>a+b,0):null;
    const finances=group.observations.map(o=>g5EvalFinance(o,workspace));
    const metrics=Object.fromEntries(['impressions','clicks','visits','conversions','spend'].map(k=>[k,sum(group.observations.map(o=>o.metrics[k]))]));
    return {...group,metrics,reach:group.observations.length===1?group.observations[0].metrics.reach:null,revenue:sum(finances.map(f=>f.revenue)),profit:sum(finances.map(f=>f.profit)),romi:g5EvalRatio(sum(finances.map(f=>f.profit)),metrics.spend)};
  });
}

const G5_DIRECT_REPORTS = [
  {id:'queries',tool:'yandex_search',title:'Поиск · Поисковые запросы',source:'Поисковые запросы',
    fields:'Поисковый запрос, группа, объявление, условие показа и ключевая фраза',
    help:'library/search-queries',
    setup:'В Библиотеке отчётов откройте «Оптимизация» → «Поисковые запросы». В фильтрах выберите кампанию и нужный период.'},
  {id:'search',tool:'yandex_search',title:'Поиск · Эффективность',source:'Размещение в Поиске',
    fields:'Место показа, группа, объявление, условие показа, средняя позиция и объём трафика',
    help:'new-reports-wizard/settings/group-metrics',
    setup:'Откройте отчёт «Размещение в Поиске» или настройте в Мастере срез только по Поиску.'},
  {id:'sites',tool:'yandex_rsya',title:'РСЯ · Площадки',source:'Площадки',
    fields:'Площадка, группа и объявление, если эти поля доступны в выбранном отчёте',
    help:'library/platforms-report',
    setup:'Откройте отчёт «Площадки». Ограничьте выборку нужной кампанией и показами в сетях.'},
  {id:'rsya',tool:'yandex_rsya',title:'РСЯ · Эффективность',source:'Мастер отчётов',
    fields:'Место показа, группа, объявление, тип таргетинга и доступные условия показа',
    help:'new-reports-wizard/settings/group-metrics',
    setup:'В Мастере отчётов выберите показы в сетях. Сохраните дневную группировку отдельно, если требуется анализ динамики.'},
  {id:'summary',tool:'yandex_direct',title:'Кампании · Сводный отчёт',source:'Перфоманс-кампании',
    fields:'Название, ID и тип кампании, без разбивки по Поиску и РСЯ',
    help:'new-reports-wizard',
    setup:'Выберите сводку по перфоманс-кампаниям и оставьте уровень кампании. Снимите фильтры по отдельным площадкам и объявлениям.'},
];
function g5DirectComparisonKey(meta) {
  return g5EvalStable([meta.accountId,meta.currency,meta.timeZone,meta.conversionDefinition||'',
    meta.conversionKind||'',meta.attributionModel||'',meta.vatMode||'',meta.coverage||'']);
}
function g5DirectComparable(meta) {
  return Boolean(meta.conversionDefinition&&meta.attributionModel&&meta.vatMode);
}
function g5DirectPlanComparable(plan,item) {
  const c=item.doc.evaluation;
  return ['summary','search','rsya'].includes(item.doc.directReportV1.kind)&&plan.comparable&&plan.source.tool===c.tool&&
    c.coverage&&g5DirectComparable(c)&&g5DirectComparisonKey({...c,conversionKind:plan.source.conversionKind,
      attributionModel:plan.source.attributionModel,vatMode:plan.source.vatMode,coverage:plan.source.coverage})===g5DirectComparisonKey(c);
}
function g5DirectCommitBatch(payloads,mode,workspace,selection={}) {
  if (!payloads.length) throw Error('Выберите XLSX-отчёты Яндекс Директа.');
  const shadow={...workspace};
  const results=[];
  for(const payload of payloads) {
    const candidate=structuredClone(payload);
    const meta=candidate.evaluationV1, report=candidate.directReportV1;
    meta.directCompanyAnalysis=true;
    const profile=report && G5_DIRECT_REPORTS.find(item=>item.id===report.kind);
    const selectedCampaign=(workspace.gate5?.campaignRegistry||[]).find(c=>c.id===selection.campaignId);
    if(!profile||profile.tool!==meta.tool||meta.scope!=='company'||
      ['queries','sites'].includes(profile.id)&&profile.id!==(payload.type==='query'?'queries':payload.type==='placement'?'sites':'')||
      profile.id==='summary'&&payload.records.some(row=>row.groupId||row.adId||row.query)) throw Error('Подтвердите тип отчёта и место показа.');
    if (selection.campaignId && (!selectedCampaign || selectedCampaign.evaluation?.accountId!==meta.accountId ||
        g5EvalEntityIds(payload).some(id=>id!==selectedCampaign.cabinetId))) throw Error('В файле есть данные за пределами выбранной кампании. Выберите все кампании или выгрузите нужную отдельно.');
    if(selection.productId){
      const ids=g5EvalEntityIds(payload);
      for(const external of ids){
        const matched=(shadow.gate5?.campaignRegistry||[]).filter(row=>String(row.cabinetId)===external&&
          row.evaluation?.accountId===meta.accountId&&g5EvalFamily(row.evaluation.tool)==='yandex_direct');
        const rows=payload.records.filter(row=>String(row.campaignId||meta.objectId)===external);
        const explicit=rows.some(row=>row.productId===selection.productId);
        const registry=matched.length===1&&gate5CampaignProductIdV230(matched[0])===selection.productId&&
          rows.every(row=>!row.productId||row.productId===selection.productId);
        if(!explicit&&!registry)throw Error('Для кампании не подтверждена связь с выбранным продуктом. Укажите Product ID в отчёте или загрузите его на уровне компании.');
      }
    }
    if (selection.from&&selection.from!==meta.periodStart || selection.to&&selection.to!==meta.periodEnd)
      throw Error('Период XLSX отличается от выбранного. Обновите период анализа или выгрузите совпадающий отчёт.');
    try { results.push(g5EvalImport(candidate,mode,shadow)); }
    catch(error) { throw Error(payload.fileName+' — '+error.message); }
  }
  workspace.gate5=shadow.gate5;
  return results;
}
function g5DirectAvailable(workspace) {
  const g5=workspace.gate5||{};
  const imports=g5.yandexDirect?.imports||[];
  const docs=new Map(imports.filter(doc=>!doc.supersededBy&&doc.evaluation?.directCompanyAnalysis&&doc.evaluation?.confirmed===true&&doc.directReportV1&&(!doc.passportApiV1||!g5PassportOverlapped(doc,imports)))
    .map(doc=>[doc.id,doc]));
  return (g5.periodSnapshots||[]).flatMap(snapshot=>{
    const doc=docs.get(snapshot.importId);
    if(!doc) return [];
    const campaign=(g5.campaignRegistry||[]).find(item=>item.id===snapshot.campaignId);
    if(!campaign) return [];
    const rows=(g5.reports?.[doc.type==='search_placement'?'placement':doc.type]||[]).filter(row=>
      row.importId===doc.id&&row.campaignInternalId===campaign.id);
    const totals=doc.entityIds.length===1&&doc.directReportV1.totals.length===1?doc.directReportV1.totals[0]:null;
    const fields=['spend','impressions','clicks','conversions','directRevenue'];
    const detail=Object.fromEntries(fields.map(key=>{
      const values=rows.map(row=>row[key]);
      return [key, values.length&&values.every(Number.isFinite)?values.reduce((sum,value)=>sum+value,0):null];
    }));
    const facts=Object.fromEntries(fields.map(key=>[key,totals?.[key]??detail[key]]));
    const delta=Object.fromEntries(fields.filter(key=>Number.isFinite(totals?.[key])&&Number.isFinite(detail[key]))
      .map(key=>[key,Math.round((detail[key]-totals[key])*100)/100]));
    return [{snapshot,campaign,doc,rows,totals,detail,facts,delta}];
  });
}
// A product reads the same document, campaign and snapshot IDs. Only the
// unambiguously attributed rows enter its numbers; file totals are company data.
function g5DirectCampaignOwners(workspace,available) {
  const owners=new Map((workspace.gate5?.campaignRegistry||[]).map(campaign=>
    [campaign.id,new Set([campaign.product_id,campaign.productId].filter(Boolean))]));
  const record=(id,row)=>{
    if(!id)return;
    const ids=owners.get(id)||new Set();
    [row.product_id,row.productId].filter(Boolean).forEach(product=>ids.add(product));
    owners.set(id,ids);
  };
  for(const item of available){
    record(item.campaign.id,item.campaign);
    item.rows.forEach(row=>record(item.campaign.id,row));
  }
  for(const doc of workspace.gate5?.yandexDirect?.imports||[])
    for(const rows of Object.values(doc.previousData?.reports||{}))
      rows.forEach(row=>record(row.campaignInternalId,row));
  return owners;
}
function g5DirectProductItems(workspace, productId, available=g5DirectAvailable(workspace)) {
  if(!productId)return available;
  const owners=g5DirectCampaignOwners(workspace,available);
  return available.flatMap(item=>{
    const exclusive=owners.get(item.campaign.id)?.size===1&&gate5CampaignProductIdV230(item.campaign)===productId;
    const rows=item.rows.flatMap(row=>{
      const explicit=[row.product_id,row.productId].filter(Boolean);
      return explicit.length?explicit.every(id=>id===productId)?[row]:[]:exclusive?[{...row,product_id:productId}]:[];
    });
    if(!rows.length)return [];
    const detail=Object.fromEntries(Object.keys(item.facts).map(key=>[key,rows.every(row=>Number.isFinite(row[key]))?
      rows.reduce((sum,row)=>sum+row[key],0):null]));
    return [{...item,productId,rows,facts:detail,detail,totals:null,delta:{},
      sharedCoverage:!exclusive||rows.length!==item.rows.length}];
  });
}
function g5DirectProductEvidence(workspace, productId, snapshotId){
  const live=g5DirectProductItems(workspace,productId).find(item=>item.snapshot.id===snapshotId);
  if(live)return g5DirectReportingRow(live);
  const g5=workspace.gate5||{};
  for(const doc of g5.yandexDirect?.imports||[]){
    if(!doc.evaluation?.directCompanyAnalysis||!doc.evaluation.confirmed||!doc.directReportV1)continue;
    const snapshot=doc.previousData?.snapshots?.find(row=>row.id===snapshotId);
    if(!snapshot)continue;
    const campaign=(g5.campaignRegistry||[]).find(row=>row.id===snapshot.campaignId);
    if(!campaign)return null;
    const rows=Object.values(doc.previousData.reports||{}).flat().filter(row=>row.campaignInternalId===campaign.id&&row.importId===doc.id);
    const empty=Object.fromEntries(['spend','impressions','clicks','conversions','directRevenue'].map(key=>[key,null]));
    const record={snapshot,campaign,doc,rows,facts:empty};
    const item=g5DirectProductItems(workspace,productId,[...g5DirectAvailable(workspace),record])
      .find(projection=>projection.snapshot.id===snapshotId);
    return item?g5DirectReportingRow(item):null;
  }
  return null;
}
function g5DirectReportingRow(item){
  const {campaign,doc,productId,facts}=item;
  const evaluation={...doc.evaluation,scope:'product',productId};
  const {id,campaignId,importId,reportType,createdAt,updatedAt,periodStart,periodEnd,source}=item.snapshot;
  const snapshot={id,campaignId,importId,reportType,createdAt,updatedAt,periodStart,periodEnd,source,...facts,product_id:productId,evaluation};
  return {campaign:{...campaign,product_id:productId,productId},snapshot,tool:evaluation.tool,
    platform:campaign.platform,productId,periodStart:snapshot.periodStart,periodEnd:snapshot.periodEnd,
    currency:evaluation.currency,timeZone:evaluation.timeZone,definition:evaluation.conversionDefinition,
    metrics:facts,source:doc.fileName,verifiedMetadata:true,directProductSlice:true};
}
function g5DirectReportingObservations(workspace,productId){
  if(!productId)return [];
  const items=g5DirectProductItems(workspace,productId);
  const candidates=items.filter(item=>{
    const kind=item.doc.directReportV1.kind,meta=item.doc.evaluation;
    if(!meta.coverage||!g5DirectComparable(meta))return false;
    if(kind==='summary')return true;
    const type=item.campaign.campaignType||item.campaign.type||'';
    return kind==='search'&&/^(?:search|поиск)$/iu.test(type)||kind==='rsya'&&/^(?:rsya|рся)$/iu.test(type);
  });
  return candidates.filter(item=>{
    const conflicts=candidates.filter(other=>other!==item&&item.campaign.id===other.campaign.id&&
      item.snapshot.periodStart<=other.snapshot.periodEnd&&other.snapshot.periodStart<=item.snapshot.periodEnd);
    return !conflicts.some(other=>other.doc.directReportV1.kind===item.doc.directReportV1.kind||other.doc.directReportV1.kind==='summary');
  }).map(g5DirectReportingRow);
}
function g5DirectCycleReports(workspace,cycle,available=g5DirectAvailable(workspace)){
  return g5DirectProductItems(workspace,cycle.record?.productId||cycle.productId||'',available);
}
function g5DirectReadout(available,selection) {
  const all=available.filter(item=>!selection.campaignId||item.campaign.id===selection.campaignId);
  const items=all.filter(({snapshot})=>
    (!selection.from||snapshot.periodStart===selection.from)&&(!selection.to||snapshot.periodEnd===selection.to));
  const periods=[...new Set(items.map(({snapshot})=>snapshot.periodStart+'/'+snapshot.periodEnd))];
  const grouped=new Map();
  for(const item of items) {
    const key=g5EvalStable([item.campaign.id,item.snapshot.periodStart,item.snapshot.periodEnd,g5DirectComparisonKey(item.doc.evaluation)]);
    const group=grouped.get(key)||[];
    group.push(item);
    grouped.set(key,group);
  }
  const groups=[...grouped.values()].map(group=>{
    const bucket=kind=>group.filter(item=>item.doc.directReportV1.kind===kind);
    const summaries=bucket('summary'),search=bucket('search'),network=bucket('rsya');
    return {group,summary:summaries.length===1?summaries[0]:null,search,network,
      ambiguous:summaries.length>1||search.length>1||network.length>1};
  });
  return {items, groups, periods, overlapping:all.filter(item=>!items.includes(item)&&
    (!selection.from||item.snapshot.periodEnd>=selection.from)&&(!selection.to||item.snapshot.periodStart<=selection.to))};
}
function g5DirectDiagnostics(item) {
  const {facts,delta,doc,rows}=item;
  const actions=[];
  const base={snapshotId:item.snapshot.id,campaignId:item.campaign.cabinetId,
    file:doc.fileName,period:[item.snapshot.periodStart,item.snapshot.periodEnd]};
  if (Object.values(delta).some(value=>value!==0)) actions.push({...base,code:'reconcile',priority:'Высокий',
    title:'Сверить итог XLSX и детализацию',evidence:'Итог и детализация расходятся в одном файле.',
    action:'Сверьте отчёт с теми же датами, целями, фильтрами и группировками в Мастере отчётов.',
    check:'При повторной выгрузке объяснить каждое расхождение или получить совпадающие суммы.'});
  if (facts.clicks>0 && facts.conversions===0) actions.push({...base,code:'verify-goal',priority:'Высокий',
    title:'Проверить регистрацию конверсий',evidence:facts.clicks+' кликов и 0 конверсий в источнике.',
    action:'Выполните одно контрольное действие на посадочной. Сверьте его с отчётом цели Метрики и настройками атрибуции в Директе.',
    check:'Контрольное действие зарегистрировано нужной целью. После сверки сравните следующий полный период.'});
  if (!g5DirectComparable(doc.evaluation)||!doc.evaluation.coverage) actions.push({...base,code:'metadata',priority:'Средний',
    title:'Уточнить настройки сравнения',evidence:'В источнике отсутствуют подтверждённые настройки.',
    action:'Проверьте цель, атрибуцию, НДС и настройки отбора в Мастере отчётов и подтвердите недостающие настройки в предпросмотре.',
    check:'Оба файла используют одну цель, модель атрибуции, валюту, часовой пояс, режим НДС и сопоставимый охват.'});
  if(doc.directReportV1.kind==='queries' && rows.some(row=>!g5DirectQuery(row.query))) actions.push({...base,code:'query-gap',priority:'Средний',
    title:'Уточнить долю трафика без запроса',evidence:rows.filter(row=>!g5DirectQuery(row.query)).length+' строк без текста запроса.',
    action:'Сопоставьте эту выгрузку с отчётом по размещению в Поиске за те же даты и с теми же фильтрами.',
    check:'Установлено, какую часть трафика объясняет детализация по запросам.'});
  return actions.map(action=>({...action,id:[action.snapshotId,action.code].join(':'),status:'Требует проверки'}));
}
function g5DirectQuery(value) {
  return /^[-–—−]?$/u.test(g5EvalText(value))?'':g5EvalText(value);
}

function g5DirectProductGoals(workspace,productId) {
  return (workspace.gate5?.goals||[]).filter(row=>{
    const owners=[row.product_id,row.productId].filter(Boolean);
    return owners.length&&owners.every(id=>id===productId)&&!row.archived_at&&!row.campaignId;
  });
}
function g5DirectBusinessGoal(workspace, productId) {
  if (!productId) {
    const goals = (workspace.project?.companyGoalsV360 || []).filter(row => row.is_primary && !row.archived_at);
    return goals.length === 1 ? goals[0] : null;
  }
  const exact=g5DirectProductGoals(workspace,productId);
  const marked = exact.filter(row => row.businessGoalV1 === true);
  return marked.length === 1 ? marked[0] : !marked.length && exact.length === 1 ? exact[0] : null;
}

function g5DirectGoalSnapshot(goal) {
  if (!goal) return null;
  const rawMetric = g5EvalText(goal.goalMetric ?? goal.metric ?? goal.resultMetric).toLowerCase();
  const metric = ({заявки:'leads',лиды:'leads',продажи:'sales',выручка:'revenue',прибыль:'profit'})[rawMetric] || rawMetric;
  const number = value => { try { return g5EvalNumber(value); } catch { return null; } };
  return {
    id:goal.id||'', description:g5EvalText(goal.goalDescription ?? goal.description ?? goal.name ?? goal.title),
    metric, target:metric === 'roi'
      ? g5GoalAmount(g5EvalText(goal.goalTargetValue ?? goal.targetValue ?? goal.target).replace(/\s/g, '').replace(/%$/, '').replace(',', '.'), {signed:true})
      : number(goal.goalTargetValue ?? goal.targetValue ?? goal.target),
    start:g5EvalDate(goal.periodStart), end:g5EvalDate(goal.goalDeadline ?? goal.deadline),
    budget:number(goal.goalBudget ?? goal.budget), allowedCost:number(goal.goalAllowedCost ?? goal.allowedCost),
    updatedAt:goal.updated_at || goal.updatedAt || goal.createdAt || '',
  };
}

function g5DirectApprovedPlan(workspace,campaign,tool,start,end,{beforePeriod=false,productId=gate5CampaignProductIdV230(campaign)}={}) {
  if (!campaign) return null;
  const explicit=campaign.implementationKeysByTool||{};
  const bound=productId&&campaign.implementationKeysByProductV1?.[productId]?.[tool];
  const key=bound||(Object.hasOwn(explicit,tool)?explicit[tool]:campaign.implementationKey);
  const current=key&&workspace.gate4Production?.campaigns?.[key];
  if (!current || (current.product||'')!==productId) return null;
  const versions=[current,...(current.planHistoryV1||[])].filter(plan=>
    plan.tool===tool&&plan.planApprovedAt&&(!start||plan.periodStart===start)&&(!end||plan.periodEnd===end)&&
    (!beforePeriod||g5EvalBeforePeriod(plan.planApprovedAt,plan.periodStart,plan.timeZone)));
  const source=versions.sort((a,b)=>String(b.planApprovedAt).localeCompare(String(a.planApprovedAt)))[0];
  return source?{key,source}:null;
}

function g5DirectOrigin(item,workspace) {
  const {campaign,snapshot,doc,facts}=item, meta=doc.evaluation;
  const productId=item.productId||gate5CampaignProductIdV230(campaign);
  const scopeExact=!productId||item.rows.length>0&&item.rows.every(row=>row.product_id===productId);
  const resolved=g5DirectApprovedPlan(workspace,campaign,meta.tool,snapshot.periodStart,snapshot.periodEnd,{beforePeriod:true,productId});
  const basePlan=resolved?{...resolved,comparable:resolved.source.currency===meta.currency&&resolved.source.timeZone===meta.timeZone&&
    resolved.source.conversionDefinition===meta.conversionDefinition}:null;
  const plan=scopeExact&&basePlan&&g5DirectPlanComparable(basePlan,item)?basePlan:null;
  const goal=g5DirectGoalSnapshot(g5DirectBusinessGoal(workspace,productId));
  const baselineGoal=plan?.source.businessGoalV1||
    (goal&&g5EvalBeforePeriod(goal.updatedAt,snapshot.periodStart,meta.timeZone)?goal:null);
  const history=productId?workspace.gate8Forecast?.byProduct?.[productId]?.history||[]:
    workspace.gate8Forecast?.history||[];
  const eligible=plan&&history.filter(row=>row.campaignId===campaign.id&&row.tool===meta.tool&&
    (row.product_id||'')===productId&&row.forecastPeriod?.start===snapshot.periodStart&&row.forecastPeriod?.end===snapshot.periodEnd&&
    g5EvalBeforePeriod(row.createdAt,snapshot.periodStart,meta.timeZone)&&row.planKey===plan.key&&
    [plan.source,...(workspace.gate4Production.campaigns[plan.key]?.planHistoryV1||[])].some(version=>
      version.planApprovedAt===row.planApprovedAt&&version.periodStart===row.forecastPeriod.start&&
      version.periodEnd===row.forecastPeriod.end&&version.tool===row.tool)&&
    row.currency===meta.currency&&row.timeZone===meta.timeZone&&row.metricDefinition===meta.conversionDefinition&&
    row.conversionKind===meta.conversionKind&&row.attributionModel===meta.attributionModel&&
    row.vatMode===meta.vatMode&&row.coverage===meta.coverage);
  const forecast=(eligible||[]).slice().sort((a,b)=>String(a.createdAt).localeCompare(String(b.createdAt)))[0]||null;
  const forecastMetric=forecast?.metric==='leads'&&meta.conversionKind==='lead'?'conversions':
    ['impressions','clicks','spend'].includes(forecast?.metric)?forecast.metric:'';
  const goalMetric=baselineGoal?.metric==='leads'&&meta.conversionKind==='lead'?'conversions':
    ['clicks','impressions'].includes(baselineGoal?.metric)?baselineGoal.metric:'';
  const references={};
  if(plan) for(const key of ['impressions','clicks','conversions','spend']){
    if(Number.isFinite(facts[key])&&Number.isFinite(plan.source[key]))
      references['plan:'+key]={kind:'План',metric:key,expected:plan.source[key],actual:facts[key]};
  }
  if(forecastMetric&&Number.isFinite(forecast.forecastValue)&&Number.isFinite(facts[forecastMetric]))
    references['forecast:'+forecastMetric]={kind:'Исходный прогноз',metric:forecastMetric,expected:forecast.forecastValue,actual:facts[forecastMetric]};
  const scopeCampaigns=(workspace.gate5?.campaignRegistry||[]).filter(row=>gate5CampaignProductIdV230(row)===productId);
  const fullChannel=doc.directReportV1.kind==='summary'||
    doc.directReportV1.kind==='search'&&/^(?:поиск|search)$/iu.test(campaign.campaignType||campaign.type||'');
  if(goalMetric&&baselineGoal?.start===snapshot.periodStart&&baselineGoal.end===snapshot.periodEnd&&scopeExact&&
    scopeCampaigns.length===1&&scopeCampaigns[0].id===campaign.id&&fullChannel&&
    Number.isFinite(baselineGoal.target)&&Number.isFinite(facts[goalMetric]))
    references['goal:'+goalMetric]={kind:'Бизнес-цель',metric:goalMetric,expected:baselineGoal.target,actual:facts[goalMetric]};
  return {goal,baselineGoal,productId,plan,forecast,references};
}

function g5DirectMetricsForObject(item, action) {
  if (action.object_kind==='campaign') return item.facts;
  const aliases = {
    ad:row=>row.adId,group:row=>row.groupId,query:row=>g5DirectQuery(row.query),
    keyword:row=>g5DirectDimensionValue(row,['ключевая фраза','фраза','keyword']),
    site:row=>g5DirectDimensionValue(row,['название площадки','площадка','placement']),
    audience:row=>g5DirectDimensionValue(row,['сегмент аудитории','сегмент','категория таргетинга','тип таргетинга','условие показа']),
    campaign:()=>action.campaign_id,
  };
  if (!Object.hasOwn(aliases,action.object_kind)) return {};
  const owner=action.context?.productId;
  const exclusive=owner&&gate5CampaignProductIdV230(item.campaign)===owner&&
    item.rows.every(row=>[row.product_id,row.productId].filter(Boolean).every(id=>id===owner));
  const rows=item.rows.filter(row=>aliases[action.object_kind](row)===action.object_id&&
    (!action.context?.groupId || row.groupId===action.context.groupId)&&
    (!owner || row.product_id===owner || exclusive&&!row.product_id&&!row.productId));
  const fields=['spend','impressions','clicks','conversions','directRevenue'];
  return Object.fromEntries(fields.flatMap(field=>rows.length&&rows.every(row=>Number.isFinite(row[field]))?
    [[field,rows.reduce((sum,row)=>sum+row[field],0)]]:[]));
}

function g5DirectDimensionValue(row,aliases) {
  const field=Object.keys(row.dimensions||{}).find(name=>aliases.includes(g5EvalHeader(name)));
  return g5DirectQuery(row.dimensions?.[field]);
}

function g5DirectNextMeasurement(iteration,available,now=new Date(),earliestDay='',lag=0) {
  const basis=iteration.measurementV1;
  if(basis?.productSliceId&&!available.every(item=>item.productId===basis.productSliceId))
    available=g5DirectProductItems(state,basis.productSliceId,available);
  if (!basis || iteration.status!=='Выполнено' || !iteration.changedAt) return null;
  const changedAt=new Date(iteration.changedAt);
  if (!Number.isFinite(+changedAt)) return null;
  const finished=changedAt.toISOString();
  const action=iteration.evaluationAction;
  const today=new Map();
  function completed(item){
    const zone=item.doc.evaluation.timeZone;
    if(!today.has(zone)){
      try {
        const parts=Object.fromEntries(new Intl.DateTimeFormat('en-CA',{timeZone:zone,year:'numeric',month:'2-digit',day:'2-digit'}).
          formatToParts(now).map(part=>[part.type,part.value]));
        today.set(zone,parts.year+'-'+parts.month+'-'+parts.day);
      } catch { today.set(zone,''); }
    }
    return item.snapshot.periodEnd<today.get(zone);
  }
  const choices=available.filter(item=>item.snapshot.periodStart>=earliestDay&&item.campaign.id===iteration.campaignId&&item.doc.directReportV1.kind===basis.reportKind&&
    basis.coverage&&g5DirectComparable(item.doc.evaluation)&&g5DirectComparisonKey(item.doc.evaluation)===basis.comparisonKey&&
    g5EvalStable(item.doc.directReportV1.dimensions.map(g5EvalHeader).sort())===basis.dimensions&&
    Date.parse(item.snapshot.periodEnd)-Date.parse(item.snapshot.periodStart)===Date.parse(basis.periodEnd)-Date.parse(basis.periodStart)&&
    g5EvalBeforePeriod(finished,item.snapshot.periodStart,item.doc.evaluation.timeZone)&&
    item.snapshot.periodStart>basis.periodEnd&&completed(item)&&
    (!lag||(g5DirectDateInZone(item.doc.importedAt,item.doc.evaluation.timeZone)>=g5DirectAddDays(item.snapshot.periodEnd,lag+1)&&
      today.get(item.doc.evaluation.timeZone)>=g5DirectAddDays(item.snapshot.periodEnd,lag+1)))).sort((a,b)=>a.snapshot.periodStart.localeCompare(b.snapshot.periodStart));
  if(!choices.length || choices[1]?.snapshot.periodStart===choices[0].snapshot.periodStart)return null;
  const latest=choices[0];
  const metrics=g5DirectMetricsForObject(latest,action);
  const after=metrics[basis.metric];
  if(!Number.isFinite(after)||metrics.impressions===0&&!(metrics.clicks>0))return null;
  const difference=Math.round((after-basis.value)*10000)/10000;
  const result=basis.direction==='increase'?difference>0:basis.direction==='decrease'?difference<0:null;
  return {before:basis.value,after,difference,result,start:latest.snapshot.periodStart,end:latest.snapshot.periodEnd,
    source:latest.doc.fileName,snapshotId:latest.snapshot.id,importId:latest.doc.id,
    metrics:g5DirectControlMetrics(metrics),conditions:g5DirectControlConditions(latest.doc.evaluation),importedAt:latest.doc.importedAt};
}
function g5DirectControlMetrics(facts) {
  const ratio=(numerator,denominator,scale=1)=>Number.isFinite(facts[numerator])&&facts[denominator]>0?
    facts[numerator]/facts[denominator]*scale:null;
  return {...facts,ctr:ratio('clicks','impressions',100),cpc:ratio('spend','clicks'),cpa:ratio('spend','conversions')};
}

function g5DirectControlConditions(meta) {
  const {accountId,currency,timeZone,conversionDefinition,attributionModel,vatMode,coverage,tool}=meta;
  return {accountId,currency,timeZone,conversionDefinition,attributionModel,vatMode,coverage,tool};
}

function g5DirectCycles(workspace,campaignId='') {
  const iterations=workspace.gate5?.iterations||[];
  return (workspace.gate5?.campaignRegistry||[]).filter(row=>!campaignId||row.id===campaignId).flatMap(campaign=>
    (campaign.directOptimizationCyclesV1||[]).map(record=>({...record,record,campaignId:campaign.id,
      actions:iterations.filter(row=>row.cycleId===record.id&&row.campaignId===campaign.id)})));
}

function g5DirectCanUseCycle(cycle,productId,workspace=state){
  if(!productId)return true;
  if(cycle.productId)return cycle.productId===productId;
  const campaign=workspace.gate5?.campaignRegistry?.find(row=>row.id===cycle.campaignId);
  if(gate5CampaignProductIdV230(campaign)!==productId||!cycle.actions.every(row=>!row.product_id||row.product_id===productId))return false;
  const owners=g5DirectCampaignOwners(workspace,g5DirectAvailable(workspace)).get(cycle.campaignId);
  return owners?.size===1&&owners.has(productId);
}
function g5DirectCycleVisible(cycle,productId){
  return g5DirectCanUseCycle(cycle,productId)||!cycle.productId&&
    cycle.actions.some(row=>!row.product_id||row.product_id===productId);
}
function g5DirectDelivery(campaign,plan) {
  const confirmation=campaign?.evaluation?.deliveryV1;
  if(confirmation?.confirmedAt&&['active','paused','draft','unknown'].includes(confirmation.status))return confirmation;
  const manual=({launched:'active',paused:'paused',draft:'draft'})[plan?.launchStatus];
  return {status:manual||'unknown',source:manual?'Статус запуска, указанный в Gate 3':''};
}

function g5DirectCalendarEvent(id) {
  return JSON.stringify(['gate-5','direct-control',id]);
}

function g5DirectDateInZone(value,zone) {
  try {
    const parts=Object.fromEntries(new Intl.DateTimeFormat('en-CA',{timeZone:zone,year:'numeric',month:'2-digit',
      day:'2-digit'}).formatToParts(new Date(value)).map(part=>[part.type,part.value]));
    return parts.year+'-'+parts.month+'-'+parts.day;
  } catch { return ''; }
}

function g5DirectAddDays(day,days) {
  const time=Date.parse(day)+days*86400000;
  return Number.isFinite(time)?new Date(time).toISOString().slice(0,10):'';
}

function g5DirectControl(cycle,available,now=new Date()) {
  if(cycle.productId&&!available.every(item=>item.productId===cycle.productId))
    available=g5DirectCycleReports(state,cycle,available);
  const applied=cycle.actions.filter(action=>action.status==='Выполнено'&&action.changedAt);
  const complete=applied.length>0&&applied.length===cycle.actions.length;
  const lastChange=applied.map(action=>action.changedAt).sort().at(-1);
  const combined=applied.length>1;
  const windows=applied.map(item=>{
    const basis=item.measurementV1;
    const zone=basis?.conditions?.timeZone;
    const end=Date.parse(basis?.periodEnd),start=Date.parse(basis?.periodStart);
    const length=(end-start)/86400000+1;
    const from=g5DirectDateInZone(lastChange,zone);
    const lag=item.executionV1?.conversionLagDays??basis?.control?.conversionLagDays??null;
    const needsLag=lag===null&&['conversions','cpa','directRevenue'].includes(basis?.metric);
    const lagDays=lag??0;
    const learning=basis?.control?.learningDays||0;
    const waitingForResume=applied.some(row=>row.executionV1?.waitingForResume&&!row.executionV1.resumedOn);
    const resumed=applied.map(row=>row.executionV1?.resumedOn||'').sort().at(-1)||'';
    const relevantStart=[from,resumed].sort().at(-1);
    const first=[g5DirectAddDays(relevantStart,learning+1),
      ...applied.map(row=>g5DirectAddDays(row.executionV1?.learningUntil,1))].sort().at(-1);
    const scheduled=waitingForResume?'':g5DirectAddDays(first,length+lagDays);
    const candidate=complete&&scheduled&&!needsLag&&g5DirectDateInZone(now,zone)>=scheduled?
      g5DirectNextMeasurement({...item,changedAt:lastChange},available,now,first,lagDays):null;
    const exportCutoff=candidate&&lagDays?g5DirectAddDays(candidate.end,lagDays+1):'';
    const needsExport=Boolean(exportCutoff&&item.executionV1?.confirmedReportId!==candidate.importId);
    const result=needsExport?null:candidate;
    if(result&&lag===null){
      result.unconfirmedConversions=true;
      for(const field of ['conversions','cpa','directRevenue'])delete result.metrics[field];
    }
    const later=available.some(report=>report.campaign.id===item.campaignId&&
      report.doc.directReportV1.kind===basis?.reportKind&&report.snapshot.periodStart>=first);
    return {item,scheduled,waitingForResume,needsLag,result,exportCutoff,needsExport,candidate,
      readiness:result?'':needsLag?'Требуется подтверждение задержки конверсий':needsExport?'Нужна дата выгрузки отчёта':
      later?'Нет сопоставимого полного среза':'Недостаточно данных'};
  });
  const comparable=complete&&windows.length>0&&windows.every(window=>window.result);
  const phase=cycle.completedAt?'Завершён':!complete?'Оптимизация':comparable?'Оценка результата':'Ожидание данных';
  const date=windows.some(window=>!window.scheduled)?'':windows.map(window=>window.scheduled).sort().at(-1)||'';
  return {phase,complete,combined,comparable,windows,date};
}
// Native integration follows. Pure data functions above are also used by tests.
const g5EvalOriginalCanonicalSnapshots=g5CanonicalPeriodSnapshots;
g5CanonicalPeriodSnapshots=function(g5,campaignId='',source=null){
  const legacy=(source||g5?.periodSnapshots||[]).filter(row=>!row?.evaluation?.directCompanyAnalysis);
  return g5EvalOriginalCanonicalSnapshots(g5,campaignId,legacy);
};
const g5EvalPreviousDetect=g5DetectYandexImport;
g5DetectYandexImport=function(fileName,sheets){
  if(g5YandexSheet(sheets,'Тексты')){const p=g5EvalPreviousDetect(fileName,sheets);p.evaluationStructure=true;return p;}
  const sourceRows=Object.values(sheets)[0]||[];
  if(/отчет\s*:\s*отч[её]т по размещению в поиске/i.test(String(sourceRows[1]?.join(' ')||''))){
    const legacy=g5EvalPreviousDetect(fileName,sheets),strict=g5EvalParse(fileName,sheets);strict.type='search_placement';strict.typeLabel=legacy.typeLabel;strict.total=legacy.total;strict.evaluationV1.periodStart=legacy.periodStart;strict.evaluationV1.periodEnd=legacy.periodEnd;strict.meta={from:legacy.periodStart,to:legacy.periodEnd};strict.evaluationV1.tool='yandex_search';strict.records=strict.records.map((row,i)=>{const enriched={...legacy.records[i],...row,periodStart:legacy.periodStart,periodEnd:legacy.periodEnd,reportType:'search_placement'};for(const [key,aliases]of Object.entries({weightedCtr:['Взвешенный CTR, %'],ctr:['CTR, %'],traffic:['Ср. объём трафика'],position:['Ср. позиция показа'],cr:['CR, %'],cpa:['CPA, ₽','CPA']})){const col=g5FindCol(sourceRows[4]||[],aliases);enriched[key]=col>=0?g5EvalNumber(sourceRows[row.sourceRow-1]?.[col]):null;}return enriched;});return strict;
  }
  try{return g5EvalParse(fileName,sheets);}catch(error){
    const legacy=g5EvalPreviousDetect(fileName,sheets);if(!['search_placement'].includes(legacy.type))throw error;
    legacy.evaluationV1={tool:'yandex_search',accountId:'',currency:'',timeZone:'',periodStart:legacy.periodStart,periodEnd:legacy.periodEnd,scope:'company',productId:'',objectId:'',conversionDefinition:'Конверсии',salesDefinition:'orders',confirmed:false};return legacy;
  }
};

const g5EvalDetectWithEntry=g5DetectYandexImport;
g5DetectYandexImport=function(fileName,sheets,entry){return g5EvalEntryPayload(g5EvalDetectWithEntry.call(this,fileName,sheets),entry);};
const g5EvalPreviousDuplicates=g5DuplicateSnapshots;
g5DuplicateSnapshots=function(payload){return payload?.evaluationV1?g5EvalDuplicates(payload):g5EvalPreviousDuplicates.apply(this,arguments);};
for(const name of ['g5ImportYandexReport','g5ImportBusinessReport','g5ImportYandexSearchPlacement']){
  const previous=globalThis[name];globalThis[name]=function(payload,mode='skip'){return payload?.evaluationV1?g5EvalImport(payload,name==='g5ImportBusinessReport'?(document.querySelector('[data-g5-duplicate-mode]')?.value||mode):mode):previous.apply(this,arguments);};
}
const g5EvalPreviousStructure=g5ImportYandexStructure;
g5ImportYandexStructure=function(payload){const issues=g5EvalEntryIssues(payload);if(issues.length)throw Error(issues.join('\n'));return g5EvalPreviousStructure.apply(this,arguments);};
const g5EvalPreviousDelete=g5DeleteImportedDocument;
g5DeleteImportedDocument=function(importId){
  const g5=ensureGate5State(),doc=g5.yandexDirect.imports.find(d=>d.id===importId);
  if(!doc?.evaluationKey)return g5EvalPreviousDelete.apply(this,arguments);
  // Typed imports own exact importIds. A legacy row with the same cabinet ID,
  // file name or date must never be deleted as a side effect.
  for(const key of Object.keys(g5.reports))g5.reports[key]=g5.reports[key].filter(r=>r.importId!==importId);
  g5.periodSnapshots=g5.periodSnapshots.filter(r=>r.importId!==importId);
  g5.links=g5.links.filter(r=>r.importId!==importId);
  g5.yandexDirect.imports=g5.yandexDirect.imports.filter(d=>d.id!==importId);
  return {deleted:true};
};
const g5EvalPreviousAssign=gate5AssignImportedCampaignsV230;
gate5AssignImportedCampaignsV230=function(payload){
  // Exported product ID or an existing registry ID is required. Selection alone
  // is never evidence, including for old structure import.
  const explicit=g5EvalText(payload?.evaluationV1?.productId||payload?.product_id);
  if(!explicit)return;
  if(!guruV194Product(explicit,state))throw Error('Продукт из отчёта не найден');
  const selected=gate5SelectedProductV230();if(selected?.id===explicit)return g5EvalPreviousAssign.apply(this,arguments);
};
const g5EvalPreviousFinance=g5Finance;
g5Finance=function(){const result=g5EvalPreviousFinance.apply(this,arguments);const margin=result.link?.margin;if(margin===null||margin===undefined||margin===''){result.gross=null;result.roi=null;result.financialReady=false;}else{result.gross=result.revenue*g5Num(margin)/100;result.roi=result.spend>0?g5Div(result.gross-result.spend,result.spend):null;}return result;};
function g5EvalFormat(value,unit=''){return value===null||value===undefined?'Нет данных':`${Number(value).toLocaleString('ru-RU',{maximumFractionDigits:2})}${unit?' '+unit:''}`;}
function g5EvalInstructionSections(what,where,check){return `<div class="g5-eval-instructions"><details><summary>Что сделать (инструкция)</summary>${what}</details><details><summary>Где нажать / Как проверить (инструкция)</summary>${where}</details><details><summary>Сверка (инструкция)</summary>${check}</details></div>`;}
function g5EvalInstructions(action){const esc=escapeHtml,doc=G5_EVAL_DOCS[action.documentKey]||G5_EVAL_DOCS.other;return g5EvalInstructionSections(`<p>${esc(action.what||'')}</p><p>${esc(action.why||'')}</p>${action.operation?`<p>№${esc(action.campaign_id)} · ${esc(action.object_id)} · ${esc(action.value)}</p><p>Показатель ${esc(action.metric)} · ${esc(action.observed)}. ${esc(action.expected)}. ${esc(action.review_after)}.</p>`:''}`,`<p>${esc(doc.where)}${doc.verified&&action.where?`</p><p>Предложение ИИ требует сверки с официальным путём: ${esc(action.where)}`:''}</p><p>Перед изменением проверьте существующее значение, чтобы не создать дубль. Действуйте во внешнем сервисе только с разрешения владельца; GURU ничего не изменяет автоматически.</p>${doc.url?`<a href="${escapeAttr(doc.url)}" target="_blank" rel="noopener noreferrer">Официальный источник</a>`:'<p>Официальный источник ещё не подтверждён; действие требует уточнения.</p>'}`,`<p>${esc(action.check||'Сравните исходное и изменённое значение по тому же периоду и источнику. Без проверенного результата действие не завершено.')}</p>`);}
const G5_EVAL_DOCS=Object.freeze({
  yandex:{url:'https://yandex.ru/support/direct/ru/statistics/new-reports-wizard',verified:true,where:'Директ → Статистика → Мастер отчётов. Выберите кампанию по ID, тот же период и нужные группировки; сравните расход, клики и конверсии. Названия элементов сверены по официальной справке17.11.2026.'},
  google:{url:'https://support.google.com/google-ads/answer/2404176?hl=ru',verified:true,where:'Google Ads → страница нужной таблицы статистики. Проверьте диапазон дат, столбцы, фильтры и сегменты. Значок скачивания над таблицей → Сохранить в файл → CSV или XLSX. Сравните один и тот же набор показателей.'},
  vk:{url:'https://ads.vk.ru/help',verified:false,where:'Актуальный путь изменения рекламы VK не подтверждён: проверьте его в своём кабинете и официальной справке до внесения изменения.'},
  meta:{url:'https://www.facebook.com/business/help',verified:false,where:'Официальная справка Meta требует входа; текущие названия кнопок не подтверждены. Откройте Ads Manager, найдите кампанию по ID и проверьте актуальный путь и значение до изменения.'},
  telegram:{url:'https://ads.telegram.org/getting-started',verified:true,where:'Telegram Ads → выбранное объявление → CPM или Current Budget. Сначала проверьте текущие значения; после разрешённого изменения сравните статистику того же объявления. Таргетинг созданного объявления не меняется: для изменения используется Create similar ad, без автоматического создания из GURU.'},
  youtube:{url:'https://support.google.com/youtube/answer/9002587?hl=ru',verified:true,where:'Творческая студия YouTube → Инсайты; для видео: Контент → нужное видео → Инсайты. Выберите сопоставимые даты и показатели. Не смешивайте рекламные показы и просмотры контента.'},
  email:{url:'',verified:false,where:'Путь в текущем интерфейсе сервиса рассылок не подтверждён. Проверьте официальный раздел справки именно вашего сервиса и ID рассылки перед изменением.'},
  yandex_seo:{url:'https://yandex.ru/support/webmaster/ru/service/search-queries',verified:true,where:'Яндекс Вебмастер → Эффективность → Статистика поисковых запросов: проверьте сайт, период, запрос и страницу, показы, клики, CTR и позицию. Изменение относится к странице и её содержанию; рекламные ставки здесь неприменимы.'},
  google_seo:{url:'https://support.google.com/webmasters/answer/7576553?hl=ru',verified:true,where:'Search Console → Эффективность: выберите период, запрос или страницу; сравните клики, показы, CTR и среднюю позицию. Проверяйте индексацию и содержание страницы по официальной справке.'},
  metrika:{url:'https://yandex.ru/support/metrica/ru/reports/report-general',verified:true,where:'Яндекс Метрика → Отчеты: выберите счетчик, период, группировки и метрики. Для выгрузки CSV/XLSX используйте линейный список таблицы и экспорт; сверяйте те же сегменты. Это статистика сайта, а не настройки Директа.'},
  analytics:{url:'https://support.google.com/analytics/answer/9317657?hl=ru',verified:true,where:'Google Analytics → Отчеты → Отправка отчета → Скачать файл → CSV. Проверьте ресурс, период и показатели. Эти данные не подтверждают принадлежность к платной рекламе без канала источника.'},
  google_business:{url:'https://support.google.com/business/answer/9918094?hl=ru',verified:true,where:'Откройте профиль компании → Эффективность → выберите период → Применить. Сверьте просмотры, запросы, звонки и маршруты; поисковыми запросами профиля нельзя управлять напрямую.'},
  yandex_business:{url:'https://yandex.ru/support/business/ru/',verified:false,where:'Используйте официальный профиль организации и справку Яндекс Бизнеса. Текущий путь к статистике карточки/отзывов не подтвержден; проверьте его и ID организации до изменения. Настройки Директа к этому источнику не относятся.'},
  other:{url:'',verified:false,where:'Точный путь изменения в интерфейсе этого инструмента не подтверждён. Откройте официальный кабинет источника отчёта, найдите объект по исходному ID и проверьте актуальную инструкцию платформы. Не выполняйте предложенное изменение без проверки пути и значения.'},
});

// Export/import help is a read-only view. It does not own reports or analytics.
const G5_EVAL_EXPORT_SOURCES=Object.freeze({
 direct:['https://direct.yandex.ru/','https://yandex.ru/support/direct/ru/statistics/new-reports-wizard'],
 directExport:['https://direct.yandex.ru/','https://b2b.yandex.ru/adv/news/master-otchetov-minus-frazy-csv'],
 directGroups:['https://direct.yandex.ru/','https://yandex.ru/support/direct/ru/statistics/new-reports-wizard/settings/group-metrics'],
 directLibrary:['https://direct.yandex.ru/','https://yandex.ru/support/direct/ru/statistics/library'],
 directQueries:['https://direct.yandex.ru/','https://yandex.ru/support/direct/ru/statistics/library/search-queries'],
 directSites:['https://direct.yandex.ru/','https://yandex.ru/support/direct/ru/statistics/library/platforms-report'],
 webmaster:['https://webmaster.yandex.ru/','https://yandex.ru/support/webmaster/ru/service/queries-export'],
 metrika:['https://metrika.yandex.ru/','https://yandex.ru/support/metrica/ru/reports/report-general'],
 searchConsole:['https://search.google.com/search-console/','https://support.google.com/webmasters/answer/12919797'],
 searchConsoleMetrics:['https://search.google.com/search-console/','https://support.google.com/webmasters/answer/7576553?hl=ru'],
 analytics:['https://analytics.google.com/','https://support.google.com/analytics/answer/9317657?hl=ru'],
 googleAds:['https://ads.google.com/','https://support.google.com/google-ads/answer/2404176'],
 youtube:['https://studio.youtube.com/','https://support.google.com/youtube/answer/9717005?hl=ru'],
 vkAds:['https://ads.vk.ru/','https://ads.vk.ru/ru/help/statistics/report'],
 vkContent:['https://vk.com/','https://dev.vk.com/ru/method/stats.get'],
 meta:['https://business.facebook.com/','https://www.facebook.com/business/help'],
 telegramAds:['https://ads.telegram.org/','https://ads.telegram.org/getting-started'],
 telegramContent:['https://web.telegram.org/','https://core.telegram.org/api/stats'],
 email:['https://cp.unisender.com/','https://www.unisender.com/ru/support/reports/kak-skachat-otchet-po-svodnoj-analitike/'],
 emailDelivery:['https://cp.unisender.com/','https://www.unisender.com/ru/support/reports/delivery-report/'],
 tilda:['https://tilda.cc/','https://help-ru.tilda.cc/statistics'],
 googleBusiness:['https://business.google.com/','https://support.google.com/business/answer/9918094?hl=ru'],
 yandexBusiness:['https://business.yandex.ru/','https://yandex.ru/support/business/ru/'],
});
const G5_EVAL_EXPORT_DIRECT=Object.freeze([
 {id:'campaigns',title:'Общая эффективность кампаний',source:'directLibrary',columns:['№ кампании','Показы','Клики','Расход','Конверсии'],group:'№ кампании, Название кампании',purpose:'Сопоставить кампании, расходы и результаты за один период.',path:'Статистика → Мастер отчётов; для готового представления откройте Библиотеку отчётов и отчёт по перфоманс-кампаниям.'},
 {id:'queries',title:'Поисковые запросы',source:'directQueries',columns:['№ кампании','Поисковый запрос','Показы','Клики','Расход','Конверсии'],group:'Таргетинги → Поисковые запросы → Поисковый запрос; № кампании; при наличии — № группы и № объявления',purpose:'Сопоставить реальные запросы с семантикой и объявлениями, найти запросы без результата.',path:'Статистика → Библиотека отчётов → Поисковые запросы.',placement:'Поиск'},
 {id:'targetings',title:'Таргетинги / условия показа',source:'directGroups',columns:['№ кампании','Условие показа','Показы','Клики','Расход','Конверсии'],group:'Таргетинги; Тип условия показа; № кампании и № группы',purpose:'Разобрать ключевые фразы и условия, по которым появились показы и клики.',path:'Статистика → Мастер отчётов → Группировки и метрики.',placement:'Поиск',mapping:'Название конкретного условия в копии файла должно быть столбцом «Условие показа». Только названия группировок без значений условий не дают такую детализацию.'},
 {id:'ads',title:'Объявления',source:'direct',columns:['№ кампании','№ объявления','Показы','Клики','Расход','Конверсии'],group:'№ кампании, № группы, № объявления; Площадки — если нужна детализация',purpose:'Оценить конкретное объявление по исходному ID и сопоставить его с материалами Gate3.',path:'В списке кампаний перейдите на уровень «Объявления», выделите нужные строки и откройте «Статистика»; либо Статистика → Мастер отчётов.'},
 {id:'sites',title:'Площадки РСЯ',source:'directSites',columns:['№ кампании','Площадка','Показы','Клики','Расход','Конверсии'],group:'Тип площадки, Название площадки, № кампании, Название кампании',purpose:'Сравнить конкретные сайты и приложения по расходу и результату.',path:'Статистика → Библиотека отчётов → Площадки.',placement:'Сети',mapping:'В копии выгрузки переименуйте «Название площадки» в «Площадка». Сохраните исходный файл: это адаптация заголовка для существующего импорта, не новая выгрузка и не пересчёт.'},
]);
const G5_EVAL_EXPORT_REPORTS=Object.freeze({
 yandex_organic:[{id:'seo',title:'Запросы и страницы органического поиска',source:'webmaster',columns:['Дата','URL','Запрос','Показы','Клики','Позиция'],purpose:'Увидеть запрос, посадочную страницу и фактические органические показатели; без рекомендаций о рекламных ставках.',steps:['Выберите подтверждённый сайт в Яндекс Вебмастере.','Эффективность → Расширенная аналитика поисковых запросов по URL (β).','Укажите даты и регион. Вставьте URL анализируемых страниц, по одному в строке; берите их из своего сайта.','Нажмите «Подготовить аналитику». После готовности найдите отчёт в таблице и нажмите «Скачать»; формат отчёта — CSV.'],limit:'Подготовка обычно занимает30мин–2ч, иногда до24ч; доступна история550дней и дневной лимит сервиса. Не покупайте расширенный доступ для выполнения этой инструкции. CTR, если он отсутствует в источнике, не выдумывайте.'}],
 yandex_metrika:[{id:'site-traffic',title:'Визиты и цели сайта',source:'metrika',columns:['URL','Визиты','Конверсии'],purpose:'Сравнить страницы, визиты и выбранную цель; это измерение сайта, не отчёт рекламного кабинета.',steps:['Выберите счётчик своего сайта.','Отчеты → Создать отчет → Отчёт; выберите данные по визитам.','Добавьте группировку страницы/URL и метрики «Визиты» и только одну фактически настроенную цель. Укажите даты и сегмент; цель берите из настроек счётчика.','Отобразите таблицу линейным списком и используйте значок экспорта таблицы; сохраните CSV или XLSX.'],mapping:'Сохраните один лист. Столбец страницы в рабочей копии назовите «URL», а число достижений выбранной цели — «Конверсии». В предпросмотре укажите её точное исходное название; визит и посетитель не взаимозаменяемы.'}],
 google_organic:[{id:'queries',title:'Поисковые запросы Search Console',source:'searchConsole',columns:['Поисковый запрос','Клики','Показы','CTR','Позиция'],purpose:'Анализировать органические запросы сайта; рекламные расходы к этому отчёту не относятся.',steps:['Выберите ресурс сайта в Search Console.','Откройте отчёт эффективности результатов поиска и вкладку запросов; выберите даты, тип поиска и фильтры страны/устройства только если они нужны этому срезу.','Включите клики, показы, средний CTR и среднюю позицию. Отфильтруйте одну страницу, если нужна связка запрос → URL.','Нажмите значок экспорта (Export) и выберите CSV или Microsoft Excel.'],mapping:'Если скачан ZIP, распакуйте его. Из XLSX сохраните только таблицу запросов как CSV. Заголовок запросов в рабочей копии назовите «Поисковый запрос», средней позиции — «Позиция». ID объекта — выбранный ресурс/URL из Search Console, не рекламная кампания.',limit:'Таблица может быть ограничена1000примеров строк; итог диаграммы может отличаться от суммы строк. Значения «~»/«-» при экспорте могут превратиться в0: сверяйте с интерфейсом, не трактуйте такой0 как подтверждённый факт.'},
 {id:'pages',title:'Страницы Search Console',source:'searchConsoleMetrics',columns:['URL','Клики','Показы','CTR','Позиция'],purpose:'Найти страницы с низкими кликами или позициями без смешивания с таблицей запросов.',steps:['Выберите тот же ресурс сайта.','Откройте отчёт эффективности результатов поиска, выберите даты и вкладку страниц.','Оставьте тот же тип поиска и те же фильтры; включите клики, показы, CTR и позицию.','Используйте Export → CSV или Microsoft Excel; из многолистового файла оставьте только таблицу страниц.'],mapping:'Заголовок адреса страницы в копии должен быть «URL», средней позиции — «Позиция». Таблицы запросов и страниц одного отчёта не объединяйте в один файл и не складывайте их итоги.',limit:'Действует ограничение строк экспорта Search Console; файл может быть неполной детализацией.'}],
 google_analytics:[{id:'ga4',title:'GA4: сеансы и выбранное событие',source:'analytics',columns:['URL','Сеансы'],purpose:'Получить фактические визиты/сеансы страниц; ключевое событие не становится заявкой автоматически.',steps:['Выберите нужный ресурс GA4 и убедитесь, что есть доступ не ниже «Читатель».','Отчеты → откройте опубликованный отчёт с нужной таблицей; выберите страницу/URL или кампанию, период и фильтры.','Оставьте сеансы и нужный показатель события. Название события и ID ресурса берите из GA4.','В правом верхнем углу нажмите «Отправка отчета» → «Скачать файл» → «Скачать CSV».'],mapping:'Оставьте одну таблицу с заголовками: «URL» и «Сеансы» (или «Визиты»). Для кампаний используйте «Campaign ID». Иные названия метрик требуют адаптации копии, а значение/название события — проверки в предпросмотре.',limit:'PDF не импортируется. Раздел «Настройка отчета» не предназначен для экспорта: вернитесь в опубликованный отчёт. Прямой импорт произвольных исследований GA4 не подтверждён.'}],
 google_search:[{id:'search',title:'Google Ads: поисковые кампании',source:'googleAds',columns:['Campaign ID','Impressions','Clicks','Cost','Conversions'],purpose:'Сравнить расходы и результат Search отдельно от Display.',steps:['Выберите рекламный аккаунт Google Ads.','Откройте таблицу кампаний и оставьте тип Search / Поисковая сеть; выберите нужные кампании по ID.','Задайте даты; настройте столбцы Campaign ID, Impressions, Clicks, Cost, Conversions. При разбивке по группам/объявлениям оставьте их ID.','Выберите одну нужную конверсионную цель и не объединяйте два периода в общие столбцы.','Над таблицей справа нажмите значок скачивания → Download → CSV или XLSX.'],mapping:'Если локализованный столбец расхода называется иначе, переименуйте его в «Расход» в копии. Не подменяйте Clicks показателем Interactions; валюту и часовой пояс берите из аккаунта.'}],
 google_display:[{id:'display',title:'Google Ads: медийные кампании',source:'googleAds',columns:['Campaign ID','Impressions','Clicks','Cost','Conversions'],purpose:'Оценить Display отдельно от поиска; площадки анализируются только при фактической детализации Placement.',steps:['Выберите аккаунт Google Ads и откройте таблицу кампаний.','Установите фильтр типа Display / Контекстно-медийная сеть и выберите нужные ID.','Задайте даты, столбцы Campaign ID, Impressions, Clicks, Cost, Conversions; для существующего отчёта площадок сохраните колонку Placement.','Оставьте ту же цель, валюту и часовой пояс, что в сравниваемом отчёте.','Над таблицей используйте значок скачивания → Download → CSV или XLSX.'],limit:'Точный отдельный маршрут к отчёту площадок в текущем интерфейсе здесь не подтверждён; не заменяйте его придуманным пунктом меню.'}],
 youtube_content:[{id:'video',title:'YouTube: органический контент и видео',source:'youtube',columns:['ID публикации','Просмотры'],purpose:'Увидеть просмотры конкретных видео, отдельно от видеорекламы Google Ads.',steps:['Откройте Творческую студию и выберите свой канал.','Инсайты → под нужным отчётом «Расширенный режим» или «Подробнее».','Выберите канал/видео, период, разбивку по контенту и показатель просмотров; ID видео возьмите из исходного видео/файла.','Нажмите «Экспортировать текущее представление» вверху страницы и выберите CSV, если он предложен; иной неподдержанный формат не загружайте.'],mapping:'В копии назовите идентификатор видео «ID публикации», число просмотров — «Просмотры». Не переименовывайте часы просмотра в показы. Если ID отсутствует в файле, в предпросмотре нужен проверенный ID выбранного видео.',limit:'Максимум500строк в скачанном отчёте. Формат JSON API GURU не импортирует; API не подключается этой инструкцией.'}],
 youtube_video:[{id:'video-ads',title:'Google Ads: видеореклама YouTube',source:'googleAds',columns:['Campaign ID','Impressions','Clicks','Cost'],purpose:'Получить рекламные показы, клики и расходы, не прибавляя органические просмотры Studio.',steps:['Выберите рекламный аккаунт Google Ads.','Откройте таблицу видеокампаний; оставьте только фактические кампании YouTube по ID.','Выберите период и нужные столбцы; просмотры сохраняйте отдельным показателем Views, если он выгружается.','Используйте значок скачивания над таблицей → Download → CSV или XLSX.'],mapping:'У GURU просмотры должны иметь заголовок «Просмотры» или Views; они не заменяют Impressions. Не используйте для рекламы органическую выгрузку Studio.'}],
 email:[{id:'mail-summary',title:'Unisender: сводная аналитика рассылок',source:'email',columns:['Campaign ID','Sent','Delivered','Opens','Clicks','Unsubscribes'],purpose:'Оценить отправку, доставку, открытия, переходы и отписки конкретной рассылки.',steps:['Откройте свой аккаунт Unisender.','Рассылки → Аналитика → «По рассылкам».','Выберите даты и нужные рассылки; не смешивайте статистику по рассылкам с вкладкой «По спискам».','Нажмите «Скачать отчет по рассылкам» → CSV или XLSX.','Откройте «Уведомления» (колокольчик) или письмо на почте аккаунта, перейдите по ссылке и скачайте файл.'],mapping:'В копии приведите числовые столбцы к Sent, Delivered, Opens, Clicks, Unsubscribes; ID рассылки — к Campaign ID. Названия не подтверждают ID: получите его из выбранной рассылки. Проценты открытий не подставляйте вместо количества.',limit:'CSV/XLSX отчёта доставки содержит строки получателей и статусы: напрямую как сводные метрики он не поддерживается. PDF/архив также не импортируются; автоматического подсчёта статусов получателей в GURU нет.'}],
});
function g5EvalExportReports(tool){
 if(g5EvalFamily(tool)==='yandex_direct')return G5_EVAL_EXPORT_DIRECT.filter(r=>tool==='yandex_direct'||tool==='yandex_search'&&r.id!=='sites'||tool==='yandex_rsya'&&['sites','campaigns','ads'].includes(r.id));
 if(G5_EVAL_EXPORT_REPORTS[tool])return G5_EVAL_EXPORT_REPORTS[tool];
 const profiles={
  vk_ads:['vkAds','VK Реклама: рекламная статистика',['Campaign ID','Показы','Клики','Расход','Конверсии'],'Текущий путь экспорта VK Рекламы не подтверждён: официальная страница отчётов недоступна при проверке. Названия разделов и кнопок нужно сверить по справке до выгрузки.'],
  vk_content:['vkContent','VK: органическая статистика сообщества',['ID публикации','Просмотры','Реакции','Комментарии','Репосты'],'Экспорт статистики сообщества через текущий интерфейс не подтверждён. Документация API не означает поддержку его JSON в GURU; рекламный отчёт VK не заменяет статистику публикаций.'],
  meta_ads:['meta','Meta Ads: рекламные кампании',['Campaign ID','Показы','Клики','Расход','Конверсии'],'Точный маршрут и кнопки экспорта Ads Manager требуют проверки в официальной справке: закрытая документация не была доступна. Не обещаем совместимость любой выгрузки Meta.'],
  instagram_content:['meta','Instagram: органический контент',['ID публикации','Просмотры','Охват','Реакции'],'Экспорт органических данных Instagram из Meta Business Suite не подтверждён. Архив «Скачать информацию» с HTML/JSON не является импортируемой аналитической таблицей.'],
  facebook_content:['meta','Facebook: органический контент',['ID публикации','Просмотры','Охват','Реакции','Репосты'],'Экспорт органических данных Facebook из Meta Business Suite требует проверки. Не используйте рекламные расходы Meta Ads как органическую статистику страницы.'],
  telegram_ads:['telegramAds','Telegram Ads: статистика объявления',['Campaign ID','Показы','Расход','Конверсии'],'Официальная справка подтверждает вкладку Statistics выбранного объявления, но не CSV/XLSX-экспорт. Кнопка экспорта не подтверждена. HTML/JSON и скриншоты не импортируются.'],
  telegram_content:['telegramContent','Telegram: статистика канала и публикаций',['ID публикации','Просмотры','Реакции','Репосты'],'Доступ к статистике зависит от прав администратора и доступности функции канала. Файловый CSV/XLSX-экспорт не подтверждён; экспорт истории чата HTML/JSON не является отчётом для GURU.'],
  telegram_seeding:['telegramContent','Telegram: результаты конкретного посева',['ID публикации','Просмотры','Расход'],'Единого подтверждённого нативного файла посевов нет. Нужен фактический отчёт владельца размещения с ID публикации, периодом и расходом; стоимость брать из подтверждённого размещения, не из просмотров.'],
  site:['tilda','Сайт: результаты страниц',['URL','Визиты','Конверсии'],'Нативный файловый экспорт текущей статистики Tilda не подтверждён. Данные Метрики/GA4 загружайте в их собственные подразделы, не переназначая источник в «Сайт и контент».'],
  articles_cases:['tilda','Статьи и кейсы: результаты страницы',['URL','Визиты','Конверсии'],'Выгрузка списка статей не содержит статистику посещений. Нативный экспорт аналитики CMS не подтверждён; Метрика/GA4 имеют отдельные инструкции и подразделы.'],
  yandex_business:['yandexBusiness','Яндекс Бизнес: карточка организации',['Campaign ID','Просмотры','Звонки','Маршруты'],'Точный файловый экспорт статистики карточки не подтверждён. Рекламная выгрузка Директа не является статистикой организации.'],
  review_collection:['yandexBusiness','Отзывы: проверяемые результаты организации',['Campaign ID','Конверсии'],'Экспорт отзывов не подтверждён; текст отзыва и рейтинг не являются показами или конверсиями. Не создавайте показатели из текстового списка отзывов.'],
  google_business:['googleBusiness','Google Business Profile: эффективность',['Campaign ID','Просмотры','Звонки','Маршруты'],'Подтверждён просмотр: профиль компании → «Эффективность» → период → «Применить». Текущий файловый экспорт не подтверждён; общие взаимодействия не переименовывайте в уникальные конверсии.'],
  online_chat:[null,'Онлайн-чат: обращения',['Campaign ID','Конверсии'],'Подтверждённого экспортного формата выбранного сервиса нет. CSV/JSON списка переписок не превращается в число заявок автоматически; точный сервис и определение обращения должны быть известны.'],
  online_payment:[null,'Оплаты: подтверждённые продажи',['Campaign ID','Paid orders','Revenue'],'Не выбран единый платёжный провайдер для этой инструкции. Путь выгрузки зависит от фактического сервиса. Статус заказа не подтверждает оплату; валюта и выручка — из платёжного отчёта.'],
  abandoned_cart:['email','Письма о брошенной корзине',['Campaign ID','Sent','Delivered','Opens','Clicks'],'Отдельный экспорт зависит от сервиса автоматизации. Общий отчёт рассылок не подтверждает, что письмо относится к брошенной корзине; нужна достоверная связь сценария и ID.'],
  referral:[null,'Реферальная программа: подтверждённые результаты',['Campaign ID','Paid orders','Revenue'],'Без выбранного сервиса нет подтверждённого пути экспорта. Не складывайте заказ по реферальной программе с тем же заказом из другого источника как независимые продажи.'],
  loyalty:[null,'Лояльность: подтверждённые результаты',['Campaign ID','Paid orders','Revenue'],'Сервис лояльности должен быть известен; единый нативный экспорт не подтверждён. Баллы и скидки не являются выручкой.'],
  pr:[null,'PR: публикации и фактические переходы',['ID публикации','Визиты'],'Единого официального экспорта для всех издателей нет. Нужен отчёт конкретного издания/счётчика с URL публикации и датами; оценочный охват не подставляйте как измеренные показы.'],
 };
 const p=profiles[tool]||[null,G5_EVAL_TOOLS[tool]?.[1]||'Отчёт источника',['Campaign ID','Конверсии'],'Сервис и его формат экспорта не подтверждены; автоматическая интеграция не заявляется.'];
 return [{id:'verified-file',title:p[1],source:p[0],columns:p[2],purpose:'Показать только фактически предоставленные показатели выбранного инструмента.',limit:p[3],unverified:true,steps:[]}];
}
function g5EvalExportContext(tool,scope,productId){
 const g5=state.gate5||{},filters=g5.ui?.filters||{};
 const campaign=(g5.campaignRegistry||[]).find(c=>c.id===filters.campaignId&&(!productId||gate5CampaignProductIdV230(c)===productId)&&(g5EvalToolMatches(c.evaluation?.tool||g5EvalTool(c.platform+' '+c.type),tool)||(g5.periodSnapshots||[]).some(s=>s.campaignId===c.id&&g5EvalToolMatches(s.evaluation?.tool,tool))));
 const [rangeStart,rangeEnd]=String(filters.periodRange||'').split('|');
 return {tool,scope,productId,companyId:state.project?.id||'',companyName:state.project?.name||'Компания',productName:guruV194Product(productId,state)?.name||'',campaignId:campaign?.id||'',campaignExternalId:campaign?.cabinetId||'',accountId:campaign?.evaluation?.accountId||'',periodStart:filters.periodFrom||rangeStart||'',periodEnd:filters.periodTo||rangeEnd||''};
}
function g5EvalToolLabel(tool){
  return ({yandex_direct:'Кампании и все места показа',yandex_search:'Поиск',yandex_rsya:'РСЯ',yandex_organic:'Яндекс Вебмастер',google_organic:'Google Search Console'})[tool]||G5_EVAL_TOOLS[tool][1];
}
function g5EvalToolCategory(tool){
  if(tool==='yandex_organic'||tool==='google_organic')return 'Органический поиск';
  return ({paid:'Реклама',organic:'Контент',measurement:'Аналитика',earned:'Публикации',owned:'Сервисы'})[G5_EVAL_TOOLS[tool][2]]||'Другие инструменты';
}
function g5EvalExportGuide(tool,scope,productId){return `<details class="g5-eval-export-guide g2u-related" data-ui-keeper-key="${escapeAttr(['g5-export-guide',scope,productId,tool].join(':'))}" data-g5-eval-export-guide="${escapeAttr(tool)}" data-scope="${escapeAttr(scope)}" data-product-id="${escapeAttr(productId)}"><summary>Как выгрузить и импортировать отчёт</summary><div class="g2u-guide-content" data-g5-eval-export-body></div></details>`;}
function g5EvalExportGuideBody(tool,scope,productId){
 const context=g5EvalExportContext(tool,scope,productId),esc=escapeHtml,list=rows=>`<ol>${rows.map(r=>`<li>${esc(r)}</li>`).join('')}</ol>`;
 const yandex=G5_EVAL_TOOLS[tool][0]==='Яндекс';
 const toolPath=(g5EvalFamily(tool)==='yandex_direct'?
   ['Яндекс','Реклама','Яндекс Директ',...(tool==='yandex_direct'?[]:[g5EvalToolLabel(tool)])]:
   yandex&&tool!=='yandex_organic'?[g5EvalToolLabel(tool)]:
   [G5_EVAL_TOOLS[tool][0],g5EvalToolCategory(tool),g5EvalToolLabel(tool)]).join(' → ');
 const period=context.periodStart&&context.periodEnd?`${context.periodStart} — ${context.periodEnd}`:'период ещё не выбран: задайте его во внешнем сервисе и сверьте в предпросмотре GURU';
 const scopeName=scope==='product'?`Продукт / Услуга: ${context.productName||productId} · product_id: ${productId}`:`Компания: ${context.companyName}`;
 const text=`${G5_EVAL_TOOLS[tool][0]} → ${G5_EVAL_TOOLS[tool][1]} · ${scopeName} · кампания: ${context.campaignExternalId||'не выбрана'} · кабинет: ${context.accountId||'определяется источником'} · ${period}`;
 return `<p data-g5-eval-guide-context>${esc(text)}</p>`+g5EvalExportReports(tool).map(report=>{
  const source=G5_EVAL_EXPORT_SOURCES[report.source],sources=[report.source],placement=report.placement||(tool==='yandex_search'?'Поиск':tool==='yandex_rsya'?'Сети':'');if(g5EvalFamily(tool)==='yandex_direct')sources.push('directExport');
  let steps=[];
  if(source)steps.push(`Откройте официальный сервис по ссылке над шагами. Выберите свой аккаунт${context.accountId?' с ID '+context.accountId:''}; принадлежность проверьте до выгрузки.`);
  if(g5EvalFamily(tool)==='yandex_direct')steps.push(report.path,`Оставьте кампанию ${context.campaignExternalId||'по её фактическому № из списка кампаний'}, при необходимости группу/объявление. Укажите период: ${period}.`,`В «Группировки и метрики» задайте: ${report.group}. Метрики: Показы, Клики, Расход и Конверсии по одной выбранной цели.`,placement?`Для этого отчёта оставьте место показа «${placement}». ЕПК — тип кампании, а Поиск/Сети — её размещения; ID кампании не меняется.`:'Если нужен общий итог ЕПК, оставьте все нужные места показа в одном отчёте; не прибавляйте к итогу его собственную детализацию.',`В настройках проверьте цель, атрибуцию, валюту, часовой пояс и учёт НДС по данным кабинета. Для сравнения используйте одинаковые определения; значения не придумывайте.`,`Нажмите «Скачать»; выберите CSV или XLSX. Если загружается один формат автоматически, настройки скачивания определяют его. Сравнение двух периодов выгрузите отдельными файлами.`);
  else steps.push(...report.steps);
  if(report.unverified)steps.push('Путь внешнего экспорта требует проверки. Не ищите выдуманную кнопку: откройте справку своего сервиса и проверьте доступность нужного файла. Если файла нет, этот путь нельзя считать выполненным.');
  steps.push('Найдите файл в папке загрузок браузера (обычно «Загрузки»). Сохраните неизменённый оригинал; для адаптации заголовков создайте отдельную копию.',
   `Откройте копию в табличном редакторе. Для этого отчёта нужны столбцы: ${report.columns.join(', ')}. Доступные метрики должны быть числами; отсутствующую конверсию или расход оставьте пустыми. Не заменяйте числа процентами и неизвестные значения нулями.`,
   ...(report.mapping?[report.mapping]:[]),
   'Если XLSX содержит несколько аналитических таблиц, сохраните нужный лист отдельно как CSV/XLSX. ZIP распакуйте; PDF, HTML, JSON, изображения и ссылки на Google Таблицы загрузкой файла не поддерживаются.',
   `Вернитесь в Gate4 → ${scope==='product'?'Продукт / Услуга':'Компания'} → ${toolPath}. Выбранный контекст уже передаётся общему импорту.`,
   'Нажмите расположенную сразу под этой инструкцией кнопку «Импортировать отчёт» и выберите подготовленный файл.',
   `В предпросмотре проверьте инструмент, ID кампании/страницы, даты (${period}), показатели и пропуски. Если даты отсутствуют, заполните «Начало периода» и «Конец периода» по исходному отчёту; если они уже подставлены, только сверьте. ID кабинета, валюту ISO и часовой пояс берите из источника.`,
   scope==='product'?`Проверьте подтверждённый product_id ${productId}: он должен быть в файле или достоверной связи. Сам выбор продукта не доказывает принадлежность. Не присваивайте ему чужую кампанию.`:'Неатрибутированные данные оставьте компании. Не назначайте продукт по сходству названия кампании.',
   'Для повторного файла оставьте «Оставить существующий»; для исправленного периода явно выберите обновление с сохранением истории.',
   'Только после устранения замечаний отметьте «Источник, период, определения и принадлежность проверены», затем нажмите «Импортировать» (или «Продолжить» для повтора).',
   'Откройте «Фактические результаты» и «План, факт и отклонение», затем «История импортов». ИИ-анализ запускается отдельно и не подтверждает корректность исходного файла.');
  const checks=[`В файле есть заголовки ${report.columns.join(', ')} и хотя бы одна строка действительных чисел. Сверьте ID, число строк, даты и источник с исходным сервисом.`,
   'Расход и конверсии сверяйте по одной валюте, цели, часовому поясу и периоду. Итоговые строки и детализацию одного отчёта не считайте отдельными кампаниями.',
   'Если показатель не распознан, отмените импорт: проверьте лист, заголовки, формат числа и разделитель в копии файла. Не исправляйте источник/платформу принудительно. При неизвестном пути обратитесь к официальной справке конкретного сервиса.',
   'После подтверждения над аналитикой выбранного инструмента появится статус «Загружено». «Последняя загрузка» показывает дату и время успешного импорта; сверьте их с историей. Период отчёта проверяйте отдельно. Статус в истории — «Импортирован» либо «Обновлён с историей»; факты находятся в выбранном подразделе с правильными ID и периодом. При ошибке история не является доказательством успешной загрузки.',
   'Проверка повтора: тот же файл и тот же набор кампаний за тот же период с режимом «Оставить существующий» не увеличивают число активных снимков и итоговый расход.',
   'Готово: источник и принадлежность подтверждены; исходные значения совпадают с предпросмотром и результатами; история сохранена; дубль не добавлен. При неподтверждённом экспорте или ошибке распознавания критерий не выполнен.'];
  if(report.limit)checks.unshift(report.limit);
  const refs=sources.filter(Boolean).map(key=>`<p><a href="${escapeAttr(G5_EVAL_EXPORT_SOURCES[key][1])}" target="_blank" rel="noopener noreferrer">Официальная справка${report.unverified?' · путь экспорта требует проверки':''}</a></p>`).join('');
  const entry=source?`<p><a href="${escapeAttr(source[0])}" target="_blank" rel="noopener noreferrer">Открыть официальный сервис</a></p>`:'<p>Конкретный сервис не подтверждён: прямую ссылку на кабинет и точный путь экспорта нужно определить по выбранному в Gate3 источнику.</p>';
  return `<details data-g5-eval-export-report="${escapeAttr(report.id)}"><summary>${esc(report.title)}${report.unverified?' · экспорт не подтверждён':''}</summary>${g5EvalInstructionSections(`<p>${esc(report.purpose)}</p><p>Нужен ${report.unverified?'подтверждённый подготовленный':'табличный'} отчёт: ${esc(report.title)}. Показатели: ${esc(report.columns.join(', '))}. Результат — факты и применимые сравнения этого инструмента в Gate4.</p>`,entry+list(steps)+refs+`<p>Справка проверена18.11.2026. Закрытые кабинеты не проверялись; неподтверждённые шаги отмечены отдельно.</p>`,list(checks))}</details>`;
 }).join('');
}
document.addEventListener('toggle',event=>{const guide=event.target;if(!guide?.matches?.('[data-g5-eval-export-guide]')||!guide.open)return;guide.querySelector('[data-g5-eval-export-body]').innerHTML=g5EvalExportGuideBody(guide.dataset.g5EvalExportGuide,guide.dataset.scope,guide.dataset.productId);},true);
function g5EvalDocKey(tool){
  const exact={yandex_organic:'yandex_seo',google_organic:'google_seo',yandex_metrika:'metrika',google_analytics:'analytics',google_business:'google_business',yandex_business:'yandex_business',review_collection:'yandex_business',youtube_content:'youtube',youtube_video:'google',email:'email',abandoned_cart:'email',yandex_direct:'yandex',yandex_search:'yandex',yandex_rsya:'yandex',google_search:'google',google_display:'google',meta_ads:'meta',telegram_ads:'telegram',vk_ads:'vk'};
  return exact[tool]||'other';
}
function g5EvalCard(observation,scope,part='facts'){const o=observation,m=o.metrics,finance=g5EvalFinance(o),plan=g5EvalPlan(o),forecast=g5EvalForecast(o),esc=escapeHtml;const units={spend:o.currency||'валюта неизвестна',actualRevenue:o.currency||'валюта неизвестна',impressions:'показов',reach:'человек',clicks:'кликов',visits:'визитов',conversions:'конверсий',orders:'заказов'};const metrics=Object.keys(G5_EVAL_METRICS).filter(k=>!['margin','orders','actualRevenue'].includes(k)&&(G5_EVAL_TOOLS[o.tool]?.[2]==='paid'&&['impressions','reach','clicks','visits','conversions','spend'].includes(k)||m[k]!==null&&m[k]!==undefined||['impressions','clicks'].includes(k)&&!['email','crm'].includes(o.tool)));
  const rows=metrics.map(key=>{let planned=null;try{planned=plan.comparable?g5EvalNumber(plan.source[key]??(key==='spend'?plan.source.budget:null)):null;}catch{}const delta=g5EvalDeviation(planned,m[key]);return `<tr><th>${esc(G5_EVAL_METRICS[key])}<small>${esc(units[key]||'шт.')}</small></th><td>${g5EvalFormat(planned)}</td><td>${g5EvalFormat(m[key])}</td><td>${g5EvalFormat(delta.absolute)}${delta.relative!==null?` (${g5EvalFormat(delta.relative*100,'%')})`:''}</td></tr>`;}).join('');
  const dynamics=g5EvalDynamics(o);const linkOptions=Object.entries(state.gate4Production?.campaigns||{}).filter(([,p])=>p.product===o.productId).map(([key,p])=>`<option value="${escapeAttr(key)}"${plan.key===key?' selected':''}>${esc(p.campaignName||p.channelKey||key)} · ID ${esc(key)}</option>`).join('');
  const html=`<article class="g5-eval-tool" data-g5-eval-observation="${escapeAttr(o.snapshot.id)}" data-product-id="${escapeAttr(o.productId)}"><h4>${esc(G5_EVAL_TOOLS[o.tool]?.[1]||o.tool)} · ${esc(o.campaign.name)}</h4><p>${esc(o.periodStart)} — ${esc(o.periodEnd)} · ${esc(o.currency||'валюта не подтверждена')} · ${esc(o.timeZone||'часовой пояс не подтверждён')} · ${esc(({paid:'Платное продвижение',organic:'Органическое продвижение',owned:'Собственный канал',earned:'Публикации'})[G5_EVAL_TOOLS[o.tool]?.[2]]||'Другой источник')} · product_id: ${esc(o.productId||'не атрибутировано')}</p><p>Источник: ${esc(o.source||'не указан')}; ID: ${esc(o.campaign.cabinetId)}; тип кампании: ${esc(o.snapshot.evaluation?.campaignType||o.campaign.campaignType||'не подтверждён')}; определение конверсии: ${esc(o.definition||'не подтверждено')}</p><div class="gate5-table-wrap"><table class="gate5-table"><thead><tr><th>Показатель / единица</th><th>План</th><th>Факт</th><th>Отклонение</th></tr></thead><tbody>${rows}</tbody></table></div><details><summary>План, прогноз и источники Gate0–6</summary><p>${esc(plan.reason||'Подтверждённый план')}</p>${linkOptions?`<label>Подтверждённая связь с кампанией Gate3<select data-g5-eval-plan="${escapeAttr(o.campaign.id)}" data-tool="${escapeAttr(o.tool)}"><option value="">Связь не подтверждена</option>${linkOptions}</select></label>`:''}<p>Прогноз Gate6: ${forecast?esc(forecast.id)+' · '+esc(forecast.metric||'показатель')+' · '+g5EvalFormat(forecast.forecastValue,forecast.result?.unit||'')+' · исходный снимок не пересчитывается':'Нет исторического прогноза с совпадающими ID, периодом, валютой, часовым поясом и определением.'}</p><p>Текущий план без подтверждённого периода не считается историческим планом. План и прогноз не заменяются фактом.</p><button type="button" data-g5-eval-source="gate-0">Стратегия Gate0</button> <button type="button" data-g5-eval-source="gate-1">Аналитика Gate1</button> <button type="button" data-g5-eval-source="gate-2">Измерение Gate2</button> <button type="button" data-g5-eval-source="gate-4">Реализация Gate3</button> <button type="button" data-g5-eval-source="gate-8">Прогноз Gate6</button></details><details><summary>Динамика сопоставимого периода</summary>${dynamics?`<p>${escapeHtml(dynamics.periodStart)} — ${escapeHtml(dynamics.periodEnd)}</p>${Object.entries(dynamics.metrics).map(([key,d])=>`<p>${escapeHtml(G5_EVAL_METRICS[key])}: ${g5EvalFormat(d.absolute)}; ${g5EvalFormat(d.relative===null?null:d.relative*100,'%')}</p>`).join('')}`:'<p>Нет предыдущего периода той же длительности и с теми же определениями, валютой, часовым поясом и кампанией.</p>'}</details><details><summary>Финансовая оценка</summary><p>Выручка: ${g5EvalFormat(finance.revenue,o.currency)}; оплаченные продажи: ${g5EvalFormat(finance.orders,'шт.')}; валовая прибыль: ${g5EvalFormat(finance.gross,o.currency)}; результат после маркетинга: ${g5EvalFormat(finance.profit,o.currency)}</p><p>CPA: ${g5EvalFormat(finance.cpa,o.currency)}; CAC: ${g5EvalFormat(finance.cac,o.currency)}; ROAS: ${g5EvalFormat(finance.roas,'×')}; DRR: ${g5EvalFormat(finance.drr===null?null:finance.drr*100,'%')}; ROMI: ${g5EvalFormat(finance.romi===null?null:finance.romi*100,'%')}</p><p>Расчёт расход/конверсия, расход/оплаченная продажа, выручка/расход и (валовая прибыль−расход)/расход использует native g5Div. Без подтверждённой маржи прибыль и ROMI не определены; отсутствие не заменяется нулём.</p></details><button type="button" class="btn secondary" data-g5-eval-ai="${scope}" data-tool="${o.tool}">ИИ · Анализ и оптимизация</button></article>`;
  const template=document.createElement('template');template.innerHTML=html;const article=template.content.firstElementChild;
  const details=[...article.querySelectorAll(':scope > details')],table=article.querySelector('.gate5-table-wrap');
  if(part==='plan')return details[0]?.outerHTML||'';
  if(part==='compare')return table.outerHTML+details.slice(1).map(d=>d.outerHTML).join('');
  // Facts keep actual values; the complete plan/fact/deviation table lives in comparison.
  for(const row of table.querySelectorAll('tr')){row.children[3]?.remove();row.children[1]?.remove();}
  details.forEach(d=>d.remove());article.querySelector('[data-g5-eval-ai]')?.remove();
  article.insertAdjacentHTML("beforeend", guruPassportMetricLink(o.productId, "current", "Показатели в Паспорте проекта"));
  return article.outerHTML;
}

function g5EvalActivities(productId=''){
  const channels=typeof g4LaunchChannels==='function'?g4LaunchChannels():[];
  return Object.entries(state.gate4Production?.campaigns||{}).filter(([,p])=>(!productId||p.product===productId)&&['campaignName','budget','objective','launchStatus','notes'].some(k=>g5EvalText(p[k]))).map(([key,p])=>{
    const channel=channels.find(c=>g4CampaignStateKey(p.product,c.key)===key);
    const tool=channel?g5EvalTool([channel.platform,channel.channel,channel.type].join(' ')):'';
    return {key,source:p,tool,platform:G5_EVAL_TOOLS[tool]?.[0]||'Другие направления'};
  });
}
function g5EvalRecords(o,workspace=state){
  return Object.values(workspace.gate5?.reports||{}).flat().filter(r=>
    !r.evaluation?.directCompanyAnalysis&&
    (r.campaignInternalId===o.campaign.id||!r.campaignInternalId&&r.campaignId===o.campaign.cabinetId)&&
    r.periodStart===o.periodStart&&r.periodEnd===o.periodEnd&&
    (!r.evaluation||r.evaluation.tool===o.tool&&r.evaluation.currency===o.currency&&r.evaluation.timeZone===o.timeZone&&r.evaluation.conversionDefinition===o.definition));
}
function g5EvalSourceRows(o){
  const records=g5EvalRecords(o);if(!records.length)return '';
  const keys=['date','groupId','adId','query','conditionName','impressions','clicks','ctr','position','visits','conversions','spend'];
  return `<details><summary>Группы, объявления, запросы и площадки · ${records.length} строк</summary><p>Детализация источника; повторно в итог не суммируется. Позиции и проценты отдельных строк не складываются.</p><div class="gate5-table-wrap"><table class="gate5-table"><thead><tr>${keys.map(k=>`<th>${escapeHtml(G5_EVAL_METRICS[k]||({position:'Позиция',ctr:'CTR',query:'Запрос',conditionName:'Площадка / условие'})[k]||k)}</th>`).join('')}</tr></thead><tbody>${records.map(r=>`<tr>${keys.map(k=>`<td>${escapeHtml(r[k]===null||r[k]===undefined?'Нет данных':String(r[k]))}</td>`).join('')}</tr>`).join('')}</tbody></table></div><details><summary>Все сохранённые исходные поля</summary><pre>${escapeHtml(JSON.stringify(records,null,2))}</pre></details></details>`;
}
// Navigation is derived from existing Gate3 definitions. No campaign/config records are created.
function g5EvalCatalog(productId=''){
  const result=new Map(Object.entries(G5_EVAL_TOOLS).filter(([id])=>!['other','crm','yandex_business','google_business','articles_cases','online_chat','online_payment','abandoned_cart','review_collection','referral','loyalty'].includes(id)).map(([id,row])=>[id,{id,platform:row[0],name:row[1],sourceIds:[]}]));
  const company=typeof G4_FIVE_A_COMPANY_V523==='undefined'?{}:G4_FIVE_A_COMPANY_V523;
  const aliases={pr_publications:'pr',articles_cases:'articles_cases',yandex_organization:'yandex_business',google_organization:'google_business',online_chat:'online_chat',online_payment:'online_payment',abandoned_cart:'abandoned_cart',email_crm:'email',review_collection:'review_collection',referral:'referral',loyalty:'loyalty'};
  if(!productId)for(const entry of Object.values(company).flat()){
    const id=aliases[entry.id];if(!id)continue;const row=G5_EVAL_TOOLS[id];
    if(!result.has(id))result.set(id,{id,platform:row[0],name:row[1],sourceIds:[]});
    result.get(id).sourceIds.push({id:entry.id,title:entry.title,service:entry.service});
  }
  for(const o of g5EvalObservations(state,productId))if(!result.has(o.tool))result.set(o.tool,{id:o.tool,platform:o.platform,name:G5_EVAL_TOOLS[o.tool]?.[1]||o.tool,sourceIds:[]});
  const disabled=typeof guruMarketingVisibility==='function'?guruMarketingVisibility(state):null;
  return [...result.values()].filter(item=>!disabled||guruMarketingToolVisible(item.id,state,disabled));
}
function g5EvalVisible(o,workspace=state){
  const f=workspace.gate5?.ui?.filters||{};
  return (!f.campaignId||o.campaign.id===f.campaignId)&&(!f.type||o.campaign.type===f.type)&&(!f.platform||o.campaign.platform===f.platform)&&(!f.periodFrom||o.periodStart>=f.periodFrom)&&(!f.periodTo||o.periodEnd<=f.periodTo);
}
function g5EvalToolContext(workspace=state,productId='',tool=''){
  const context=g5EvalContext(workspace,productId);if(!tool)return context;
  context.tool={id:tool,platform:G5_EVAL_TOOLS[tool]?.[0],name:G5_EVAL_TOOLS[tool]?.[1],traffic:G5_EVAL_TOOLS[tool]?.[2]};
  context.observations=g5EvalObservations(workspace,productId,tool).filter(o=>g5EvalVisible(o,workspace)).map(o=>({...o,finance:g5EvalFinance(o,workspace),plan:g5EvalPlan(o,workspace),forecast:g5EvalForecast(o,workspace),dynamics:g5EvalDynamics(o,workspace),sourceRows:g5EvalRecords(o,workspace)}));
  const keys=new Set(context.observations.map(o=>o.plan.key).filter(Boolean));
  context.campaigns=context.campaigns.filter(([key])=>keys.has(key));
  // Keep the shared strategy/semantics/goals. Tool-specific plans are referenced by confirmed ID.
  const sourceIds=new Set(context.observations.flatMap(o=>g5EvalRecords(o,workspace).map(r=>r.groupId).filter(Boolean)));
  context.structure={groups:Object.values(workspace.gate5?.setup?.groups||{}).filter(g=>sourceIds.has(String(g.id||g.groupId))),ads:Object.values(workspace.gate5?.setup?.ads||{}).filter(a=>sourceIds.has(String(a.groupId)))};
  const platformKey=({Яндекс:'yandex',Google:'google',ВКонтакте:'vk',Meta:'meta',Telegram:'telegram','Email-рассылка':'email','Сайт и контент':'site'})[context.tool.platform];
  context.implementation={plans:context.campaigns,platform:platformKey,settings:context.implementation.platforms?.platforms?.[platformKey]||null,smm:context.implementation.smm?.platforms?.[platformKey]||null};
  return context;
}
// Read-only import evidence: never infer success from a file name or a manual fact.
function g5EvalImportRowScope(row,doc,workspace){
  const campaigns=workspace.gate5?.campaignRegistry||[];
  const internal=campaigns.filter(c=>c.id===(row.campaignInternalId||row.campaignId)),matches=internal.length||row.campaignInternalId?internal:campaigns.filter(c=>String(c.cabinetId)===String(row.campaignId));
  const campaign=matches.length===1?matches[0]:null,typed=doc.evaluation;
  // Generic legacy Direct exports prove only Direct; search_placement proves Search.
  const tool=typed?.tool||(doc.type==='search_placement'||!doc.id&&row.reportType==='search_placement'?'yandex_search':campaign&&/яндекс|yandex/i.test(campaign.platform||'')&&/директ|direct/i.test(campaign.platform||'')?'yandex_direct':'');
  if(typed&&typed.confirmed!==true||row.evaluation?.tool&&row.evaluation.tool!==tool)return {tool:'',productId:''};
  if(typed?.directCompanyAnalysis)return {tool,productId:row.product_id||''};
  // Every available ID must agree. A selected product or matching name is no evidence.
  const ids=[row.product_id,row.productId,campaign?.product_id,campaign?.productId,doc.product_id,doc.productId,typed?.scope==='product'?typed.productId:'',row.evaluation?.scope==='product'?row.evaluation.productId:''].filter(Boolean);
  const ambiguous=matches.length>1||ids.some(id=>id!==ids[0])||typed?.scope==='product'&&!typed.productId;
  return {tool,productId:!ambiguous&&ids.length?ids[0]:'',ambiguous};
}
function g5EvalLegacyImports(workspace,productId,tool){
  const g5=workspace.gate5||{},docs=[];
  for(const kind of ['perf','query','placement']){
    const stream=g5.reports?.[kind]||[],rows=stream.filter(r=>!r.importId&&!r.evaluation);if(!rows.length)continue;
    const scopes=rows.map(r=>g5EvalImportRowScope(r,{type:kind},workspace)),belongs=s=>!!s.tool&&g5EvalToolMatches(s.tool,tool)&&(!productId||s.productId===productId);
    if(!scopes.some(belongs))continue;
    const valid=m=>m&&Number(m.rows)>0&&typeof m.uploadedAt==='string'&&Number.isFinite(Date.parse(m.uploadedAt));
    const scoped=productId&&g5.importsByProduct?.[productId]?.[kind],meta=valid(scoped)?scoped:g5.imports?.[kind];
    if(!meta)continue;
    const uploads=(meta.uploads?.length?meta.uploads:[meta]).filter(valid);if(!uploads.length)continue;
    // A mixed legacy stream has no per-row upload ID. Keep its proven data, but
    // never assign another product/tool's latest timestamp to these rows.
    const streamScopes=stream.map(r=>g5EvalImportRowScope(r,(g5.yandexDirect?.imports||[]).find(d=>d.id===r.importId)||{type:kind},workspace));
    const dateConfirmed=streamScopes.filter(s=>!productId||meta!==scoped||s.productId===productId).every(belongs);
    for(const [i,upload]of uploads.entries())docs.push({id:`legacy:${kind}:${productId}:${i}`,type:kind,fileName:upload.fileName||meta.fileName||'Прежний импорт',status:'Импортирован',importedAt:dateConfirmed?upload.uploadedAt:'',legacyMetadata:true,evaluation:{periodStart:upload.from||meta.from||'',periodEnd:upload.to||meta.to||''}});
  }
  return docs;
}
function g5EvalImportEvidence(g5){
  const indexed=new Map();
  for(const row of [...(g5.periodSnapshots||[]),...(g5.links||[]),...Object.values(g5.reports||{}).flat(),...(g5.yandexDirect?.structureSnapshots||[])]){
    if(!row.importId)continue;
    if(!indexed.has(row.importId))indexed.set(row.importId,[]);
    indexed.get(row.importId).push(row);
  }
  return indexed;
}
function g5EvalImportRows(indexed,doc,history){
  const rows=indexed.get(doc.id)||[];
  return history&&doc.previousData?[...rows,...Object.values(doc.previousData.reports||{}).flat(),
    ...(doc.previousData.snapshots||[]),...(doc.previousData.links||[])]:rows;
}
function g5EvalManagedImports(workspace,{productId,tool}){
  const g5=workspace.gate5||{},indexed=g5EvalImportEvidence(g5);
  return (g5.yandexDirect?.imports||[]).flatMap(doc=>{
    if(!doc.id)return [];
    const scopes=g5EvalImportRows(indexed,doc,true).map(row=>g5EvalImportRowScope(row,doc,workspace));
    const belongs=source=>source.tool&&g5EvalToolMatches(source.tool,tool)&&(!productId||source.productId===productId);
    const companyDirect=!productId&&tool==='yandex_direct';
    // Unidentified legacy files are available for inspection at their original
    // company import source, never under a product or another tool.
    const unidentified=!doc.evaluation?.tool&&!scopes.some(source=>source.tool);
    if(!scopes.some(belongs)&&!(companyDirect&&unidentified))return [];
    const canDelete=!!doc.evaluationKey&&doc.evaluation?.scope===(productId?'product':'company')&&
      (!productId||doc.evaluation.productId===productId)&&scopes.length>0&&scopes.every(source=>
      !source.ambiguous&&belongs(source)&&(source.productId===productId||
        companyDirect&&doc.evaluation?.directCompanyAnalysis&&doc.evaluation.scope==='company'));
    return [{...doc,g5ScopedReadOnly:!canDelete}];
  });
}
function g5EvalToolImports(workspace,productId,tool,history=false){
  const g5=workspace.gate5||{};
  const indexed=g5EvalImportEvidence(g5);
  const successful=new Set(['Импортирован','Обновлён','Обновлён с историей','Импорт выполнен, изменений нет','Импортирован без снимка: нет периода']);
  const docs=(g5.yandexDirect?.imports||[]).filter(doc=>{
    if(!doc.id||(!history&&(doc.supersededBy||!successful.has(doc.status))))return false;
    return g5EvalImportRows(indexed,doc,history).some(row=>{const scope=g5EvalImportRowScope(row,doc,workspace);return !!scope.tool&&g5EvalToolMatches(scope.tool,tool)&&(!productId||scope.productId===productId);});
  });
  return [...docs,...g5EvalLegacyImports(workspace,productId,tool)];
}
function g5EvalImportStatus(workspace,productId,tool){
  const docs=g5EvalToolImports(workspace,productId,tool),dated=docs.filter(d=>typeof d.importedAt==='string'&&Number.isFinite(Date.parse(d.importedAt))).sort((a,b)=>Date.parse(b.importedAt)-Date.parse(a.importedAt));
  return {loaded:docs.length>0,importedAt:dated[0]?.importedAt||'',importId:dated[0]?.id||''};
}
function g5EvalImportStatusHtml(productId,tool){
  const status=g5EvalImportStatus(state,productId,tool),date=status.importedAt;
  const last=date?`<time datetime="${escapeAttr(date)}">${escapeHtml(new Date(date).toLocaleString('ru-RU',{year:'numeric',month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit',second:'2-digit',timeZoneName:'short'}))}</time>`:status.loaded?'Дата импорта не сохранена':'—';
  return `<span class="g5-eval-status" data-g5-eval-import-status="${escapeAttr(tool)}" data-loaded="${status.loaded}" data-import-id="${escapeAttr(status.importId)}"><span class="g2sb-status" data-status="${status.loaded?'ready':'pending'}">${status.loaded?'Загружено':'Не загружено'}</span>${status.loaded?`<span class="g2u-purpose">${date?'Последняя загрузка: ':''}${last}</span>`:''}</span>`;
}
function g5EvalImportHistory(productId,tool){
  const docs=g5EvalToolImports(state,productId,tool,true);
  return `<details><summary>История импортов · ${docs.length}</summary>${docs.map(d=>`<p>${escapeHtml(d.fileName)} · ${escapeHtml(d.importedAt||'Дата импорта не сохранена')} · ${escapeHtml(d.status)} · период отчёта: ${escapeHtml(d.evaluation?.periodStart||'')} — ${escapeHtml(d.evaluation?.periodEnd||'')}</p>`).join('')||'<p>Отчёты пока не импортированы.</p>'}</details>`;
}
function g5EvalLegacyScopeKey(scope,productId){return JSON.stringify([scope,productId]);}
function g5EvalLegacyRows(scope,productId){
  return `<div class="g5-eval-legacy-blocks" role="group" aria-label="Аналитические разделы" data-g5-eval-legacy-blocks="${escapeAttr(g5EvalLegacyScopeKey(scope,productId))}"></div>`;
}

let g5DirectDraft=null;
let g5DirectFileRequest=0;


function g5DirectSelection(workspace=state,productId='') {
  const ui=workspace.gate5?.ui;
  const saved=productId?ui?.directProductAnalysisV1?.[productId]:ui?.directCompanyAnalysis;
  const campaigns=g5DirectCampaigns(workspace,productId);
  const defaults={campaignId:campaigns.length===1?campaigns[0].id:'',from:'',to:''};
  if(!productId)return saved||defaults;
  const selection={...defaults,...saved,productId};
  if(selection.campaignId&&!campaigns.some(c=>c.id===selection.campaignId))selection.campaignId=defaults.campaignId;
  return selection;
}
function g5DirectSetSelection(selection){
  const {productId,...value}=selection;
  const ui=((state.gate5||=gate5BlankState()).ui||={});
  if(productId)ui.directProductAnalysisV1={...ui.directProductAnalysisV1,[productId]:value};
  else ui.directCompanyAnalysis=value;
}
function g5DirectEventSelection(node){
  const productId=node.closest?.('[data-g5-direct-workspace]')?.dataset.productId||'';
  return g5DirectSelection(state,productId);
}
function g5DirectReportUrl(value) {
  try {
    const url=new URL(value);
    return url.protocol==='https:'&&url.hostname==='direct.yandex.ru'&&!url.port&&!url.username&&!url.password?url.href:'';
  } catch { return ''; }
}
function g5DirectTemplates(accountId,items,expected) {
  const sources=state.gate5?.yandexDirect?.reportLinksV1||{};
  const links=Object.hasOwn(sources,accountId)?sources[accountId]:{};
  const titles=new Set(items.map(item=>item.doc.directReportV1.kind));
  return '<details class="g2u-related"><summary>Шаблоны отчётов в Директе</summary>'+G5_DIRECT_REPORTS.map((report,index)=>{
    const saved=g5DirectReportUrl(links[report.id]);
    const needs=expected.has(report.id)&&!titles.has(report.id);
    const number=String(index+1).padStart(2,'0');
    return '<details class="g2u-related"><summary>GURU · '+number+' · '+escapeHtml(report.title)+
      (needs?' · Нужен для уточнения':'')+'</summary><p>'+escapeHtml(report.setup)+'</p><p><strong>'+
      escapeHtml(report.source)+'</strong> · '+escapeHtml(report.fields)+'</p>'+
      '<p>Добавьте расход, показы, клики и конверсии выбранной цели. Сверьте модель атрибуции и НДС. Сохраните отчёт под указанным именем. При следующей выгрузке измените кампанию и период, сохранив группировки и настройки показателей. Скачайте таблицу в XLSX.</p>'+
      '<p><a target="_blank" rel="noopener noreferrer" href="https://yandex.ru/support/direct/ru/statistics/'+
      escapeAttr(report.help)+'">Настройка отчёта ↗</a> · <a target="_blank" rel="noopener noreferrer" href="https://yandex.ru/support/direct/ru/statistics/new-reports-wizard/settings/save-report">Сохранение отчёта ↗</a></p>'+
      (saved?'<p><a href="'+escapeAttr(saved)+'" target="_blank" rel="noopener noreferrer">Открыть сохранённый отчёт ↗</a></p>':'')+
      '<label>Ссылка на отчёт '+(accountId?'· '+escapeHtml(accountId):'· общие шаблоны')+
      '<input type="url" data-g5-direct-link="'+report.id+'" value="'+escapeAttr(saved)+'" placeholder="https://direct.yandex.ru/…"></label></details>';
  }).join('')+'</details>';
}
function g5DirectPreview(draft) {
  if(!draft) return '';
  if(draft.loading) return '<p role="status">Чтение отчётов…</p>';
  const errors=draft.errors?.length?'<ul role="alert">'+draft.errors.map(message=>'<li>'+escapeHtml(message)+'</li>').join('')+'</ul>':'';
  if(!draft.payloads?.length || draft.fileErrors) return errors;
  return errors+'<form data-g5-direct-confirm><h4>Проверка перед импортом</h4>'+draft.payloads.map((payload,index)=>{
    const meta=payload.evaluationV1,report=payload.directReportV1;
    const field=(key,label,type='text')=>'<label>'+label+' <input type="'+type+'" name="'+index+':'+key+'" value="'+
      escapeAttr(meta[key]||'')+'"'+(key==='timeZone'?' placeholder="Europe/Moscow" required':'')+'></label>';
    const kinds=G5_DIRECT_REPORTS.filter(item=>report.kind==='unknown'||item.id===report.kind);
    const previous=(state.gate5?.campaignRegistry||[]).filter(c=>!c.sourceKey&&g5EvalEntityIds(payload).includes(c.cabinetId));
    const mappings=[...new Set(previous.map(c=>c.cabinetId))].map(id=>'<label>Подтвердите прежнюю кампанию №'+escapeHtml(id)+
      ' <select name="'+index+':campaignMappings:'+escapeAttr(id)+'"><option value="">Выберите кампанию</option>'+
      previous.filter(c=>c.cabinetId===id).map(c=>'<option value="'+escapeAttr(c.id)+'">'+escapeHtml(c.name||c.id)+'</option>').join('')+'</select></label>').join('');
    return '<fieldset class="g2u-step"><legend>'+escapeHtml(payload.fileName)+'</legend><p>'+
      escapeHtml(report.client)+' · '+escapeHtml(report.sheetName)+' · '+payload.records.length+' строк · '+
      escapeHtml(g5EvalEntityIds(payload).join(', '))+'</p>'+
      '<label>Тип отчёта <select name="'+index+':kind" required><option value="">Выберите тип по настройкам выгрузки</option>'+
      kinds.map(item=>'<option value="'+item.id+'"'+(report.kind===item.id?' selected':'')+'>'+escapeHtml(item.title)+'</option>').join('')+'</select></label>'+
      (meta.accountId?'<p>Аккаунт · '+escapeHtml(meta.accountId)+'</p>':field('accountId','Аккаунт'))+
      (meta.periodStart&&meta.periodEnd?'<p>Период · '+escapeHtml(meta.periodStart)+' — '+escapeHtml(meta.periodEnd)+'</p>':
        field('periodStart','Начало','date')+field('periodEnd','Конец','date'))+
      (meta.currency?'<p>Валюта · '+escapeHtml(meta.currency)+'</p>':field('currency','Валюта ISO'))+
      (meta.timeZone?'<p>Часовой пояс · '+escapeHtml(meta.timeZone)+'</p>':field('timeZone','Часовой пояс кабинета'))+
      '<details><summary>Цель, атрибуция и НДС</summary>'+field('conversionDefinition','Цель / определение конверсии')+
      field('attributionModel','Модель атрибуции')+field('vatMode','Режим НДС')+
      field('coverage','Охват и фильтры выгрузки')+
      '<p>Укажите одинаковый отбор для сравнимых выгрузок, например «Вся кампания» для сводки без дополнительных фильтров. Пустые поля сохраняются как неизвестные.</p></details>'+mappings+'</fieldset>';
  }).join('')+'<label><input type="checkbox" required> Подтверждаю настройки и принадлежность отчётов</label>'+
    '<label><input type="checkbox" name="replace"> Заменить совпадающие срезы с сохранением прежней версии</label>'+
    '<div><button type="submit" class="btn primary">Импортировать отчёты</button> '+
    '<button type="button" class="btn secondary" data-g5-direct-cancel>Отмена</button></div></form>';
}
function g5DirectProductResults(productId,sources) {
  const slices=sources.flatMap(item=>{
    const rows=item.rows.filter(row=>row.product_id===productId);
    if(!rows.length)return [];
    const key=['spend','impressions','clicks','conversions'];
    const values=Object.fromEntries(key.map(field=>[field,rows.every(row=>Number.isFinite(row[field]))?
      rows.reduce((sum,row)=>sum+row[field],0):null]));
    return ['<article class="g2u-step"><h4>'+escapeHtml(item.campaign.name+' · '+item.doc.fileName)+'</h4><p>'+
      escapeHtml(item.snapshot.periodStart+' — '+item.snapshot.periodEnd)+' · '+rows.length+' строк по ID продукта</p><p>'+
      key.map(field=>escapeHtml(G5_EVAL_METRICS[field])+' '+g5EvalFormat(values[field],field==='spend'?item.doc.evaluation.currency:'')).join(' · ')+
      '</p>'+g5DirectDimensions({...item,rows,detail:values})+'</article>'];
  });
  return slices.length?'<details class="g2u-related"><summary>Факты продукта из отчётов компании</summary>'+
    '<p>Значения показаны по источникам. Итоги включают только строки с подтверждённым ID продукта.</p>'+slices.join('')+'</details>':'';
}
function g5DirectDimensions(item) {
  const pick=(row,names)=>{
    const key=Object.keys(row.dimensions||{}).find(name=>names.includes(g5EvalHeader(name)));
    return g5DirectQuery(row.dimensions?.[key]);
  };
  return [
    ['Поисковые запросы',row=>g5DirectQuery(row.query)],
    ['Ключевые фразы',row=>pick(row,['ключевая фраза','фраза','keyword'])],
    ['Автотаргетинг',row=>/автотаргет/i.test(row.conditionName+' '+pick(row,['тип условия показа','тип таргетинга']))?
      g5DirectQuery(row.query)||row.conditionName||'Автотаргетинг':''],
    ['Площадки',row=>pick(row,['название площадки','площадка','placement'])],
    ['Группы',row=>row.groupId],
    ['Объявления и креативы',row=>row.adId],
    ['Аудитории и таргетинги',row=>pick(row,['сегмент аудитории','сегмент','тип таргетинга','категория таргетинга','условие показа'])],
    ['Атрибуция по продуктам',row=>row.product_id?((state.project?.catalogItemsV189||[]).find(product=>
      product.id===row.product_id)?.name||row.product_id):'Без привязки к продукту'],
  ].map(([label,key])=>{
    const groups=new Map();
    for(const row of item.rows) {
      const value=key(row);if(!value)continue;
      const group=groups.get(value)||{value,rows:0,spend:0,clicks:0,conversions:0};
      group.rows++;
      for(const field of ['spend','clicks','conversions']) group[field]=group[field]===null||row[field]===null?null:group[field]+row[field];
      groups.set(value,group);
    }
    const rows=[...groups.values()].sort((a,b)=>(b.spend??-1)-(a.spend??-1)||a.value.localeCompare(b.value));
    if(!rows.length) return '';
    return '<details class="g2u-related"><summary>'+label+' · '+rows.length+'</summary>'+
      '<p>По строкам этого XLSX. Детализации по разным измерениям описывают один и тот же трафик.</p>'+
      '<div class="gate5-table-wrap"><table class="gate5-table"><thead><tr><th>Значение</th><th>Строки</th><th>Расход</th><th>Доля расхода</th><th>Клики</th><th>Конверсии</th></tr></thead><tbody>'+
      rows.slice(0,100).map(row=>'<tr><td>'+escapeHtml(row.value)+'</td><td>'+row.rows+'</td><td>'+
        g5EvalFormat(row.spend,item.doc.evaluation.currency)+'</td><td>'+
        g5EvalFormat(row.spend!==null&&item.detail.spend>0?row.spend/item.detail.spend*100:null,'%')+'</td><td>'+g5EvalFormat(row.clicks)+'</td><td>'+
        g5EvalFormat(row.conversions)+'</td></tr>').join('')+'</tbody></table></div>'+(rows.length>100?'<p>Первые 100 значений по расходу.</p>':'')+'</details>';
  }).join('');
}
function g5DirectResultHistory(item,all) {
  const {doc,snapshot,campaign}=item,c=doc.evaluation;
  if(!g5DirectComparable(c)||!c.coverage) return '';
  const duration=(start,end)=>Date.parse(end)-Date.parse(start);
  const candidates=all.filter(other=>other.campaign.id===campaign.id&&other.snapshot.periodEnd<snapshot.periodStart&&
    other.doc.directReportV1.kind===doc.directReportV1.kind&&
    g5DirectComparisonKey(other.doc.evaluation)===g5DirectComparisonKey(c)&&
    g5EvalStable(other.doc.directReportV1.dimensions.map(g5EvalHeader).sort())===g5EvalStable(doc.directReportV1.dimensions.map(g5EvalHeader).sort())&&
    duration(other.snapshot.periodStart,other.snapshot.periodEnd)===duration(snapshot.periodStart,snapshot.periodEnd));
  const ending=candidates.map(other=>other.snapshot.periodEnd).sort().at(-1);
  const previous=candidates.filter(other=>other.snapshot.periodEnd===ending);
  if(previous.length!==1) return '';
  const prior=previous[0];
  const differences=['spend','clicks','conversions'].flatMap(key=>Number.isFinite(item.facts[key])&&Number.isFinite(prior.facts[key])?
    [escapeHtml(G5_EVAL_METRICS[key])+' '+g5EvalFormat(Math.round((item.facts[key]-prior.facts[key])*100)/100,key==='spend'?c.currency:'')]:[]);
  if(!differences.length) return '';
  return '<p>Относительно '+escapeHtml(prior.snapshot.periodStart+' — '+prior.snapshot.periodEnd)+' · разница '+differences.join(' · ')+'</p>';
}
function g5DirectResult(item,available,diagnosticIds) {
  const {snapshot,doc,campaign,facts,totals,delta}=item,c=doc.evaluation;
  const profile=G5_DIRECT_REPORTS.find(report=>report.id===doc.directReportV1.kind);
  const cpa=g5EvalRatio(facts.spend,facts.conversions);
  const metrics=[
    ['Расход',facts.spend,c.currency],['Показы',facts.impressions,''],['Клики',facts.clicks,''],
    ['Конверсии в отчёте',facts.conversions,''],['CTR',g5EvalRatio(facts.clicks,facts.impressions), '%',100],
    ['CPC',g5EvalRatio(facts.spend,facts.clicks),c.currency],['CR',g5EvalRatio(facts.conversions,facts.clicks),'%',100],
    ['CPA',cpa,c.currency],['Отказы в отчёте',totals?.bounceRate??null,'%'],
    ['Доход в Директе',facts.directRevenue,c.currency],['Прибыль по оценке Директа',totals?.directProfit??null,c.currency],
    ['ROAS по доходу Директа',g5EvalRatio(facts.directRevenue,facts.spend),'×'],['ДРР в Директе',g5EvalRatio(facts.spend,facts.directRevenue),'%',100],
  ];
  const deltaText=Object.entries(delta).filter(([,value])=>value).map(([field,value])=>
    (G5_EVAL_METRICS[field]||'Доход в Директе')+' '+g5EvalFormat(value,field==='spend'||field==='directRevenue'?c.currency:''));
  const paid=(state.gate5?.links||[]).filter(link=>link.campaignId===campaign.id&&link.periodStart===snapshot.periodStart&&
    link.periodEnd===snapshot.periodEnd&&link.evaluation?.confirmed===true&&link.evaluation.salesDefinition==='paid_sales'&&
    (item.productId?link.evaluation.scope==='product'&&link.evaluation.productId===item.productId:link.evaluation.scope==='company')&&link.evaluation.tool===c.tool&&link.evaluation.accountId===c.accountId&&link.evaluation.currency===c.currency);
  const knownPaid=paid.length===1?paid[0]:null;
  const business=knownPaid&&c.coverage&&g5DirectComparable(c)&&g5DirectComparisonKey(knownPaid.evaluation)===g5DirectComparisonKey(c)?knownPaid:null;
  const gross=Number.isFinite(business?.actualRevenue)&&Number.isFinite(business?.margin)?business.actualRevenue*business.margin/100:null;
  const result=gross===null||facts.spend===null?null:gross-facts.spend;
  const businessInfo=profile?.id==='summary'
    ?'<p>Оплаченные продажи · '+g5EvalFormat(knownPaid?.orders)+' · Выручка по оплатам · '+g5EvalFormat(knownPaid?.actualRevenue,c.currency)+
      ' · Стоимость оплаченного заказа · '+g5EvalFormat(g5EvalRatio(facts.spend,business?.orders??null),c.currency)+' · ROAS · '+g5EvalFormat(g5EvalRatio(business?.actualRevenue??null,facts.spend))+
      ' · Результат после рекламных расходов · '+g5EvalFormat(result,c.currency)+
      ' · ROMI · '+g5EvalFormat(result===null||!facts.spend?null:result/facts.spend*100,'%')+'</p>'+
      (business?'':'<p>Для оценки рентабельности нужен подтверждённый отчёт по оплатам с тем же периодом и настройками и данные о марже.</p>'):'';
  return '<article class="g2u-step" data-g5-eval-observation="'+escapeAttr(snapshot.id)+'"><h4>'+
    escapeHtml(profile?.title||'Срез Директа')+' · '+escapeHtml(campaign.name)+' · №'+escapeHtml(campaign.cabinetId)+'</h4>'+
    '<p>'+escapeHtml(doc.fileName+' · '+c.accountId+' · '+snapshot.periodStart+' — '+snapshot.periodEnd)+' · '+
    (item.productId?'По строкам подтверждённого продукта':totals?'Итог из XLSX':'По строкам XLSX')+'</p><p>'+metrics.map(([label,value,unit,factor])=>
      '<strong>'+label+'</strong> '+g5EvalFormat(value===null?null:value*(factor||1),unit)).join(' · ')+'</p>'+
    '<p>'+escapeHtml('Цель: '+(c.conversionDefinition||'не указана')+' · Атрибуция: '+(c.attributionModel||'не указана')+
      ' · НДС: '+(c.vatMode||'не указан')+' · Охват: '+(c.coverage||'не указан')+' · Часовой пояс: '+c.timeZone)+'</p>'+
    (deltaText.length?'<p>Детализация минус итог · '+escapeHtml(deltaText.join(' · '))+'</p>':'')+
    (diagnosticIds.has(snapshot.id)?'<p>Проверки источника включены в план действий ниже.</p>':'')+
    (facts.conversions>0?'<p>Цель зарегистрировала '+g5EvalFormat(facts.conversions)+' конверсий за этот период.</p>':'')+
    businessInfo+g5DirectPlanHtml(item)+g5DirectResultHistory(item,available)+g5DirectDimensions(item)+'</article>';
}

function g5DirectPlanHtml(item) {
  const {campaign,snapshot,doc,facts}=item,c=doc.evaluation;
  const origin=g5DirectOrigin(item,state);
  const old=g5EvalPlan({campaign,tool:c.tool,periodStart:snapshot.periodStart,periodEnd:snapshot.periodEnd,
    currency:c.currency,timeZone:c.timeZone,definition:c.conversionDefinition},state);
  const options=Object.entries(state.gate4Production?.campaigns||{}).filter(([,source])=>
    (source.product||'')===(item.productId||gate5CampaignProductIdV230(campaign)||'')&&(!source.tool||source.tool===c.tool))
    .map(([id,source])=>'<option value="'+escapeAttr(id)+'"'+(id===(origin.plan?.key||old.key)?' selected':'')+'>'+
      escapeHtml(source.campaignName||id)+'</option>').join('');
  const ref=origin.references;
  const rows=['impressions','clicks','conversions','spend'].map(key=>{
    const unit=key==='spend'?c.currency:'';
    const value=(type)=>g5EvalFormat(ref[type+':'+key]?.expected,unit);
    const delta=ref['plan:'+key]||ref['forecast:'+key]||ref['goal:'+key];
    return '<tr><th>'+escapeHtml(G5_EVAL_METRICS[key])+'</th><td>'+value('goal')+'</td><td>'+value('plan')+'</td><td>'+
      value('forecast')+'</td><td>'+g5EvalFormat(facts[key],unit)+'</td><td>'+
      (delta?escapeHtml(delta.kind)+' · '+g5EvalFormat(Math.round((delta.actual-delta.expected)*100)/100,unit):'Нет сопоставимой базы')+'</td></tr>';
  }).join('');
  const note=origin.plan?'Редакция плана утверждена '+escapeHtml(origin.plan.source.planApprovedAt.slice(0,10)):
    'Сверка с планом требует утверждённой до старта редакции, точной принадлежности и одинаковых настроек отчёта.';
  const goal=origin.goal;
  return '<details class="g2u-related"><summary>Цель, план, прогноз и факт</summary>'+
    (goal?'<p>Бизнес-цель · '+escapeHtml(goal.description||goal.metric)+' · '+g5EvalFormat(goal.target)+
      (goal.end?' · до '+escapeHtml(goal.end):'')+'</p>':'<p>Бизнес-цель для этой области пока не подтверждена.</p>')+
    (options?'<label>Кампания из Gate3 <select data-g5-eval-plan="'+escapeAttr(campaign.id)+'" data-tool="'+c.tool+
      '" data-g5-direct-plan-product="'+escapeAttr(item.productId||'')+'"><option value="">Выберите связанный план</option>'+options+'</select></label>':'')+
    '<div class="gate5-table-wrap"><table class="gate5-table"><thead><tr><th>Показатель</th><th>Цель</th><th>План</th>'+
    '<th>Исходный прогноз</th><th>Факт</th><th>Отклонение</th></tr></thead><tbody>'+rows+'</tbody></table></div>'+
    '<p>'+note+'</p>'+(origin.forecast?'<p>Первоначальный прогноз зафиксирован '+escapeHtml(origin.forecast.createdAt.slice(0,10))+
      ' · редакция плана от '+escapeHtml(origin.forecast.planApprovedAt.slice(0,10))+'.</p>':'')+
    '<button type="button" class="btn secondary" data-g5-eval-source="gate-4">Открыть план в Gate3</button>'+
    '<button type="button" class="btn secondary" data-g5-eval-source="gate-8">Открыть прогноз в Gate6</button></details>';
}

const G5_DIRECT_CYCLE_GROUPS=[
  ['Поисковая семантика','Добавить фразы',['add_keyword']],
  ['Поисковая семантика','Сохранить фразы',['keep_keyword']],
  ['Поисковая семантика','Скорректировать',['revise_keyword']],
  ['Поисковая семантика','Проверить приостановку',['pause_keyword']],
  ['Поисковая семантика','Продолжить наблюдение',['watch_keyword']],
  ['Поисковая семантика','Кандидаты в минус-фразы',['add_negative']],
  ['РСЯ','Площадки',['keep_site','watch_site','test_exclude_site']],
  ['РСЯ','Аудитории и таргетинг',['compare_audience','test_audience']],
  ['РСЯ','Креативы',['revise_creative']],
  ['Диагностика','Сбор данных и проверки',['collect','test']],
];

function g5DirectRecommendationHtml(action) {
  const e=escapeHtml, context=action.context||{}, ref=action.reference;
  const metric=G5_EVAL_METRICS[action.metric]||action.metric;
  const parts=[
    ['Фактические данные',[metric,action.observed,'Кампания №'+action.campaign_id,
      action.source_row?'строка '+action.source_row:'итог среза'].filter(Boolean).join(' · ')],
    ['Отклонение',ref?ref.kind+' '+ref.expected+' · факт '+ref.actual+' · разница '+
      g5EvalFormat(Math.round((ref.actual-ref.expected)*10000)/10000):'Нет сопоставимой базы для этого объекта.'],
    ['Диагностическая гипотеза',action.why],
    ['Рекомендуемое изменение',action.what],
    ['Обоснование',action.reasoning||action.expected],
    ['Критерий эффективности',[action.check,action.review_after].filter(Boolean).join(' · ')],
  ];
  return '<dl class="g2u-step">'+parts.map(([label,value])=>'<dt><strong>'+label+'</strong></dt><dd>'+
    e(value||'Нет данных')+'</dd>').join('')+'</dl><p>'+e([
      context.productName,context.groupId&&'группа №'+context.groupId,context.adId&&'объявление №'+context.adId,
      context.storyId&&'JTBD '+context.storyId,context.offerId&&'оффер '+context.offerId,context.ideaName,
    ].filter(Boolean).join(' · '))+'</p><button type="button" class="small-btn" data-g5-direct-fact-link="'+
    escapeAttr(action.observation_id)+'">К фактическим данным</button>';
}

function g5DirectRecommendationLists(readout,productId='') {
  const ids=new Set(readout.items.map(item=>item.snapshot.id));
  const iterations=state.gate5?.iterations||[];
  const priorities={high:0,medium:1,low:2};
  const eligible=id=>{const report=readout.items.find(item=>item.snapshot.id===id);return report&&!report.sharedCoverage;};
  const items=[...new Map(Object.values(state.gate5?.optimizationV1?.reviews||{}).flatMap(review=>review.items||[])
    .filter(item=>ids.has(item.action.observation_id)&&item.action.operation&&(!productId||
      item.action.context?.productId===productId||!item.action.context?.productId&&eligible(item.action.observation_id)))
    .map(item=>[item.iterationId||item.id,item])).values()]
    .sort((a,b)=>(priorities[a.action.priority]??2)-(priorities[b.action.priority]??2));
  const grouped=G5_DIRECT_CYCLE_GROUPS.flatMap(([section,label,operations])=>{
    const rows=items.filter(item=>operations.includes(item.action.operation));
    if(!rows.length)return [];
    return ['<details class="g2u-related"><summary>'+section+' · '+label+' · '+rows.length+'</summary>'+
      rows.map(item=>{
        const iteration=iterations.find(row=>row.id===item.iterationId||row.recommendationId===item.id);
        const context=item.action.context;
        const badge=iteration?.resultV1?'Проверена по результатам':iteration?.status||({accepted:'Согласовано',rejected:'Отклонено',deferred:'Отложено'})[item.decision]||'К рассмотрению';
        return '<article class="g2u-step"><h5>'+escapeHtml(item.action.what)+'</h5><p>'+escapeHtml(badge)+'</p>'+
          g5DirectRecommendationHtml(item.action)+
          (item.action.where?'<p>'+escapeHtml(item.action.where)+'</p>':'')+
          (iteration&&item.action.operation==='revise_creative'&&context?.ideaId?
            '<button type="button" class="small-btn" data-g5-direct-open-idea="'+escapeAttr(iteration.id)+'">Открыть активность в контент-плане</button>':item.action.operation==='revise_creative'&&!context?.ideaId?
              '<p>Для объявления нет подтверждённой связи с активностью.</p>':'')+'</article>';
      }).join('')+'</details>'];
  }).join('');
  return grouped?'<h5>Рекомендации по объектам</h5>'+grouped:'';
}

const G5_DIRECT_CONTROL_METRICS={
  spend:'Расход',impressions:'Показы',clicks:'Клики',ctr:'CTR',cpc:'CPC',conversions:'Конверсии',cpa:'CPA',directRevenue:'Доход Директа',
};

function g5DirectControlTable(basis,result) {
  if(!basis.beforeMetrics)return '';
  const rows=Object.entries(G5_DIRECT_CONTROL_METRICS).map(([key,label])=>{
    const unit=key==='ctr'?'%':['spend','cpc','cpa','directRevenue'].includes(key)?basis.conditions?.currency||'':'';
    const before=basis.beforeMetrics[key],after=result?.metrics?.[key];
    const delta=Number.isFinite(before)&&Number.isFinite(after)?Math.round((after-before)*10000)/10000:null;
    return '<tr><th>'+label+'</th><td>'+g5EvalFormat(before,unit)+'</td><td>'+g5EvalFormat(after,unit)+'</td><td>'+
      g5EvalFormat(delta,unit)+'</td></tr>';
  }).join('');
  return '<details class="g2u-related"><summary>Показатели до и после</summary><p>До · '+escapeHtml(
    basis.periodStart+' — '+basis.periodEnd+' · '+basis.source+' · редакция '+(basis.importId||'не указана'))+'</p>'+
    (result?'<p>После · '+escapeHtml(result.start+' — '+result.end+' · '+result.source+' · редакция '+(result.importId||'не указана'))+'</p>':'')+
    (result?.unconfirmedConversions?'<p>Задержка конверсий не подтверждена. Итог по конверсиям, CPA и доходу ожидает проверки.</p>':'')+
    '<div class="gate5-table-wrap"><table class="gate5-table" data-g5-direct-comparison><thead><tr><th>Показатель</th><th>До</th><th>После</th>'+
    '<th>Динамика</th></tr></thead><tbody>'+rows+'</tbody></table></div></details>';
}

function g5DirectOutcome(result) {
  if(!result)return 'Недостаточно данных';
  return result.result===true?'Наблюдается улучшение':result.result===false&&result.difference!==0?
    'Наблюдается ухудшение':'Значимое изменение не подтверждено';
}

function g5DirectControlOwner(cycle,workspace=state){
  if(cycle.productId)return cycle.productId;
  const campaign=workspace.gate5?.campaignRegistry?.find(row=>row.id===cycle.campaignId);
  const registryOwner=gate5CampaignProductIdV230(campaign);
  return registryOwner&&g5DirectCanUseCycle(cycle,registryOwner,workspace)?registryOwner:'';
}
function g5DirectSyncControl(cycle,available,at=new Date()) {
  if(!cycle.actions.some(row=>row.changedAt))return;
  const control=g5DirectControl(cycle,available,at);
  const campaign=state.gate5.campaignRegistry.find(row=>row.id===cycle.campaignId);
  if(!campaign)return;
  const tasks=ensureGate7State().tasks;
  let task=tasks.find(row=>row.directControlV1?.cycleId===cycle.id&&row.campaign_id===cycle.campaignId);
  const criterion='Сопоставить новый полный период с исходными отчётами по тому же объекту, цели, охвату и настройкам.';
  const recommendation=control.complete?'Импортировать сопоставимые отчёты и оценить динамику.':'Подтвердить выполнение согласованных действий.';
  const reportIds=control.windows.flatMap(window=>window.result?.snapshotId?[window.result.snapshotId]:[]);
  const owner=g5DirectControlOwner(cycle);
  if(!task){
    task={id:makeId('g7-task'),campaign_id:cycle.campaignId,product_id:owner,
      status:'not_started',sectionId:'new',
      task:'Контроль Яндекс Директа · '+campaign.name+' · цикл '+cycle.number,where:'Gate 4 · Яндекс Директ',
      readinessCriterion:criterion,date:control.date,result:'',order:tasks.length,
      directControlV1:{cycleId:cycle.id,history:[],plannedDate:'',phase:'',reportIds:[]}};
    tasks.push(task);
  }else if(task.product_id!==owner)task.product_id=owner;
  const link=task.directControlV1;
  if(link.plannedDate!==control.date||link.phase!==control.phase||
    g5EvalStable(reportIds)!==g5EvalStable(link.reportIds)){
    if(task.date===link.plannedDate||!task.date)task.date=control.date;
    link.history.push({at:at.toISOString(),date:control.date,phase:control.phase,reportIds});
    Object.assign(link,{plannedDate:control.date,phase:control.phase,reportIds});
  }
  link.nextAction=cycle.completedAt?'':control.comparable?'Зафиксировать результат по сопоставимым отчётам.':recommendation;
  if(cycle.completedAt){
    task.status='ready';task.sectionId='done';
    if(!task.result)task.result=cycle.closureReason;
    task.completedAt||=cycle.completedAt;
  }
}

function g5DirectCycleHtml(cycle,available,productId='') {
  if(productId&&!g5DirectCanUseCycle(cycle,productId)){
    return '<article class="g2u-step" data-g5-direct-cycle="'+escapeAttr(cycle.id)+'"><h5>Общий цикл '+cycle.number+
      '</h5><p>'+escapeHtml(cycle.completedAt?'Завершён':'В работе')+
      ' · общие показатели и управление доступны на уровне «Компания».</p>'+
      cycle.actions.filter(row=>row.product_id===productId).map(row=>'<p>'+escapeHtml(row.changeType)+' · '+
        escapeHtml(row.status||'')+'</p>').join('')+'</article>';
  }
  const control=g5DirectControl(cycle,available);
  const campaign=state.gate5?.campaignRegistry?.find(row=>row.id===cycle.campaignId);
  const task=(state.gate7Journal?.tasks||[]).find(row=>row.directControlV1?.cycleId===cycle.id&&row.campaign_id===cycle.campaignId);
  const reportKinds=[...new Set(cycle.actions.map(row=>row.measurementV1?.reportKind).filter(Boolean))];
  const reports=reportKinds.map(kind=>G5_DIRECT_REPORTS.find(report=>report.id===kind)?.title||kind).join(' · ');
  const actionList=cycle.actions.map(item=>g5DirectIterationHtml(item,available,
    cycle.completedAt?item.resultV1||null:control.windows.find(window=>window.item.id===item.id)?.result||null,
    !cycle.completedAt&&control.windows.find(window=>window.item.id===item.id))).join('');
  const pending=cycle.completedAt?'':!control.complete?'Подтвердите выполнение согласованных изменений.':
    control.comparable?'Проверьте сравнение и зафиксируйте вывод.':
    control.windows.some(window=>window.waitingForResume)?'Укажите подтверждённую дату возобновления показов.':
    control.windows.some(window=>window.needsLag)?'Для оценки по конверсиям уточните подтверждённую задержку и обновите отчёт.':
    control.windows.some(window=>window.needsExport)?'Подтвердите дату выгрузки после учёта задержанных конверсий.':
    'Загрузите новый полный сопоставимый период'+(reports?' · '+reports:'')+'.';
  const date=cycle.completedAt?cycle.completedAt.slice(0,10):control.date;
  return '<article class="g2u-step" data-g5-direct-cycle="'+escapeAttr(cycle.id)+'"><h5>'+
    escapeHtml('Цикл '+cycle.number+' · '+(campaign?.name||cycle.campaignId)+' · '+control.phase)+'</h5>'+
    (date?'<p>'+escapeHtml((cycle.completedAt?'Дата завершения · ':'Предварительная контрольная дата · ')+date)+'</p>':'')+
    (pending?'<p>'+escapeHtml(pending)+'</p>':'')+
    (control.combined?'<p>Несколько изменений одной кампании. Период наблюдения начинается после последнего изменения. Результат относится к их совокупности.</p>':'')+
    (control.complete&&!cycle.completedAt?'<p>Дата рассчитана по длине базового периода. Учитываются подтверждённые сроки обучения и задержки конверсий, если они есть в источнике. Достаточность зависит от нового отчёта. <a target="_blank" rel="noopener noreferrer" href="https://yandex.ru/support/direct/ru/strategies/select-strategy">Условия стратегий ↗</a> · <a target="_blank" rel="noopener noreferrer" href="https://yandex.ru/support/direct/ru/statistics/attribution-model">Атрибуция и задержка конверсий ↗</a></p>':'')+
    (task?.date?'<button type="button" class="btn secondary" data-g5-direct-calendar="'+escapeAttr(task.id)+'">Открыть контроль в календаре Gate 3</button>':'')+
    actionList+(cycle.completedAt?'<p>'+escapeHtml(cycle.closureReason)+'</p>':
      (control.comparable?'<button type="button" class="btn secondary" data-g5-direct-complete="'+escapeAttr(cycle.id)+'">Завершить цикл</button>':'')+
      '<details class="g2u-related"><summary>Прекратить тест</summary><form data-g5-direct-stop="'+escapeAttr(cycle.id)+
      '"><label>Причина <input name="reason" required maxlength="500"></label><button type="submit">Зафиксировать прекращение</button></form></details>')+
    '</article>';
}

function g5DirectCloseCycle(id,reason='',productId='') {
  const cycle=g5DirectCycles(state).find(row=>row.id===id&&!row.completedAt&&g5DirectCanUseCycle(row,productId));
  if(!cycle)return;
  const available=g5DirectAvailable(state), now=new Date(), control=g5DirectControl(cycle,available,now);
  if(!reason&&!control.comparable)return;
  for(const window of control.windows)if(window.result)window.item.resultV1=structuredClone(window.result);
  const outcomes=control.windows.filter(window=>window.result).map(window=>g5DirectOutcome(window.result));
  cycle.record.completedAt=now.toISOString();
  cycle.record.closureReason=reason?'Тест прекращён · '+reason:[...new Set(outcomes)].join(' · ');
  cycle.record.controlDate=control.date;
  const applied=cycle.actions.flatMap(item=>[g5DirectDateInZone(item.changedAt,item.measurementV1?.conditions?.timeZone),
    item.executionV1?.resumedOn||'']).sort().at(-1)||'';
  cycle.record.latestBaselineDate=[cycle.record.latestBaselineDate,applied].sort().at(-1);
  g5DirectSyncControl({...cycle,...cycle.record},available,now);
  flashSaving();renderGate();
}

function g5DirectIterationHtml(item,available,result=g5DirectNextMeasurement(item,available),window=null) {
  const metric=G5_EVAL_METRICS[item.measurementV1?.metric]||item.measurementV1?.metric||'Показатель';
  const review=result?'<p>'+escapeHtml(metric)+' · '+g5EvalFormat(result.before)+' → '+g5EvalFormat(result.after)+' · '+
    (result.result===null?'Наблюдаем изменение':result.result?'Критерий выполнен':'Критерий пока не выполнен')+
    ' · '+escapeHtml(result.start+' — '+result.end+' · '+result.source)+'</p><p>'+escapeHtml(g5DirectOutcome(result))+
    '. Сравнение двух периодов фиксирует наблюдаемое изменение показателя. Изменения спроса и сезонности требуют отдельной проверки.</p>':
    item.status==='Выполнено'&&item.evaluationAction?.operation?
    '<p>Ожидает полного периода после выполнения с тем же объектом, определениями, охватом и длительностью.</p>':'';
  return '<article class="g2u-step" data-g5-direct-iteration="'+escapeAttr(item.id)+'"><p>'+
    escapeHtml((item.status||'')+' · '+(item.changeType||item.hypothesis||'')+' · '+String(item.changedAt||item.createdAt||'').slice(0,10))+'</p>'+
    (item.status==='Запланировано'&&item.evaluationAction?.operation?
      ' <details class="g2u-related"><summary>Уточнить фактические даты и условия</summary>'+
      '<label>Дата и время применения <input type="datetime-local" data-g5-direct-applied-at></label>'+
      '<label>Подтверждённое окончание обучения <input type="date" data-g5-direct-learning-until></label>'+
      '<label>Задержка конверсий, дней <input type="number" min="0" step="1" data-g5-direct-lag></label></details>'+
      '<button type="button" data-g5-direct-done="'+escapeAttr(item.id)+'">Отметить выполненным</button>':'')+review+(item.executionV1?.waitingForResume&&item.cycleId&&!item.executionV1.resumedOn&&
    g5DirectCycles(state,item.campaignId).some(row=>row.id===item.cycleId&&!row.completedAt)?
    '<form data-g5-direct-resume="'+escapeAttr(item.id)+'"><label>Подтверждённая дата возобновления <input type="date" name="resumedOn" required></label>'+
    '<button type="submit">Зафиксировать дату</button></form>':item.executionV1?.resumedOn?
    '<p>Показы возобновились · '+escapeHtml(item.executionV1.resumedOn)+'</p>':'')+
    (window?.readiness?'<p>'+escapeHtml(window.readiness)+'</p>':'')+
    (window?.needsLag?'<form data-g5-direct-control-lag="'+escapeAttr(item.id)+
      '"><label>Подтверждённая задержка конверсий, дней <input type="number" min="0" step="1" name="lag" required></label>'+
      '<button type="submit">Зафиксировать задержку</button></form>':'')+
    (window?.needsExport?'<form data-g5-direct-control-export="'+escapeAttr(item.id)+
      '"><p>'+escapeHtml(window.candidate.source)+'</p><label>Дата выгрузки в Директе <input type="date" name="exportedOn" min="'+
      escapeAttr(window.exportCutoff)+'" required></label><button type="submit">Подтвердить дату выгрузки</button></form>':'')+
    (item.measurementV1?g5DirectControlTable(item.measurementV1,result):'')+'</article>';
}
function g5DirectStructure(workspace,campaign) {
  const sources=(workspace.gate5?.yandexDirect?.structureSnapshots||[]).filter(row=>row.campaignId===campaign.cabinetId);
  return sources.at(-1)||null;
}
function g5DirectStructureHtml(campaign) {
  if(!campaign)return '';
  const structure=g5DirectStructure(state,campaign),account=campaign.evaluation?.accountId||'';
  if(!structure)return '<p>Для проверки пересечений фраз загрузите действующую структуру через «Дополнительный импорт и история».</p>';
  const linked=structure.sourceAccountId||structure.evaluation?.accountId||'';
  const label=escapeHtml('Структура · '+structure.sourceFile+' · №'+campaign.cabinetId);
  return '<p>'+label+' · '+(linked?escapeHtml('Кабинет '+linked):
    '<button type="button" class="btn secondary" data-g5-direct-structure="'+escapeAttr(structure.id)+
    '">Подтвердить, что файл из кабинета '+escapeHtml(account)+'</button>')+'</p>';
}

function g5DirectOpenScope(campaignId, productId=''){
  const product=productId&&guruV194Product(productId,state);
  if(product){
    const ui=guruV194Ui(state);
    ui.selectedProductId=product.id;
    ui.selectedCategoryId=megaPlatformProductCategoryIds(product,state)[0]||'__uncategorized__';
    guruV194PersistProductSelectionV1(state);
  }
  g5EvalSelectDirectRoute(product?'product':'company',product?.id||'');
  g5DirectSetSelection({productId:product?.id||'',campaignId,from:'',to:''});
  const workspace=state, currentProduct=product?.id||'';
  guruInvalidateGateViewCache();
  if(activeView==='gate'&&activeGateId==='gate-5')renderGate();
  else guruNavigateToGate('gate-5');
  requestAnimationFrame(()=>{
    if(state!==workspace||activeGateId!=='gate-5'||g5EvalView?.productId!==currentProduct)return;
    const direct=els.contentArea.querySelector('[data-g5-direct-workspace]');
    for(let node=direct;node&&node!==els.contentArea;node=node.parentElement)
      if(node.matches('details'))g5EvalSetDisclosure(node,true);
  });
}
function g5DirectRevealCycle(id,preferredProduct='') {
  const workspace=state,cycle=g5DirectCycles(workspace).find(row=>row.id===id);
  if(!cycle)return;
  const productId=preferredProduct&&g5DirectCycleVisible(cycle,preferredProduct)?preferredProduct:cycle.productId||'';
  g5DirectOpenScope(cycle.campaignId,productId);
  requestAnimationFrame(()=>{
    if(state!==workspace||activeGateId!=='gate-5')return;
    const target=els.contentArea.querySelector('[data-g5-direct-cycle="'+CSS.escape(id)+'"]');
    if(target)g3ProductJourneyRevealSource(target);
  });
}

function g5DirectCampaigns(workspace,productId='',available){
  const registered=(workspace.gate5?.campaignRegistry||[]).filter(c=>g5EvalFamily(c.evaluation?.tool)==='yandex_direct');
  if(!productId)return registered;
  const attributed=new Set(g5DirectProductItems(workspace,productId,available).map(item=>item.campaign.id));
  return registered.filter(c=>attributed.has(c.id)||gate5CampaignProductIdV230(c)===productId);
}
function g5DirectCampaignContext(campaign,available,productId='') {
  const sources=campaign?available.filter(item=>item.campaign.id===campaign.id):available;
  const products=new Set(sources.flatMap(item=>item.rows.map(row=>row.product_id||'').filter(Boolean)));
  const campaignProduct=campaign&&gate5CampaignProductIdV230(campaign);
  if(productId)products.add(productId);else if(campaignProduct)products.add(campaignProduct);
  const directions=new Set();
  const plans=new Map(),goals=new Set();
  for(const item of sources){
    const kind=item.doc.directReportV1.kind;
    if(['search','queries'].includes(kind))directions.add('Поиск');
    if(['rsya','sites'].includes(kind))directions.add('РСЯ');
    const meta=item.doc.evaluation;
    if(meta.conversionDefinition)goals.add(meta.conversionDefinition);
    const origin=g5DirectOrigin(item,state);
    if(origin.plan)plans.set(origin.plan.key,origin.plan.source);
  }
  if(/^(?:search|поиск)$/iu.test(campaign?.campaignType||campaign?.type||''))directions.add('Поиск');
  if(/^(?:rsya|рся)$/iu.test(campaign?.campaignType||campaign?.type||''))directions.add('РСЯ');
  const currentPlans=[...plans].map(([key])=>state.gate4Production?.campaigns?.[key]).filter(Boolean);
  return {products,directions,plans,goals,delivery:g5DirectDelivery(campaign,currentPlans.length===1?currentPlans[0]:null),
    expected:new Set(['summary',...(directions.has('Поиск')?['search','queries']:[]),...(directions.has('РСЯ')?['rsya','sites']:[])])};
}

function g5DirectCampaignHtml(campaign,context,cycle) {
  if(!campaign)return '<p>Выберите кампанию, чтобы увидеть её подтверждённые связи.</p>';
  const labels={active:'Активна',paused:'Остановлена',draft:'Черновик',unknown:'Статус неизвестен'};
  const delivery=context.delivery;
  const catalog=state.project?.catalogItemsV189||[];
  const owners=[...context.products].map(id=>catalog.find(row=>row.id===id)?.name||id).join(' · ');
  return '<p>'+escapeHtml([state.project?.name,campaign.type,[...context.directions].join(' · ')||'Размещения ещё не подтверждены'].filter(Boolean).join(' · '))+'</p>'+
    '<p>'+escapeHtml('Продукты: '+(owners||'Связь не подтверждена')+' · Цели измерения: '+([...context.goals].join(' · ')||'не указаны'))+'</p>'+
    (context.plans.size?'<p>'+escapeHtml('Утверждённый план · '+[...context.plans.values()].map(row=>row.campaignName||row.planApprovedAt).join(' · '))+'</p>':'')+
    '<p><strong>'+labels[delivery.status]+'</strong>'+escapeHtml(delivery.source?' · '+delivery.source:'')+(delivery.confirmedAt?' · '+escapeHtml(delivery.confirmedAt.slice(0,10)):'')+
    (cycle?' · Цикл '+cycle.number:'')+'</p>'+
    '<details class="g2u-related"><summary>Уточнить статус по кабинету Директа</summary><form data-g5-direct-delivery="'+escapeAttr(campaign.id)+
    '"><label>Подтверждённый статус <select name="status">'+Object.entries(labels).map(([id,label])=>
      '<option value="'+id+'"'+(id===delivery.status?' selected':'')+'>'+label+'</option>').join('')+
    '</select></label><button type="submit">Изменить статус в GURU</button></form></details>';
}

function g5DirectReportsHtml(items,expected,latestImport) {
  const missing=[...expected].filter(kind=>!items.some(item=>item.doc.directReportV1.kind===kind));
  const title=kind=>G5_DIRECT_REPORTS.find(report=>report.id===kind)?.title||kind;
  return (latestImport?'<p>Последний успешный импорт · '+escapeHtml(latestImport.slice(0,10))+'</p>':'')+
    (missing.length?'<p>Недостающие отчёты в выбранном периоде · '+escapeHtml(missing.map(title).join(' · '))+'</p>':'')+
    (items.length?'<details class="g2u-related"><summary>Текущие редакции · '+items.length+'</summary><ul>'+items.map(({snapshot,doc,campaign})=>
      '<li>'+escapeHtml([campaign.name,title(doc.directReportV1.kind),snapshot.periodStart+' — '+snapshot.periodEnd,
        doc.fileName,doc.importedAt?.slice(0,10)].filter(Boolean).join(' · '))+'</li>').join('')+'</ul></details>':'');
}

function g5DirectWorkspace(productId='') {
  const all=g5DirectAvailable(state), selection=g5DirectSelection(state,productId);
  const available=g5DirectProductItems(state,productId,all), readout=g5DirectReadout(available,selection);
  const campaigns=g5DirectCampaigns(state,productId,all);
  const scope=productId?'product':'company';
  const campaign=campaigns.find(c=>c.id===selection.campaignId);
  const account=campaign?.evaluation?.accountId||'';
  const actions=readout.items.flatMap(g5DirectDiagnostics).sort((a,b)=>(a.priority==='Высокий'?0:1)-(b.priority==='Высокий'?0:1));
  const summaryCount=readout.groups.filter(group=>group.summary).length;
  const sections=[['Сводка кампаний',['summary']],['Оптимизация Поиска',['queries','search']],['Оптимизация РСЯ',['sites','rsya']]]
    .map(([title,kinds])=>'<section class="g2u-step"><h4>'+title+'</h4>'+
      (readout.items.filter(item=>kinds.includes(item.doc.directReportV1.kind))
        .map(item=>g5DirectResult(item,available,new Set(actions.map(action=>action.snapshotId)))).join('')||
        '<p>За выбранный период отчёт отсутствует.</p>')+'</section>').join('');
  const oldFacts=g5EvalObservations(state,productId,'yandex_direct').filter(o=>
    (!selection.campaignId||o.campaign.id===selection.campaignId)&&(!selection.from||o.periodStart===selection.from)&&
    (!selection.to||o.periodEnd===selection.to));
  const legacy=oldFacts.length?'<details class="g2u-related"><summary>Ранее загруженные отчёты</summary>'+
    oldFacts.map(o=>g5EvalCard(o,scope)+g5EvalCard(o,scope,'plan')+g5EvalSourceRows(o)).join('')+'</details>':'';
  const context=g5DirectCampaignContext(campaign,available,productId);
  const knownIds=new Set(campaigns.map(row=>row.id));
  const cycles=g5DirectCycles(state,selection.campaignId).filter(row=>knownIds.has(row.campaignId)&&
    (!productId||g5DirectCycleVisible(row,productId)));
  const cycleHtml=cycle=>g5DirectCycleHtml(cycle,g5DirectCycleReports(state,cycle,all),productId);
  const active=cycles.filter(row=>!row.completedAt),finished=cycles.filter(row=>row.completedAt).reverse();
  const next=campaign&&!active.some(cycle=>g5DirectCanUseCycle(cycle,productId))?
    finished.find(cycle=>g5DirectCanUseCycle(cycle,productId)):null;
  const log=(state.gate5?.iterations||[]).filter(item=>!item.cycleId&&knownIds.has(item.campaignId)&&(!productId||item.product_id===productId)&&
    (!selection.campaignId||item.campaignId===selection.campaignId));
  const section=(id,title,body)=>'<section class="g2u-step" data-g5-direct-section="'+id+'"><h4>'+title+'</h4>'+body+'</section>';
  const campaignsHtml='<label>Рекламная кампания <select data-g5-direct-filter="campaignId"><option value="">Все кампании Директа</option>'+
    campaigns.map(c=>'<option value="'+escapeAttr(c.id)+'"'+(c.id===selection.campaignId?' selected':'')+'>'+
      escapeHtml(c.name+' · №'+c.cabinetId+' · '+(c.evaluation?.accountId||'кабинет не подтверждён'))+'</option>').join('')+'</select></label>'+
    g5DirectCampaignHtml(campaign,context,active[0]);
  const reports='<label>Начало периода <input type="date" data-g5-direct-filter="from" value="'+escapeAttr(selection.from)+'"></label>'+
    '<label>Конец периода <input type="date" data-g5-direct-filter="to" value="'+escapeAttr(selection.to)+'"></label>'+
    '<label class="btn secondary">Загрузить отчёты <input type="file" accept=".xlsx" multiple data-g5-direct-files></label>'+
    '<div data-g5-direct-preview>'+g5DirectPreview(g5DirectDraft?.workspace===state&&(g5DirectDraft.selection.productId||'')===productId?g5DirectDraft:null)+'</div>'+
    g5DirectReportsHtml(readout.items,context.expected,available.filter(item=>!campaign||item.campaign.id===campaign.id)
      .map(item=>item.doc.importedAt).filter(Boolean).sort().at(-1))+g5DirectTemplates(account,readout.items,context.expected)+
    g5DirectStructureHtml(campaign)+legacy+g5EvalImportHistory(productId,'yandex_direct');
  const analysis='<button type="button" class="btn secondary" data-g5-eval-ai="'+scope+'" data-tool="yandex_direct" data-g5-direct-ai'+
    (readout.items.length?'':' disabled')+'>ИИ · Анализ и оптимизация</button>';
  const checkLink={reconcile:['reports','К отчётам'],metadata:['reports','К настройкам выгрузки'],
    'query-gap':['gate-1','К аналитике спроса'],'verify-goal':['gate-2','К проверке целей Метрики']};
  const plan=actions.map(action=>{
    const [target,label]=checkLink[action.code];
    return '<article><p><strong>'+escapeHtml(action.priority+' · '+action.title)+'</strong> · '+escapeHtml(action.status)+
      '</p><p>'+escapeHtml(action.evidence)+' · №'+escapeHtml(action.campaignId)+' · '+escapeHtml(action.file)+'</p><p>'+
      escapeHtml(action.action)+'</p><p>'+escapeHtml(action.check)+'</p><button type="button" data-g5-direct-target="'+target+'">'+
      label+'</button></article>';
  }).join('')+g5DirectRecommendationLists(readout,productId)+g5EvalDecisionsHtml(productId,'yandex_direct',new Set(readout.items.map(item=>item.snapshot.id)));
  return '<div class="g2vk-service-body" data-g5-direct-workspace data-g5-eval-tool="yandex_direct" data-scope="'+scope+
    '" data-product-id="'+escapeAttr(productId)+'">'+
    section('campaign','Рекламная кампания',campaignsHtml)+
    section('reports','Отчёты и исходные данные',reports)+
    section('efficiency','Эффективность кампании','<p>'+readout.items.length+' срезов · '+readout.periods.length+' периодов</p>'+
      (productId?'<p>Учитываются только строки, относящиеся к продукту. Нераспределённые показатели доступны в разделе «Компания».</p>':'')+
      (!summaryCount&&readout.items.length?'<p>Для общего результата кампании нужен сводный отчёт. Ниже — данные отдельных срезов.</p>':'')+
      (readout.overlapping.length?'<p>Пересекающиеся периоды показаны только при точном выборе их дат.</p>':'')+
      (readout.groups.some(group=>group.ambiguous)?'<p>За один период есть несколько вариантов одного среза. Показатели выведены по источникам.</p>':'')+sections)+
    section('analysis','Анализ и рекомендации ИИ',analysis)+
    section('plan','План оптимизации',plan||'<p>Добавьте отчёты и выполните анализ, чтобы сформировать план.</p>')+
    section('control','Применение изменений и контроль',active.map(cycle=>cycleHtml(cycle)).join('')||
      (next?'<p>Последний цикл завершён. Если нужны изменения, оцените новые отчёты. Можно продолжить наблюдение.</p>'+
        '<button type="button" class="btn secondary" data-g5-direct-next="'+escapeAttr(next.id)+'">Перейти к анализу следующего цикла</button>':
        '<p>Цикл начнётся после согласования первого действия по кампании.</p>'))+
    section('history','История оптимизации',finished.map(cycle=>'<details class="g2u-related"><summary>Цикл '+cycle.number+
      ' · '+escapeHtml(cycle.completedAt.slice(0,10))+'</summary>'+cycleHtml(cycle)+'</details>').join('')+
      (log.length?'<details class="g2u-related"><summary>Ранее принятые решения</summary>'+
        log.map(item=>g5DirectIterationHtml(item,available)).join('')+'</details>':'')+
      (!finished.length&&!log.length?'<p>Завершённых циклов пока нет.</p>':''))+
    g5EvalLegacyRows(scope,productId)+'</div>';
}
async function g5DirectLoad(files,workspace,selection) {
  const request=++g5DirectFileRequest;
  g5DirectDraft={workspace,selection,loading:true};
  const paint=()=>{ const host=document.querySelector('[data-g5-direct-preview]');if(host&&g5EvalStable(g5DirectEventSelection(host))===g5EvalStable(selection))host.innerHTML=g5DirectPreview(g5DirectDraft); };
  paint();
  const results=await Promise.allSettled(files.map(async file=>{
    if(!/\.xlsx$/i.test(file.name)) throw Error('Используйте XLSX.');
    const {sheets}=await g5ReadYandexFile(file);
    const payload=g5EvalParse(file.name,sheets);
    if(!payload.directReportV1) throw Error('Не распознана шапка XLSX из Яндекс Директа.');
    if(payload.errors.length) throw Error(payload.errors.join(' · '));
    const meta=payload.evaluationV1;
    const profile=G5_DIRECT_REPORTS.find(item=>item.id===payload.directReportV1.kind);
    if(profile) meta.tool=profile.tool;
    const saved=(workspace.gate5?.yandexDirect?.imports||[]).filter(doc=>!doc.supersededBy&&doc.directReportV1&&
      doc.evaluation?.accountId===meta.accountId&&doc.evaluation?.tool===meta.tool&&
      doc.directReportV1.kind===payload.directReportV1.kind).map(doc=>doc.evaluation);
    // A previous report can confirm the account time zone. Its filters may vary by export.
    const zones=[...new Set(saved.map(meta=>meta.timeZone).filter(Boolean))];
    if(!meta.timeZone&&zones.length===1) meta.timeZone=zones[0];
    return payload;
  }));
  if(request!==g5DirectFileRequest||workspace!==state)return;
  const errors=results.flatMap((result,index)=>result.status==='rejected'?[files[index].name+' — '+result.reason.message]:[]);
  g5DirectDraft={workspace,selection,payloads:results.flatMap(result=>result.status==='fulfilled'?[result.value]:[]),errors,fileErrors:!!errors.length};
  paint();
}
function g5EvalToolHtml(item,productId,scope){
  const tool=item.id,status=item.id==='yandex_search'?'':g5EvalImportStatusHtml(productId,item.id),importHost=`<div data-g5-eval-context-import-host="${item.id}"></div>`,active=g5EvalView?.scope===scope&&g5EvalView.tool===tool&&g5EvalView.productId===productId;
  const monitoring=tool==='yandex_organic'&&scope==='company'?g2wmMonitoringHtml():'';
  const search=tool==='yandex_search';
  const compact=search||tool==='yandex_rsya'||tool==='yandex_organic';
  const profile=compact?null:g5EvalExportReports(tool)[0];
  const purpose=profile&&(profile.id==='verified-file'?profile.title:profile.purpose);
  const title=g5EvalToolLabel(tool);
  const opening=`<details class="g2vk-service g5-eval-instrument" data-g5-eval-tool="${tool}" data-scope="${scope}" data-product-id="${escapeAttr(productId)}" data-ui-keeper-key="${escapeAttr(JSON.stringify(['g5-eval-tool',scope,productId,tool]))}"${active?' open':''}><summary class="g2vk-service-header" data-g5-eval-select="${tool}" data-scope="${scope}" data-product-id="${escapeAttr(productId)}"><span class="g2vk-service-main"><span class="g2vk-service-heading"><strong>${escapeHtml(title)}</strong>${status}</span>${purpose?`<span class="g2u-purpose">${escapeHtml(purpose)}</span>`:''}</span></summary>`;
  if(search)return `${opening}${active?g5SearchWorkspace(productId):''}</details>`;
  if(!active)return `${opening}${monitoring}${g5EvalExportGuide(tool,scope,productId)}<button type="button" class="btn secondary" data-g5-eval-import="${tool}" data-scope="${scope}" data-product-id="${escapeAttr(productId)}">Импортировать отчёт</button>${importHost}</details>`;
  const facts=g5EvalObservations(state,productId,tool).filter(o=>g5EvalVisible(o)),plans=g5EvalActivities(productId).filter(a=>g5EvalToolMatches(a.tool,tool));
  const section=(key,title,body)=>`<section class="g2u-step" data-g5-eval-function="${key}">${title?`<h4 class="g2u-title"><strong>${title}</strong></h4>`:''}${body}</section>`;
  let rsyaFacts='';
  if(tool==='yandex_rsya'){
    let slices=g5DirectAvailable(state).filter(row=>row.doc.evaluation.tool===tool&&
      (productId||g5EvalVisible({campaign:row.campaign,periodStart:row.snapshot.periodStart,periodEnd:row.snapshot.periodEnd})));
    const comparable=slices;
    if(slices.length&&facts.length){
      // A file could already have been imported in the shared Direct flow and
      // again in its placement. Keep both historical entries. Suppress only
      // the second display of the same confirmed period, definition and rows.
      const key=doc=>JSON.stringify([g5EvalImportAxis({type:doc.type, evaluationV1:{...doc.evaluation,directCompanyAnalysis:false},
        directReportV1:{...doc.directReportV1,kind:''}}),doc.entityIds,doc.directReportV1.totals,doc.sourceRecords]);
      const ids=new Set(facts.map(row=>row.snapshot.importId));
      const shown=new Set((state.gate5?.yandexDirect?.imports||[]).filter(doc=>
        ids.has(doc.id)&&doc.directReportV1&&doc.evaluation?.tool===tool&&Array.isArray(doc.sourceRecords)).map(key));
      slices=slices.filter(row=>!shown.has(key(row.doc)));
    }
    const withoutDuplicatedDiagnostics=new Set();
    rsyaFacts=productId?g5DirectProductResults(productId,slices):
      slices.map(row=>g5DirectResult(row,comparable,withoutDuplicatedDiagnostics)).join('');
  }
  const context=g5EvalToolContext(state,productId,tool);
  const decisions=g5EvalDecisionsHtml(productId,tool);
  const body=section('sources','',`${g5EvalExportGuide(tool,scope,productId)}<button type="button" class="btn secondary" data-g5-eval-import="${tool}" data-scope="${scope}" data-product-id="${escapeAttr(productId)}">Импортировать отчёт</button>${importHost}${g5EvalImportHistory(productId,tool)}${item.sourceIds.map(s=>`<p>${escapeHtml(s.title)} · ${escapeHtml(s.service||'')} · источник Gate3</p>`).join('')}${g5EvalLegacyRows(scope,productId)}`)+
    section('facts','Фактические результаты',facts.map(o=>g5EvalCard(o,scope)+g5EvalSourceRows(o)).join('')+
      rsyaFacts||
      '<p>Нет подтверждённых показателей этого инструмента. Импортируйте отчёт; неизвестные значения не заменяются нулями.</p>')+
    section('plan','План и прогноз',`${facts.map(o=>g5EvalCard(o,scope,'plan')).join('')}${plans.map(a=>`<p>${escapeHtml(a.source.campaignName||a.key)} · ${escapeHtml(a.source.launchStatus||'Статус не задан')} · бюджет ${escapeHtml(a.source.budget||'не задан')} · ID ${escapeHtml(a.key)}</p>`).join('')}<details><summary>Связанные цели, семантика, материалы и исторические прогнозы</summary><pre>${escapeHtml(JSON.stringify({goals:context.goals,companyGoals:context.companyGoals,strategy:context.strategy,gate1:context.gate1,plans:context.campaigns,structure:context.structure,forecasts:context.observations.map(o=>o.forecast).filter(Boolean)},null,2))}</pre></details><button type="button" data-g5-eval-source="gate-4">Открыть связанные инструменты Gate3</button>`)+
    section('compare','План, факт и отклонение',g5EvalTotals(state,productId,facts).map(g=>`<p><b>Совокупно · ${escapeHtml(G5_EVAL_TOOLS[g.tool][1])}</b> · ${escapeHtml(g.periodStart)} — ${escapeHtml(g.periodEnd)}: ${Object.entries(g.metrics).map(([k,v])=>escapeHtml(G5_EVAL_METRICS[k])+': '+g5EvalFormat(v,k==='spend'?g.currency:'шт.')).join('; ')}; выручка ${g5EvalFormat(g.revenue,g.currency)}; результат ${g5EvalFormat(g.profit,g.currency)}; ROMI ${g5EvalFormat(g.romi===null?null:g.romi*100,'%')}. Совместимые срезы складываются один раз; периоды, источники и охват не объединяются.</p>`).join('')+facts.map(o=>g5EvalCard(o,scope,'compare')).join('')+'<p>Для сравнения плана, прогноза и факта нужны совпадающие период, источник и определения.</p>')+
    section('ai','',`<button type="button" data-g5-eval-ai="${scope}" data-tool="${tool}" data-product-id="${escapeAttr(productId)}">ИИ · Анализ и оптимизация</button>`)+
    (decisions?section('recommend','Рекомендации и инструкции',decisions):'');
  return `${opening}${monitoring}${body}</details>`;
}
function g5EvalPlatforms(productId='',scope='company',catalog=g5EvalCatalog(productId)){
  const groups=new Map(),separate=[];
  for(const item of catalog){
    // Existing analytics, business and reviews stay available outside the
    // approved tree. Their tool IDs and data routing do not change.
    if(item.platform==='Яндекс'&&item.id!=='yandex_organic'&&g5EvalFamily(item.id)!=='yandex_direct'){
      separate.push(item);
      continue;
    }
    const categories=groups.get(item.platform)||new Map();
    groups.set(item.platform,categories);
    const category=g5EvalToolCategory(item.id);
    const items=categories.get(category)||[];
    items.push(item);
    categories.set(category,items);
  }
  const renderTool=item=>g5EvalToolHtml(item,productId,scope);
  const renderCategory=items=>{
    const direct=items.filter(item=>g5EvalFamily(item.id)==='yandex_direct');
    const others=items.filter(item=>!direct.includes(item));
    if(!direct.length)return others.map(renderTool).join('');
    const placements=['yandex_search','yandex_rsya'].flatMap(id=>direct.filter(item=>item.id===id));
    const legacy=g5EvalView===g5EvalDirectRoute&&g5EvalView?.scope===scope&&g5EvalView.productId===productId;
    if(!placements.length&&!legacy)return others.map(renderTool).join('');
    const key=escapeAttr(JSON.stringify(['g5-eval-family',scope,productId,'yandex_direct']));
    return `<details class="g2vk-service" data-g5-eval-family="yandex_direct" data-ui-keeper-key="${key}">
      <summary class="g2vk-service-header"><span class="g2vk-service-heading"><strong>Яндекс Директ</strong></span></summary>
      ${placements.map(renderTool).join('')}${legacy?g5DirectWorkspace(productId):''}
    </details>${others.map(renderTool).join('')}`;
  };
  return [...groups].map(([platform,categories])=>{
    const ordered=platform==='Яндекс'?['Реклама','Органический поиск']:categories.keys();
    const sections=[...ordered].filter(category=>categories.has(category)).map(category=>`<section class="g2vk-subservice" aria-label="${escapeAttr(category)}"><div class="g2vk-category-header">${escapeHtml(category)}</div>${renderCategory(categories.get(category))}</section>`).join('');
    if(!sections)return '';
    return `<details class="g2sb-block g2u-block g5-eval-platform g2vk-block" data-g5-eval-platform="${escapeAttr(platform)}"><summary class="g2sb-header"><span class="g2sb-header-main"><span class="g2sb-heading"><strong class="g2sb-title">${escapeHtml(platform)}</strong></span></span></summary><div class="g2sb-body">${sections}</div></details>`;
  }).join('')+separate.map(renderTool).join('');
}
function g5EvalRestorePlatformDisclosure(root){
  const preferences=state.ui?.disclosureOpenV512;
  if(!preferences)return;
  const restore=(node,key,oldKey)=>{
    if(!Object.hasOwn(preferences,key)&&Object.hasOwn(preferences,oldKey))
      g5EvalSetDisclosure(node,preferences[oldKey]);
  };
  // Keep the old platform and Direct expansion preferences after regrouping.
  for(const platform of root.querySelectorAll('[data-g5-eval-platform]')){
    const platformKey=guruDisclosureKeyV512(platform);
    const oldPlatformKey=platformKey.replace('.g5-eval-platform.g2vk-block:', '.g5-eval-platform:');
    restore(platform,platformKey,oldPlatformKey);
    const family=platform.querySelector('[data-g5-eval-family]');
    if(family)restore(family,guruDisclosureKeyV512(family),oldPlatformKey+'/div.g2sb-body:0/details.:0');
  }
}
const g5EvalPreviousImportHtml=renderGate5YandexImport;
renderGate5YandexImport=function(){const p=g5EvalPendingImportForView();let html=g5EvalPreviousImportHtml.call(this,p).replaceAll('Импорт Яндекс Директ','Импорт отчётов').replace('Загрузить XLSX / CSV','Загрузить XLSX / XLS / CSV / TSV / TXT');const entry=p?.entryContext||g5EvalCurrentImportEntry(g5EvalView||{});html=html.replaceAll('>Не загружен</span>','>Файл не выбран</span>').replace('Не загружен. Выберите XLSX / CSV из Яндекс Директа — тип будет определён автоматически, затем появится предпросмотр.','Выберите новый файл CSV / XLSX / XLS / TSV / TXT. После распознавания проверьте значения и подтвердите импорт.');if(entry){html=html.replace(/<p class="gate5-muted">Единая точка загрузки:.*?<\/p>/,'<p class="gate5-muted">Отчёт выбранного инструмента: распознавание → предпросмотр → подтверждённый импорт.</p>').replace('<div class="gate5-table-wrap" style="margin-top:12px">','<details><summary>История файлов этого инструмента</summary><div class="gate5-table-wrap" style="margin-top:12px">').replace('</table></div></div>','</table></div></details></div>');}html=html.replace('<h4>Импорт отчётов</h4>',`<h4>${entry?'Импорт · '+escapeHtml(G5_EVAL_TOOLS[entry.tool][1]):'Дополнительный импорт и история'}</h4>`);if(!p?.evaluationV1)return html;const c=p.evaluationV1,esc=escapeHtml,field=(key,label,type='text')=>`<label>${label}<input type="${type}" data-g5-eval-meta="${key}" value="${escapeAttr(c[key]||'')}"></label>`;const select=(key,label,options)=>`<label>${label}<select data-g5-eval-meta="${key}"><option value="">Уточните</option>${options.map(([value,name])=>`<option value="${escapeAttr(value)}"${c[key]===value?' selected':''}>${esc(name)}</option>`).join('')}</select></label>`;const missing=Object.keys(G5_EVAL_METRICS).filter(k=>p.records.every(r=>r[k]===null||r[k]===undefined));const mode=html.includes('data-g5-duplicate-mode')?'':'<label>Повторный период<select data-g5-duplicate-mode><option value="skip">Оставить существующий</option><option value="update">Обновить с сохранением истории</option></select></label>';const mappings=g5EvalEntityIds(p).map(external=>{const legacy=(state.gate5.campaignRegistry||[]).filter(x=>!x.sourceKey&&x.cabinetId===external);return legacy.length?`<label>Подтвердите прежнюю кампанию · ID ${esc(external)}<select data-g5-eval-campaign-map="${escapeAttr(external)}"><option value="">Связь не подтверждена</option>${legacy.map(x=>`<option value="${escapeAttr(x.id)}"${c.campaignMappings?.[external]===x.id?' selected':''}>${esc(x.name)} · ${esc(x.id)}</option>`).join('')}</select></label>`:'';}).join('');const form=`<section class="g5-eval-import-meta">${mode}<h4>Проверка источника и принадлежности</h4>${p.contextPeriod?'<p>Период взят из выбранного фильтра GURU, потому что в файле он не распознан. Сверьте его с исходным отчётом перед подтверждением.</p>':''}${p.contextAttribution?'<p>Продукт подставлен по подтверждённой уникальной связи ID кампании и кабинета. Сверьте принадлежность с источником перед подтверждением.</p>':''}${mappings}${select('tool','Инструмент',Object.entries(G5_EVAL_TOOLS).filter(([id])=>guruMarketingToolVisible(id)).map(([id,row])=>[id,row[0]+' · '+row[1]]))}${field('campaignType','Тип кампании, как указан в источнике')}${field('accountId','ID кабинета / счётчика / канала')}${field('currency','Валюта ISO')}${field('timeZone','Часовой пояс IANA')}${field('periodStart','Начало периода','date')}${field('periodEnd','Конец периода','date')}${select('scope','Уровень принадлежности',[['company','Компания / не атрибутировано'],['product','Продукт по ID']])}${select('productId','Продукт',guruV194Products(state).map(p=>[p.id,p.name+' · '+p.id]))}${field('objectId','ID объекта, если он отсутствует в файле')}${field('conversionDefinition','Что означает конверсия в этом отчёте')}${p.type==='business'?field('attributionModel','Модель атрибуции связанного отчёта Директа')+field('vatMode','Режим НДС связанного отчёта Директа')+field('coverage','Охват связанных оплат'):''}${select('conversionKind','Смысл конверсии для рублёвой модели Gate6',[['lead','Подтверждённая заявка'],['other','Другая цель — в модель заявок не передавать']])}${select('salesDefinition','Определение заказов',[['orders','Заказы без подтверждения оплаты'],['paid_sales','Подтверждённые оплаченные продажи']])}<label><input type="checkbox" data-g5-eval-meta="confirmed"${c.confirmed?' checked':''}>Источник, период, определения и принадлежность проверены</label><p>Будут добавлены/обновлены ${p.records.length} строк; неизвестные показатели: ${esc(missing.map(k=>G5_EVAL_METRICS[k]).join(', ')||'нет')}. Сходство названия кампании не является атрибуцией продукта. Без product_id результат остаётся на уровне компании.</p><ul data-g5-eval-issues>${g5EvalIssues(p).map(s=>`<li>${esc(s)}</li>`).join('')}</ul><p>Совпадений с активными версиями: <span data-g5-eval-duplicates>${g5EvalDuplicates(p).length}</span>. Повтор не суммируется; обновление требует выбора в поле режима.</p></section>`;const sample=`<details><summary>Первые строки исходного отчёта</summary><pre>${esc(JSON.stringify(p.records.slice(0,5),null,2))}</pre></details>`;return html.replace('<div class="gate5-actions">',form+sample+'<div class="gate5-actions">');};
function g5EvalForecastProjection(g5){
  const snapshots=(g5.periodSnapshots||[]).filter(s=>!s.evaluation||(!s.evaluation.directCompanyAnalysis&&s.evaluation.currency==='RUB'&&s.evaluation.conversionKind==='lead'&&G5_EVAL_TOOLS[s.evaluation.tool]?.[2]==='paid'));
  const contexts=new Map();for(const s of snapshots.filter(s=>s.evaluation)){const keys=contexts.get(s.campaignId)||new Set();keys.add(g5EvalStable([s.evaluation.currency,s.evaluation.timeZone,s.evaluation.conversionDefinition]));contexts.set(s.campaignId,keys);}
  const periodSnapshots=snapshots.filter(s=>!s.evaluation||contexts.get(s.campaignId)?.size===1).filter(s=>!s.evaluation||!snapshots.some(t=>t.campaignId===s.campaignId&&t.periodStart<=s.periodEnd&&t.periodEnd>=s.periodStart&&t.evaluation?.tool!==s.evaluation.tool));
  const links=(g5.links||[]).filter(l=>!l.evaluation||periodSnapshots.some(s=>s.evaluation&&s.campaignId===l.campaignId&&s.periodStart===l.periodStart&&s.periodEnd===l.periodEnd&&s.evaluation.currency===l.evaluation.currency&&s.evaluation.timeZone===l.evaluation.timeZone)).map(l=>l.evaluation&&l.evaluation.salesDefinition!=='paid_sales'?{...l,orders:null,sales:null}:l);
  return {...g5,periodSnapshots,links};
}
const g5EvalPreviousG8Product=g8ProductDataV3;
g8ProductDataV3=function(product){
  const result=g5EvalPreviousG8Product.apply(this,arguments), projected=g5EvalForecastProjection(result.projected);
  if(!product)return {...result,projected};
  const direct=g5DirectReportingObservations(state,product.id).filter(row=>row.currency==='RUB'&&row.snapshot.evaluation.conversionKind==='lead');
  const overlap=(a,b)=>a.campaignId===b.campaignId&&a.periodStart<=b.periodEnd&&b.periodStart<=a.periodEnd;
  const accepted=direct.filter(row=>!projected.periodSnapshots.some(snapshot=>overlap(snapshot,row.snapshot)));
  const campaigns=[...new Map([...result.campaigns,...accepted.map(row=>row.campaign)].map(c=>[c.id,c])).values()];
  const linkMatches=(link,fact)=>fact.campaign.id===link.campaignId&&fact.periodStart===link.periodStart&&fact.periodEnd===link.periodEnd;
  const couldJoin=(link,fact)=>{
    const from=g8DateOnlyV3(link.periodStart),to=g8DateOnlyV3(link.periodEnd||link.date);
    return fact.campaign.id===g8TextV3(link.campaignId)&&(from||to)&&
      (!from||from===fact.periodStart)&&(!to||to===fact.periodEnd);
  };
  const links=projected.links.filter(link=>!accepted.some(row=>couldJoin(link,row)));
  for(const row of accepted){
    const candidates=(state.gate5?.links||[]).filter(link=>linkMatches(link,row)&&
      g5DirectPaidLinkMatches(link,row.snapshot.evaluation,product.id));
    if(candidates.length===1)links.push(candidates[0]);
  }
  return {campaigns,projected:{...projected,links,periodSnapshots:[...projected.periodSnapshots,
    ...accepted.map(row=>({...row.snapshot,evaluation:{...row.snapshot.evaluation,directCompanyAnalysis:false}}))]}};
};
function g5DirectPaidLinkMatches(link,evaluation,productId){
  const conditions=link.evaluation;
  return conditions?.confirmed===true&&conditions.scope==='product'&&conditions.productId===productId&&
    conditions.salesDefinition==='paid_sales'&&conditions.tool===evaluation.tool&&
    Boolean(evaluation.coverage)&&g5DirectComparable(evaluation)&&
    g5DirectComparisonKey(conditions)===g5DirectComparisonKey(evaluation);
}
// The older company bridge has no units/definitions at all. Preserve its
// existing source set until that bridge can describe a typed context.
for(const name of ['g8LatestGate5Periods','g8LatestBusinessLink']){
  const previous=globalThis[name];globalThis[name]=function(){const old=state.gate5;if(!old)return previous.apply(this,arguments);state.gate5={...old,periodSnapshots:(old.periodSnapshots||[]).filter(s=>!s.evaluation),links:(old.links||[]).filter(l=>!l.evaluation)};try{return previous.apply(this,arguments);}finally{state.gate5=old;}};
}
const g5EvalPreviousG8Observation=g8ObservationV3;
g8ObservationV3=function(snapshot){const result=g5EvalPreviousG8Observation.apply(this,arguments);if(snapshot.evaluation)result.evaluation=structuredClone(snapshot.evaluation);return result;};
const g5EvalPreviousG8Actual=g8SnapshotActualV3;
g8SnapshotActualV3=function(snapshot){
  const start=snapshot?.forecastPeriod?.start,end=snapshot?.forecastPeriod?.end;
  const typed=(state.gate5?.periodSnapshots||[]).some(s=>s.evaluation&&!s.evaluation.directCompanyAnalysis&&s.campaignId===snapshot?.campaignId&&s.periodStart<=end&&s.periodEnd>=start)||
    g5DirectReportingObservations(state,snapshot?.product_id).some(row=>row.campaign.id===snapshot.campaignId&&row.periodStart<=end&&row.periodEnd>=start);
  if(typed){
    const product=guruV194Product(snapshot.product_id,state),data=product?g8ProductDataV3(product):null,campaign=data?.campaigns.find(c=>c.id===snapshot.campaignId);
    const used=campaign?g8ObservationsV3(product,{...data,campaign,campaignId:campaign.id}).filter(r=>r.periodStart>=start&&r.periodEnd<=end):[];
    if(!snapshot.currency||!snapshot.timeZone||!snapshot.metricDefinition||!g5EvalBeforePeriod(snapshot.createdAt,start,snapshot.timeZone)||!used.some(r=>r.periodStart===start&&r.periodEnd===end)||used.some(r=>!r.evaluation||r.evaluation.currency!==snapshot.currency||r.evaluation.timeZone!==snapshot.timeZone||r.evaluation.conversionDefinition!==snapshot.metricDefinition))return {available:false,reason:'Выбранный источник факта не подтверждает весь период, валюту, часовой пояс и определение исторического прогноза. Исходная история сохранена.'};
  }
  return g5EvalPreviousG8Actual.apply(this,arguments);
};

function g5EvalLegacyProjection(g5,view){
  const copy=structuredClone(g5);const campaigns=(copy.campaignRegistry||[]).filter(c=>(view.scope!=='product'||gate5CampaignProductIdV230(c)===view.productId)&&(g5EvalToolMatches(c.evaluation?.tool||g5EvalTool(c.platform+' '+c.type)||'other',view.tool)||(copy.periodSnapshots||[]).some(s=>s.campaignId===c.id&&g5EvalToolMatches(s.evaluation?.tool,view.tool))));
  const ids=new Set(campaigns.map(c=>c.id)),external=new Set(campaigns.map(c=>c.cabinetId));copy.campaignRegistry=campaigns;
  const belongs=r=>r.campaignInternalId?ids.has(r.campaignInternalId):ids.has(r.campaignId)||external.has(r.campaignId);
  for(const key of ['periodSnapshots','links','iterations','assessments','comparisons','finalDecisions'])copy[key]=(copy[key]||[]).filter(belongs);
  copy.goals=(copy.goals||[]).filter(r=>view.scope!=='product'||(r.product_id||r.productId)===view.productId||ids.has(r.campaignId));
  copy.reports=Object.fromEntries(Object.entries(copy.reports||{}).map(([k,rows])=>[k,rows.filter(belongs)]));
  for(const owner of [copy.setup,copy.yandexDirect])if(owner)for(const key of ['campaigns','groups','ads','phrases','landings','regions','negativePhrases'])if(owner[key])owner[key]=Object.fromEntries(Object.entries(owner[key]).filter(([,r])=>belongs(r)||external.has(r.id)));
  copy.ui||={};copy.ui.filters={...(copy.ui.filters||{})};if(copy.ui.filters.campaignId&&!ids.has(copy.ui.filters.campaignId))copy.ui.filters.campaignId='';
  return copy;
}
let g5EvalFilterProjection=null;
const g5EvalPreviousFilters=renderGate5Filters;
renderGate5Filters=function(){if(!g5EvalFilterProjection)return g5EvalPreviousFilters.apply(this,arguments);const old=state.gate5;state.gate5=g5EvalFilterProjection;try{return g5EvalPreviousFilters.apply(this,arguments);}finally{state.gate5=old;}};
function g5EvalCurrentImportEntry({tool,scope,productId}){
  const entry=g5EvalEntry;
  return entry&&entry.companyId===(state.project?.id||'')&&entry.tool===tool&&
    entry.scope===scope&&entry.productId===productId?entry:null;
}
function g5EvalPendingImportForView(){
  const p=g5YandexPendingImport;
  const owner=p?.uiImportOwner||p?.entryContext;
  if(!p||!owner||!g5EvalView)return null;
  const {tool,scope,productId}=g5EvalView;
  return owner.companyId===(state.project?.id||'')&&owner.tool===tool&&
    owner.scope===scope&&owner.productId===productId?p:null;
}
function g5EvalImportInputOwner(input){
  const owner=input.closest('[data-g5-eval-tool]');
  if(!owner)return null;
  const {g5EvalTool:tool,scope,productId}=owner.dataset;
  return {tool,scope,productId,companyId:state.project?.id||''};
}
function g5EvalImportEntryForInput(input){
  const owner=input.closest('[data-g5-eval-tool]');
  if(!owner)return null;
  const {g5EvalTool:tool,scope,productId}=owner.dataset;
  return g5EvalCurrentImportEntry({tool,scope,productId})||
    (!productId&&(owner.matches('[data-g5-direct-workspace]')||owner.querySelector('[data-g5-direct-workspace]'))?
      null:g5EvalExportContext(tool,scope,productId));
}
function g5EvalMountLegacy(legacy,root){
  const blocks=root.querySelector('[data-g5-eval-legacy-blocks]');
  if(!legacy||!blocks)return;
  const importCard=legacy.querySelector('[data-g5-yandex-file]')?.closest('.gate5-card');
  if(importCard){
    const instrument=blocks.closest('[data-g5-eval-tool]');
    const host=instrument.querySelector('[data-g5-eval-context-import-host]');
    if(host)host.append(importCard);
    // The company Direct batch uploader already lives in Reports. Keep its
    // older import/history editor under the existing snapshots disclosure.
  }
  const filters=legacy.querySelector(':scope > [data-g5-eval-registry-filters]');
  for(const node of [...legacy.querySelectorAll(':scope > .gate5-block')]){
    const section=node.querySelector(':scope > [data-gate5-open]').dataset.gate5Open;
    node.dataset.uiKeeperKey=JSON.stringify(['g5-eval-block',blocks.dataset.g5EvalLegacyBlocks,section]);
    if(section==='registry'&&filters)node.querySelector('.gate5-block-body').prepend(filters);
    blocks.append(node);
  }
}
function g5EvalRestoreLegacyDisclosures(root){
  const ui=state.gate5?.ui;
  const scopeKey=g5EvalLegacyScopeKey(g5EvalView.scope,g5EvalView.productId);
  const oldPreferences=ui?.scopedOpenBlocks?.[scopeKey]||{...(ui?.openBlocks||{[ui?.openBlock||'registry']:true}),input:true};
  const preferences=state.ui?.disclosureOpenV512||{};
  for(const detail of root.querySelectorAll('.g5-eval-legacy-blocks > .gate5-block')){
    const section=detail.querySelector(':scope > [data-gate5-open]').dataset.gate5Open;
    const key=guruDisclosureKeyV512(detail);
    if(oldPreferences[section]&&!Object.hasOwn(preferences,key))
      guruSetDisclosurePreferenceV512(key,true,{save:false});
  }
}
let g5EvalWebmasterJump = null;
// A saved legacy selection is not a request to mount its old workspace.
// Only the existing Navigator and source links can open that workspace.
let g5EvalDirectRoute = null;
function g5EvalSelectDirectRoute(scope, productId){
  const ui=state.ui||={};
  if(g5EvalDirectRoute&&ui.g5EvalToolView===g5EvalDirectRoute&&
      g5EvalDirectRoute.scope===scope&&g5EvalDirectRoute.productId===productId)return false;
  ui.g5EvalToolView=g5EvalDirectRoute={scope,productId,tool:'yandex_direct'};
  return true;
}
renderGate5Integrated=function(gate,cards){
  const mounted=els.contentArea.querySelector('.g5-evaluation');
  if(mounted?.dataset.g5EvalProjectId===activeProjectId)
    guruCapturePendingDisclosurePreferences(mounted,'.g5-eval-legacy-blocks > details[data-guru-disclosure-key-v512]');
  const original=state;let legacy;
  // Old RUB report forms remain available for old reports. Typed reports use
  // their own units above; never feed USD or nulls into a legacy RUB total.
  const selectedId=gate5SelectedProductV230()?.id||'';
  const view=original.ui?.g5EvalToolView;
  if(g5EvalDirectRoute===view&&view?.scope==='product'&&view.productId!==selectedId)g5EvalDirectRoute=null;
  const savedView=view?.tool==='yandex_direct'&&view!==g5EvalDirectRoute?{...view,tool:'yandex_search'}:view;
  const companyCatalog=g5EvalCatalog();
  const productCatalog=selectedId?g5EvalCatalog(selectedId):[];
  // A disabled or missing tool cannot own controls. Prefer the selected
  // product, then company; never move a pending import into an unrelated tool.
  g5EvalView=[savedView,{scope:'product',productId:selectedId,tool:'yandex_search'},
    {scope:'company',productId:'',tool:'yandex_search'}].filter(Boolean).map(view=>{
    if(view.scope==='company'&&view.productId==='')return {view,catalog:companyCatalog};
    if(view.scope==='product'&&selectedId&&view.productId===selectedId)return {view,catalog:productCatalog};
    return null;
  }).filter(Boolean).find(({view,catalog})=>catalog.some(item=>item.id===view.tool))?.view||
    (productCatalog.some(item=>item.id!=='yandex_direct')?
      {scope:'product',productId:selectedId,tool:productCatalog.find(item=>item.id!=='yandex_direct').id}:
      {scope:'company',productId:'',tool:companyCatalog.find(item=>item.id!=='yandex_direct')?.id||''});
  if(g5EvalView.tool&&g5EvalView.tool!=='yandex_search'){
    const importHistory=g5EvalManagedImports(original,g5EvalView);
    state=structuredClone(original);
    try{
      state.gate5=g5EvalLegacyProjection(state.gate5||gate5BlankState(),g5EvalView);
      g5EvalFilterProjection=structuredClone(state.gate5);
      for(const key of Object.keys(state.gate5.reports||{}))state.gate5.reports[key]=state.gate5.reports[key].filter(r=>!r.evaluation);
      state.gate5.periodSnapshots=state.gate5.periodSnapshots.filter(r=>!r.evaluation);
      state.gate5.links=state.gate5.links.filter(r=>!r.evaluation);
      state.gate5.yandexDirect.imports=structuredClone(importHistory);
      gate5ProductProjectionDepthV230++;
      try{__gate5CompanyProductPrevRenderV230(gate,cards);legacy=els.contentArea.querySelector('.gate5-loop');}
      finally{gate5ProductProjectionDepthV230--;}
    }finally{state=original;g5EvalFilterProjection=null;}
  }
  const products = guruV194Products(state);
  const selected = gate5SelectedProductV230();
  const root = document.createElement('div');
  root.className = 'gate5-loop g5-evaluation';
  root.innerHTML = `
    <div class="guru-company-product-layout-v230">
      <section class="guru-gate-scope-v230" data-gate-scope="company">
        ${gate0SectionHeadingHtml('Компания', 'Общие результаты компании. Расходы без привязки к продукту учитываются только здесь.')}
        ${g5EvalPlatforms('', 'company', companyCatalog)}
      </section>
      <section class="guru-gate-scope-v230" data-gate-scope="product">
        ${gate0SectionHeadingHtml('Продукт/Услуга', 'Фактические данные, привязанные к выбранному продукту.')}
        ${gate5ProductPickerHtmlV230(products, selected)}
        ${selected ? g5EvalPlatforms(selected.id, 'product', productCatalog) : '<p class="guru-gate-scope-empty-v230">Выберите продукт или услугу.</p>'}
      </section>
    </div>`;
  root.dataset.g5EvalProjectId=activeProjectId;
  g5EvalMountLegacy(legacy,root);
  els.contentArea.replaceChildren(root);
  g5EvalRestoreLegacyDisclosures(root);
  g5EvalRestorePlatformDisclosure(root);
  if (g5EvalWebmasterJump === state) {
    g5EvalWebmasterJump = null;
    const panel = root.querySelector('[data-g2wm-monitoring]');
    if (panel) {
      g5EvalActivateInstrument(panel.closest('[data-g5-eval-tool]'));
      requestAnimationFrame(() => {
        if (panel.isConnected && activeGateId === 'gate-5') g3ProductJourneyRevealSource(panel);
      });
    }
  }
};
document.addEventListener('click', event => {
  if (activeGateId !== 'gate-2' || !event.target.closest?.('[data-g2sb-id="company-webmaster"] [data-g2wm-open-monitoring]')) return;
  (state.ui ||= {}).g5EvalToolView = { scope:'company', productId:'', tool:'yandex_organic' };
  g5EvalWebmasterJump = state;
  guruGateViewCache.delete('gate-5');
  guruNavigateToGate('gate-5');
});
function g5EvalDecisionsHtml(productId,tool,directFacts=null){
  const g5=state.gate5;
  const owner=productId||'company',toolOwner=owner+'::'+tool;
  const reviews=Object.entries(g5?.optimizationV1?.reviews||{});
  if(!reviews.length)return '';
  // Resolve unscoped legacy reviews against the original records, including
  // replaced snapshots. Scoped reviews already have a durable owner key.
  const sourceIds=new Set();
  if(reviews.some(([key])=>key===owner)){
    const campaigns=new Map((g5.campaignRegistry||[]).map(row=>[row.id,row]));
    const archived=(g5.yandexDirect?.imports||[]).flatMap(doc=>
      [...(doc.previousData?.snapshots||[]),...(doc.previousData?.links||[])]);
    for(const row of [...(g5.periodSnapshots||[]),...(g5.links||[]),...archived]){
      const campaign=campaigns.get(row.campaignId);
      const sourceTool=row.evaluation?.tool||campaign?.evaluation?.tool||
        (campaign&&g5EvalTool(campaign.platform+' '+campaign.type));
      if(campaign&&sourceTool&&g5EvalToolMatches(sourceTool,tool)&&
        (!productId||gate5CampaignProductIdV230(campaign)===productId))sourceIds.add(row.id);
    }
  }
  return reviews.flatMap(([key,review])=>{
    const direct=directFacts&&(key.startsWith('["company","yandex_direct",')||
      productId&&key.startsWith('['+JSON.stringify(productId)+',"yandex_direct",'));
    if(key!==toolOwner&&key!==owner&&!direct)return [];
    return (review.items||[]).filter(item=>item.decision&&(!direct||!productId||item.action.context?.productId===productId)&&(key!==owner||sourceIds.has(item.action.observation_id))&&
      !(direct&&item.action.operation&&directFacts.has(item.action.observation_id)));
  }).map(item=>`<article><b>${escapeHtml(item.action.what)}</b><p>${escapeHtml(item.decision)} · ${escapeHtml(item.decidedAt||'')}</p>${g5EvalInstructions(item.action)}</article>`).join('');
}
document.addEventListener('input',event=>{const field=event.target?.closest?.('[data-g5-eval-meta]');if(!field||!g5YandexPendingImport?.evaluationV1)return;g5YandexPendingImport.evaluationV1[field.dataset.g5EvalMeta]=field.type==='checkbox'?field.checked:field.value;g5YandexPendingImport.meta={...(g5YandexPendingImport.meta||{}),from:g5YandexPendingImport.evaluationV1.periodStart,to:g5YandexPendingImport.evaluationV1.periodEnd};const duplicate=document.querySelector('[data-g5-eval-duplicates]');if(duplicate)duplicate.textContent=g5EvalDuplicates(g5YandexPendingImport).length;const issues=document.querySelector('[data-g5-eval-issues]');if(issues)issues.innerHTML=g5EvalIssues(g5YandexPendingImport).map(s=>`<li>${escapeHtml(s)}</li>`).join('');});
document.addEventListener('change',event=>{const mapping=event.target?.closest?.('[data-g5-eval-campaign-map]');if(mapping&&g5YandexPendingImport?.evaluationV1){(g5YandexPendingImport.evaluationV1.campaignMappings||={})[mapping.dataset.g5EvalCampaignMap]=mapping.value;const issues=document.querySelector('[data-g5-eval-issues]');if(issues)issues.innerHTML=g5EvalIssues(g5YandexPendingImport).map(s=>`<li>${escapeHtml(s)}</li>`).join('');}const field=event.target?.closest?.('[data-g5-eval-meta]');if(field)field.dispatchEvent(new Event('input',{bubbles:true}));const plan=event.target?.closest?.('[data-g5-eval-plan]');if(plan){const c=state.gate5.campaignRegistry.find(c=>c.id===plan.dataset.g5EvalPlan),source=state.gate4Production?.campaigns?.[plan.value];if(c){const tool=plan.dataset.tool,productId=plan.dataset.g5DirectPlanProduct||'';
  if(productId&&productId!==gate5CampaignProductIdV230(c)){
    if(!tool||source&&((source.product||'')!==productId||source.tool&&source.tool!==tool)||
      !g5DirectProductItems(state,productId).some(item=>item.campaign.id===c.id))return;
    ((c.implementationKeysByProductV1||={})[productId]||={})[tool]=plan.value;
    if(plan.value)g5DirectInitialForecast(plan.value,c,state);
  }else if(!plan.value||(source?.product||'')===gate5CampaignProductIdV230(c)){
    if(tool&&(!source?.tool||source.tool===tool))(c.implementationKeysByTool||={})[tool]=plan.value;
    else if(!tool)c.implementationKey=plan.value;
  }
  flashSaving();renderGate();}}});
document.addEventListener('click',event=>{const ai=event.target?.closest?.('[data-g5-eval-ai]');if(ai){g5EvalAiOpen(ai.dataset.g5EvalAi,ai.dataset.tool||ai.closest('[data-g5-eval-tool]')?.dataset.g5EvalTool||'',ai.hasAttribute('data-g5-direct-ai')?g5DirectEventSelection(ai):null);return;}const source=event.target?.closest?.('[data-g5-eval-source]');if(source){activeGateId=source.dataset.g5EvalSource;activeView='gate';renderGate();}});
/* A profile of the existing assistant: same panel, request transport,
   questions/proposals components and native Gate5 journal. */


function g5DirectIdeas(workspace,productId) {
  const content=productId?workspace.gate4ProductSmmV523?.byProduct?.[productId]?.content:workspace.gate4SmmContentV299;
  return (content?.ideas||[]).filter(idea=>productId?!idea.productId||idea.productId===productId:!idea.productId);
}
function g5DirectMaterialContext(item,row,workspace){
  const campaign=item.campaign,tool=item.doc.evaluation.tool;
  const registryOwner=gate5CampaignProductIdV230(campaign);
  const knownProducts=new Set((workspace.project?.catalogItemsV189||[]).map(product=>product.id));
  const scopedRows=row&&(row.group||row.ad)?item.rows.filter(record=>
    (!row.group||record.groupId===row.group)&&(!row.ad||record.adId===row.ad)):item.rows;
  const attribution=new Set(scopedRows.map(record=>record.product_id||''));
  const sole=attribution.size===1?[...attribution][0]:'';
  const inferred=!item.productId&&!sole&&knownProducts.has(registryOwner)&&
    g5DirectProductItems(workspace,registryOwner,g5DirectAvailable(workspace)).some(report=>
      report.snapshot.id===item.snapshot.id&&!report.sharedCoverage)&&
    scopedRows.length&&scopedRows.every(record=>!record.product_id||record.product_id===registryOwner);
  const productId=item.productId||(knownProducts.has(sole)&&(row?row.productId===sole:registryOwner===sole)?sole:inferred?registryOwner:'');
  const conflictingOwner=Boolean(!item.productId&&registryOwner&&productId&&registryOwner!==productId);
  const key=productId&&campaign.implementationKeysByProductV1?.[productId]?.[tool]||campaign.implementationKeysByTool?.[tool];
  const implementation=key&&workspace.gate4Production?.campaigns?.[key];
  const linked=implementation&&(!implementation.tool||implementation.tool===tool)&&(implementation.product||'')===productId&&!conflictingOwner;
  const structure=g5DirectStructure(workspace,campaign);
  const account=structure?.sourceAccountId||structure?.evaluation?.accountId;
  const reportAd=row?.ad&&account===item.doc.evaluation.accountId
    ?(structure.records||[]).find(record=>String(record.adId)===row.ad&&(!row.group||String(record.groupId)===row.group)):null;
  const uniqueAccount=(workspace.gate5?.campaignRegistry||[]).filter(row=>row.cabinetId===campaign.cabinetId).length===1;
  const localAd=reportAd&&uniqueAccount&&Object.values(workspace.gate5?.yandexDirect?.ads||{}).find(ad=>
    String(ad.campaignId)===campaign.cabinetId&&String(ad.id)===row.ad&&String(ad.groupId)===String(reportAd.groupId));
  const owners=g5DirectIdeas(workspace,productId).filter(idea=>idea.promotionRowId==='paidSearch'&&(/рся/i.test(idea.promotionTopic||'')===(tool==='yandex_rsya')));
  const knownAds=new Set((structure?.records||[]).map(record=>g5EvalText(record.adId)).filter(Boolean));
  const planOwns = linked&&(!row?.ad||reportAd&&knownAds.size===1);
  const explicit=[localAd?.sourceIdeaId,localAd?.ideaId,planOwns&&implementation.sourceIdeaId,
    planOwns&&implementation.activityId,planOwns&&implementation.ideaId].filter(Boolean);
  const directMatches=owners.filter(idea=>row?.ad&&String(idea.externalAdId||idea.advertisingSourceV1?.adId||'')===row.ad&&
    String(idea.externalCampaignId||idea.advertisingSourceV1?.campaignId||'')===campaign.cabinetId&&
    (idea.advertisingSourceV1?.accountId?idea.advertisingSourceV1.accountId===item.doc.evaluation.accountId:uniqueAccount));
  const candidates=owners.filter(idea=>explicit.includes(idea.id)||directMatches.includes(idea));
  const idea=!conflictingOwner&&candidates.length===1?candidates[0]:null;
  const product=(workspace.project?.catalogItemsV189||[]).find(record=>record.id===productId);
  const record=typeof g4MessageRecord==='function'?g4MessageRecord({scope:productId?'product':'company',productId},workspace):null;
  const reference=idea?.messageRefV1;
  const line=reference&&typeof g4MessageByRef==='function'?g4MessageByRef(record,reference,{
    projectId:typeof guruV194ProjectId==='function'?guruV194ProjectId(workspace):workspace.project?.id||'',
    scope:productId?'product':'company',productId}):null;
  const binding=line?.sourceBindingV1;
  const branchKey=typeof normalizeAspectKey==='function'?normalizeAspectKey(productId):productId;
  const localGroup=linked&&productId&&tool==='yandex_rsya'&&row?.group?(workspace.gate4Rsya?.[branchKey]?.groups||[])
    .find(group=>[group.cabinetId,group.externalGroupId].some(id=>id&&String(id)===row.group)):null;
  const jtbdId=binding?.jtbdId||binding?.sources?.problem?.recordId||localGroup?.messageJtbdRecordIdV1||localGroup?.jtbdId||'';
  const fields=(workspace.project?.gate0ScopedValuesV194||[]).filter(record=>record.product_id===productId&&!record.archived_at);
  const jtbd=jtbdId&&fields.find(record=>record.id===jtbdId);
  const offerId=binding?.offerId||binding?.sources?.offer?.recordId||localGroup?.offerId||localGroup?.offer_record_id||
    jtbd?.offer_record_id||jtbd?.offerId||'';
  const offer=offerId&&fields.find(record=>record.id===offerId);
  return {campaignId:campaign.id,externalCampaignId:campaign.cabinetId,tool,productId,productName:product?.name||'',
    groupId:row?.group||'',adId:row?.ad||'',ideaId:idea?.id||'',ideaName:idea?.name||'',
    storyId:jtbdId,story:jtbd?.value||binding?.sources?.problem?.text||'',offerId,offer:offer?.value||binding?.sources?.offer?.text||'',messageRef:reference||'',message:line?.text||idea?.messageTextV1||'',
    material:reportAd?{title:g5EvalText(reportAd.title1),description:g5EvalText(reportAd.adText),landing:g5EvalText(reportAd.landing)}:null};
}

function g5DirectActionKey(action,campaignId) {
  return g5EvalStable([campaignId,action.object_kind,action.object_id,action.operation,
    action.context?.productId||'',action.context?.groupId||'',
    g5EvalText(action.value).toLocaleLowerCase('ru').replace(/\s+/gu,' ')]);
}

function g5DirectAiHistory(workspace,items,productId='') {
  const sources=new Map();
  for(const item of items){
    if(!sources.has(item.campaign.id))sources.set(item.campaign.id,[]);
    sources.get(item.campaign.id).push(item);
  }
  return g5DirectCycles(workspace).filter(row=>row.completedAt&&sources.has(row.campaignId))
    .slice(-12).flatMap(cycle=>cycle.actions.flatMap(item=>{
      if(!item.resultV1||productId&&item.product_id!==productId)return [];
      const campaignReports=sources.get(cycle.campaignId);
      const action=item.evaluationAction,scope=action.context||{};
      const matching=campaignReports.filter(report=>action.object_kind==='campaign'&&!item.product_id||
        report.rows.some(row=>(row.product_id||'')===(item.product_id||'')&&
          (!scope.groupId||row.groupId===scope.groupId)&&(!scope.adId||row.adId===scope.adId))&&
        Object.keys(g5DirectMetricsForObject(report,action)).length>0);
      if(!matching.length)return [];
      return [{campaignId:cycle.campaignId,actionKey:g5DirectActionKey(action,cycle.campaignId),
        change:item.changeType,metric:item.measurementV1.metric,before:item.resultV1.before,after:item.resultV1.after,
        result:item.resultV1.result,period:[item.resultV1.start,item.resultV1.end],
        sameConditions:matching.some(report=>report.doc.directReportV1.kind===item.measurementV1.reportKind&&
          g5DirectComparisonKey(report.doc.evaluation)===item.measurementV1.comparisonKey)}];
    })).slice(-24);
}

function g5DirectAiContext(workspace,selection) {
  const productId=selection.productId||'';
  const context=g5EvalContext(workspace,productId);
  delete context.observations;
  const available=g5DirectProductItems(workspace,productId), items=g5DirectReadout(available,selection).items;
  const facts=['spend','impressions','clicks','conversions','directRevenue'];
  const catalog=workspace.project?.catalogItemsV189||[];
  const linkedPlans=new Map(), relevantProducts=new Set(productId?[productId]:[]);
  function source(item) {
    const {snapshot,doc,campaign}=item,c=doc.evaluation;
    const origin=g5DirectOrigin(item,workspace);
    if(origin.plan)linkedPlans.set(g5EvalStable([origin.plan.key,origin.plan.source.planApprovedAt]),
      [origin.plan.key,origin.plan.source]);
    if(origin.productId)relevantProducts.add(origin.productId);
    for(const id of item.rows.map(row=>row.product_id).filter(Boolean))relevantProducts.add(id);
    const structure=g5DirectStructure(workspace,campaign);
    const account=structure?.sourceAccountId||structure?.evaluation?.accountId;
    const groups=new Set(item.rows.filter(row=>row.groupId&&row.adId).map(row=>g5EvalStable([row.groupId,row.adId])));
    const latest=account!==c.accountId?null:productId&&item.sharedCoverage?
      {...structure,records:(structure?.records||[]).filter(row=>groups.has(g5EvalStable([String(row.groupId),String(row.adId)])))}:structure;
    const prior=available.filter(previous=>previous.campaign.id===campaign.id&&previous.snapshot.periodEnd<snapshot.periodStart&&
      previous.doc.directReportV1.kind===doc.directReportV1.kind&&g5DirectComparable(c)&&c.coverage&&
      g5DirectComparisonKey(previous.doc.evaluation)===g5DirectComparisonKey(c)&&
      g5EvalStable(previous.doc.directReportV1.dimensions.map(g5EvalHeader).sort())===g5EvalStable(doc.directReportV1.dimensions.map(g5EvalHeader).sort())&&
      Date.parse(previous.snapshot.periodEnd)-Date.parse(previous.snapshot.periodStart)===Date.parse(snapshot.periodEnd)-Date.parse(snapshot.periodStart))
      .sort((a,b)=>b.snapshot.periodEnd.localeCompare(a.snapshot.periodEnd));
    const measuredPrior=prior[0]&&prior[0].snapshot.periodEnd!==prior[1]?.snapshot.periodEnd?prior[0]:null;
    const seen=new Map();
    const directRows=item.rows.slice().sort((a,b)=>(b.spend??-1)-(a.spend??-1)).slice(0,160).map(row=>{
      const evidence={
        sourceRow:row.sourceRow,group:row.groupId,ad:row.adId,query:g5DirectQuery(row.query),productId:row.product_id||'',
        keyword:g5DirectDimensionValue(row,['ключевая фраза','фраза','keyword']),
        site:g5DirectDimensionValue(row,['название площадки','площадка','placement']),
        audience:g5DirectDimensionValue(row,['сегмент аудитории','сегмент','категория таргетинга','тип таргетинга','условие показа']),
        condition:row.conditionName,metrics:Object.fromEntries(facts.map(key=>[key,row[key]??null])),
      };
      const key=g5EvalStable([evidence.productId,evidence.group,evidence.ad]);
      if(!seen.has(key))seen.set(key,g5DirectMaterialContext(item,evidence,workspace));
      const binding=seen.get(key);
      const objective=binding.productId?g5DirectGoalSnapshot(g5DirectBusinessGoal(workspace,binding.productId)):origin.goal;
      const objectKind=c.tool==='yandex_rsya'?'site':'keyword';
      const name=evidence[objectKind];
      const repeat=measuredPrior&&name?g5DirectMetricsForObject(measuredPrior,{
        object_kind:objectKind,object_id:name,context:binding}):null;
      const costLimit=c.currency==='RUB'&&c.conversionKind==='lead'&&objective?.metric==='leads'?objective.allowedCost:null;
      return {...evidence,context:binding,costLimit,repeat};
    });
    const currentKeywords=[...new Set((latest?.records||[]).map(row=>g5EvalText(row.phrase)).filter(Boolean))];
    const cabinetUnique=(workspace.gate5?.campaignRegistry||[]).filter(row=>row.cabinetId===campaign.cabinetId).length===1;
    const negatives=[latest&&cabinetUnique&&!(productId&&item.sharedCoverage)?campaign.campaignNegatives:'',...(latest?.records||[]).map(row=>row.groupNegatives)]
      .flatMap(value=>g5EvalText(value).split(/[,;\n]+/)).map(value=>value.trim()).filter(Boolean);
    const targetKeywords=(latest?.records||[]).filter(row=>row.phrase&&/^(?:актив|показывается|on)/iu.test(row.phraseStatus))
      .map(row=>g5EvalText(row.phrase));
    const direct={campaignId:campaign.cabinetId,tool:c.tool,metadataVerified:g5DirectComparable(c)&&!!c.coverage,
      structureVerified:Boolean(latest&&cabinetUnique&&!(productId&&item.sharedCoverage)),facts:item.facts,rows:directRows,currentKeywords,targetKeywords,negatives,
      references:origin.references, productSlice:Boolean(productId), context:g5DirectMaterialContext(item,null,workspace)};
    return {id:snapshot.id,direct,
      text:JSON.stringify({file:doc.fileName,kind:doc.directReportV1.kind,metrics:item.facts,delta:item.delta,
        settings:{accountId:c.accountId,currency:c.currency,timeZone:c.timeZone,goal:c.conversionDefinition,vat:c.vatMode,
          attribution:c.attributionModel,coverage:c.coverage},period:[snapshot.periodStart,snapshot.periodEnd],goal:origin.goal,
        plan:origin.plan?.source||null,forecast:origin.forecast||null,totalRows:item.rows.length,sampledRows:directRows.length,
        ads:(latest?.records||[]).slice(0,50).map(row=>[row.adId,row.title1,row.title2,row.adText,row.landing]),
        ...direct})};
  }
  const sources=items.map(source);
  const campaigns=[...linkedPlans.values()];
  const owned=id=>!id||!relevantProducts.size||relevantProducts.has(id);
  const categories=new Set(catalog.filter(product=>relevantProducts.has(product.id)).flatMap(product=>
    typeof megaPlatformProductCategoryIds==='function'?megaPlatformProductCategoryIds(product,workspace):[product.categoryId]).filter(Boolean));
  const ownedCategory=id=>!id||!relevantProducts.size||categories.has(id);
  const selectedCatalog=catalog.filter(row=>owned(row.id)).map(row=>({id:row.id,name:row.name,description:row.description}));
  const recent=g5DirectAiHistory(workspace,items,productId);
  return {projectId:context.projectId,directAnalysis:true,...(productId?{productId}:{}),catalog:selectedCatalog,campaigns,sources,
    optimizationHistory:{recent,rule:'Учитывай измеренные результаты прошлых циклов. При тех же условиях предложи новую гипотезу вместо повторения действия, не достигшего критерия.'},
    companyGoals:productId?[]:context.companyGoals,goals:context.goals.filter(row=>owned(row.product_id||row.productId)),
    strategy:context.strategy.filter(row=>owned(row.product_id)&&ownedCategory(row.category_id)),gate1:context.gate1.flatMap(row=>{
      if(!ownedCategory(row.category_id||row.categoryId))return [];
      if(!row.items)return [row];
      const items=Object.fromEntries(Object.entries(row.items).filter(([id])=>owned(id)));
      return Object.keys(items).length?[{...row,items}]:[];
    }),unitEconomics:context.unitEconomics.filter(row=>owned(row.product_id)),readiness:context.readiness};
}
function g5DirectActionContext(action,source) {
  const row=action.source_row&&source.direct.rows.find(row=>String(row.sourceRow)===String(action.source_row));
  if(action.source_row&&!row)return null;
  const metrics=row?.metrics||source.direct.facts;
  if(action.campaign_id!==source.direct.campaignId||!Object.hasOwn(metrics,action.metric)||
    !Number.isFinite(metrics[action.metric])||String(metrics[action.metric])!==action.observed)return null;
  if(action.object_kind==='campaign'?action.object_id!==source.direct.campaignId:row?.[action.object_kind]!==action.object_id)return null;
  const ref=!row&&source.direct.references[action.reference_id];
  return {...action,context:action.object_kind==='campaign'?source.direct.context:row?.context||source.direct.context,
    reference:ref?.metric===action.metric?ref:null};
}

function g5DirectScopedActionSafe(workspace,source,action){
  if(['collect','watch_keyword','watch_site','keep_keyword','keep_site'].includes(action.operation))return true;
  if(action.object_kind==='campaign')return action.operation==='test';
  const matches={
    ad:row=>row.adId,group:row=>row.groupId,query:row=>g5DirectQuery(row.query),
    keyword:row=>g5DirectDimensionValue(row,['ключевая фраза','фраза','keyword']),
    site:row=>g5DirectDimensionValue(row,['название площадки','площадка','placement']),
    audience:row=>g5DirectDimensionValue(row,['сегмент аудитории','сегмент','категория таргетинга','тип таргетинга','условие показа']),
  };
  if(!Object.hasOwn(matches,action.object_kind))return false;
  const evidence=g5DirectAvailable(workspace).filter(item=>item.campaign.id===source.campaign.id)
    .flatMap(item=>item.rows);
  const archives=(workspace.gate5?.yandexDirect?.imports||[]).flatMap(doc=>
    Object.values(doc.previousData?.reports||{}).flat().filter(row=>row.campaignInternalId===source.campaign.id));
  const related=[...evidence,...archives].filter(row=>matches[action.object_kind](row)===action.object_id&&
    (!action.context?.groupId||row.groupId===action.context.groupId));
  return !!related?.length&&related.every(row=>row.product_id===source.productId&&
    (!row.productId||row.productId===source.productId));
}
function g5DirectSaveDecision(s,review,keys,decision) {
  const items=review.items.filter(item=>keys.includes(item.id)&&!item.decision);
  if(!items.length)return;
  const reports=g5DirectAvailable(state),productId=s.directSelection?.productId||'';
  const viewReports=g5DirectProductItems(state,productId,reports),pending=[],byItem=new Map(),cycles=new Map(),newCycles=new Map();
  const owners=g5DirectCampaignOwners(state,reports);
  const registry=new Map((state.gate5?.campaignRegistry||[]).map(campaign=>[campaign.id,gate5CampaignProductIdV230(campaign)]));
  const actionKey=(action,campaignId)=>{
    const owner=registry.get(campaignId);
    const inherited=owner&&owners.get(campaignId)?.size===1&&owners.get(campaignId).has(owner);
    return g5DirectActionKey(inherited&&!action.context?.productId?
      {...action,context:{...action.context,productId:owner}}:action,campaignId);
  };
  const exact=action=>g5EvalStable([action.observation_id,action.campaign_id,
    actionKey(action,action.context?.campaignId)]);
  const existing=new Map((state.gate5?.iterations||[]).filter(row=>row.recommendationId&&row.evaluationAction)
    .map(row=>[exact(row.evaluationAction),row.id]));
  for(const item of items){
    if(decision!=='accepted')continue;
    const action=item.action,signature=exact(action);
    if(existing.has(signature)){byItem.set(item.id,existing.get(signature));continue;}
    const source=viewReports.find(report=>report.snapshot.id===action.observation_id);
    if(!source){
      s.error='Фактический источник рекомендации изменился. Обновите анализ.';guruAiRender();return;
    }
    const campaignId=source.campaign.id;
    const owner=action.context?.productId||'';
    const separateOwner=productId&&source.sharedCoverage?productId:'';
    if(productId&&owner!==productId){s.error='Рекомендация не относится к выбранному продукту.';guruAiRender();return;}
    if(separateOwner&&!g5DirectScopedActionSafe(state,source,action)){
      s.error='Объект относится к общей области кампании. Проверяйте изменение на уровне «Компания».';guruAiRender();return;
    }
    const allCycles=g5DirectCycles(state,campaignId);
    const previous=allCycles.filter(cycle=>(cycle.productId||'')===separateOwner);
    const runKey=g5EvalStable([campaignId,separateOwner]);
    const key=actionKey(action,campaignId);
    const repeat=[...allCycles.filter(cycle=>!cycle.completedAt).flatMap(cycle=>cycle.actions),...pending.filter(row=>row.campaignId===campaignId)]
      .find(row=>row.evaluationAction&&actionKey(row.evaluationAction,campaignId)===key);
    if(repeat){byItem.set(item.id,repeat.id);continue;}
    const active=cycles.get(runKey)||previous.findLast(cycle=>!cycle.completedAt);
    const last=previous.at(-1);
    if(active?.actions?.some(row=>row.changedAt)){
      s.error='Применение в текущем цикле уже началось. Завершите контроль перед согласованием нового изменения.';guruAiRender();return;
    }
    if(!active&&last?.completedAt&&source.snapshot.periodStart<=last.latestBaselineDate){
      s.error='Для следующего цикла нужен отчёт за период после исходной точки и изменений предыдущего цикла.';
      guruAiRender();return;
    }
    const meta=source.doc.evaluation;
    const metrics=g5DirectMetricsForObject(source,action),value=metrics[action.metric];
    const origin=g5DirectOrigin(source,state);
    const id=makeId('g5-iteration'),at=new Date().toISOString();
    const cycleId=active?.id||id;
    if(!active)newCycles.set(runKey,{campaignId,record:{id:cycleId,number:(last?.number||0)+1,startedAt:at,
      latestBaselineDate:'',...(separateOwner?{productId:separateOwner}:{})}});
    cycles.set(runKey,active||{id:cycleId,actions:[]});
    byItem.set(item.id,id);existing.set(signature,id);
    const bounds=origin.plan?.source;
    const days=value=>Number.isSafeInteger(value)&&value>=0?value:null;
    pending.push({id,cycleId,recommendationId:item.id,createdAt:at,
      campaignId:source.campaign.id,product_id:action.context?.productId||'',
      level:({group:'Группа',ad:'Объявление',query:'Запрос',keyword:'Ключевая фраза',site:'Площадка',audience:'Аудитория'})[action.object_kind]||'Кампания',
      changeType:action.what,hypothesis:action.why,status:'Запланировано',evaluationAction:structuredClone(action),
      analysisAt:review.at,sourceSnapshotId:source.snapshot.id,
      ...(Number.isFinite(value)?{measurementV1:{reportKind:source.doc.directReportV1.kind,coverage:meta.coverage||'',
        comparisonKey:g5DirectComparisonKey(meta),dimensions:g5EvalStable(source.doc.directReportV1.dimensions.map(g5EvalHeader).sort()),
        periodStart:source.snapshot.periodStart,periodEnd:source.snapshot.periodEnd,metric:action.metric,value,
        direction:action.success_direction||'observe',source:source.doc.fileName,importId:source.doc.id,
        ...(productId?{productSliceId:productId}:{}),
        conditions:g5DirectControlConditions(meta),beforeMetrics:g5DirectControlMetrics(metrics),
        scope:{campaignId,productId:action.context?.productId||'',objectKind:action.object_kind,objectId:action.object_id,
          groupId:action.context?.groupId||''},
        goal:origin.baselineGoal||null,planRevision:bounds?.planApprovedAt||'',planBudget:bounds?.budget??null,
        structureRevision:g5DirectStructure(state,source.campaign)?.id||'',
        control:{learningDays:days(bounds?.learningDays),conversionLagDays:days(bounds?.conversionLagDays)}}}:{})});
  }
  if(pending.length){
    for(const {campaignId,record} of newCycles.values()){
      const campaign=state.gate5.campaignRegistry.find(row=>row.id===campaignId);
      (campaign.directOptimizationCyclesV1||=[]).push(record);
    }
    (state.gate5.iterations||=[]).push(...pending);
    for(const cycle of g5DirectCycles(state).filter(row=>pending.some(item=>item.cycleId===row.id)&&!row.completedAt)){
      cycle.record.latestBaselineDate=[cycle.record.latestBaselineDate,
        ...pending.filter(row=>row.cycleId===cycle.id).map(row=>row.measurementV1?.periodEnd||'')].sort().at(-1);
      g5DirectSyncControl(cycle,reports);
    }
  }
  items.forEach(item=>{
    item.decision=decision;item.decidedAt=new Date().toISOString();
    if(byItem.has(item.id))item.iterationId=byItem.get(item.id);
  });
  flashSaving();
  if(pending.length)renderGate();
  guruAiRender();
}
function g5EvalAiContext(s) {
  return s.directSelection?g5DirectAiContext(state,s.directSelection):g5EvalToolContext(state,s.scope==='product'?s.productId:'',s.tool||'');
}
function g5EvalAiStore(create=false){const g5=state.gate5;if(!g5)return null;if(create)g5.optimizationV1||={reviews:{}};return g5.optimizationV1||null;}
function g5EvalAiOwner(s){if(s.directSelection)return g5EvalStable([s.directSelection.productId||'company','yandex_direct',s.directSelection]);return (s.scope==='company'?'company':s.productId)+(s.tool?'::'+s.tool:'');}
function g5EvalAiReview(s,create=false){const store=g5EvalAiStore(create);if(!store)return null;const key=g5EvalAiOwner(s);if(create)store.reviews[key]||={items:[],questions:[],answers:[],history:[]};return store.reviews[key]||null;}
function g5EvalAiSignature(s){return g5EvalStable(g5EvalAiContext(s));}
const g5EvalPreviousPanelClose=guruAiPanelClose;
guruAiPanelClose=function(){if(guruAiPanelState?.domain==='evaluation')guruAiPanelState=null;return g5EvalPreviousPanelClose.apply(this,arguments);};
function g5EvalAiOpen(scope,tool='',directSelection=null){const product=gate5SelectedProductV230();if(scope==='product'&&!product)return;guruAiPanelState={domain:'evaluation',workspace:state,scope,tool,directSelection,productId:scope==='product'?product.id:'',productName:scope==='product'?product.name:'Компания',busy:'',error:'',message:'',answers:{},pendingAnswers:{},improveEdits:{},undo:[]};const draft=g5EvalAiReview(guruAiPanelState)?.draft;if(draft)Object.assign(guruAiPanelState,{pendingAnswers:{...draft.pendingAnswers},improveEdits:{...draft.improveEdits}});guruAiRender();}
const g5EvalPreviousAiStatus=guruAiStatus;
guruAiStatus=function(s,fields){if(s.domain!=='evaluation')return g5EvalPreviousAiStatus.apply(this,arguments);const review=g5EvalAiReview(s),stale=!!review?.fingerprint&&review.fingerprint!==g5EvalAiSignature(s);const items=stale?[]:(review?.items||[]).filter(i=>!i.decision).map(i=>({...i,key:i.id,current:'',name:i.action.what,block:i.action.observation_id,value:i.action.what,why:'Гипотеза ИИ: '+i.action.why}));return{review,stale,items,pending:!stale&&review?.questions?.length?{questions:review.questions}:null,next:s.busy?'busy':stale?'stale':s.error?'retry':review?.questions?.length?'continue':items.length?'accept':'improve',facts:review?.answers?.length||0,accepted:(review?.items||[]).filter(i=>i.decision==='accepted').length,changes:[],empty:0,keep:0,analyzed:!!review};};
const g5EvalPreviousAiRender=guruAiRender;
guruAiRender=function(){const s=guruAiPanelState;if(s?.domain!=='evaluation')return g5EvalPreviousAiRender.apply(this,arguments);if(s.workspace!==state||activeGateId!=='gate-5'||s.scope==='product'&&gate5SelectedProductV230()?.id!==s.productId){guruAiPanelClose();return;}const status=guruAiStatus(s,[]),panel=guruAiPanelElement(),fields=new Map(status.items.map(i=>[i.id,{id:i.id,name:i.name,value:''}]));panel.setAttribute('aria-label','ИИ · Анализ и оптимизация');panel.innerHTML=`<header class="guru-gpt-card-head"><div><strong>ИИ · Анализ и оптимизация</strong><span>${escapeHtml(s.productName+(s.tool?' · '+G5_EVAL_TOOLS[s.tool][1]:''))}</span></div><button type="button" class="btn secondary" data-guru-ai-close>Закрыть</button></header><section class="guru-ai-status"><p>${s.busy?escapeHtml(s.busy):status.stale?'Исходные отчёты или план изменились. Выполните анализ заново.':'Факты и расчёты берутся из GURU. Выводы ИИ — гипотезы; внешние кампании не изменяются.'}</p></section>${s.error?`<p role="alert">Ошибка: ${escapeHtml(s.error)}</p>`:''}${status.review?.summary?`<p>${escapeHtml(status.review.summary)}</p>`:''}${s.directSelection&&status.review?.rejectedActions?`<p>Проверку источников или правил рекомендаций не прошли ${status.review.rejectedActions} предложений.</p>`:''}${(status.review?.findings||[]).map(f=>`<p><b>Гипотеза ИИ:</b> ${escapeHtml(f.text)}</p>`).join('')}${status.pending?guruAiPendingHtml(s,status,fields):''}${status.next!=='continue'?`<button type="button" class="primary-btn" data-guru-ai-primary="improve"${s.busy?' disabled':''}>${s.error?'Повторить запрос':status.stale?'Обновить анализ':'Проанализировать результаты'}</button>`:''}${status.items.length?guruAiProposalsHtml(s,status,fields):''}${status.items.map(i=>`${s.directSelection?g5DirectRecommendationHtml(i.action):g5EvalInstructions(i.action)}<button type="button" data-g5-eval-defer="${escapeAttr(i.id)}">Отложить рекомендацию</button>`).join('')}<details><summary>Подтверждённые факты и расчёты</summary><pre>${escapeHtml(JSON.stringify(s.directSelection?(g5DirectAiContext(state,s.directSelection).sources.map(source=>({id:source.id,...source.direct}))):g5EvalAiContext(s).observations,null,2))}</pre></details>`;};
async function g5EvalAiExchange(s){if(s.busy)return;const context=g5EvalAiContext(s);if(!(context.sources||context.observations).length){s.error='Сначала импортируйте подтверждённые факты с периодом.';guruAiRender();return;}const fingerprint=g5EvalAiSignature(s);const sources=context.sources||context.observations.map(o=>({id:o.snapshot.id,text:JSON.stringify({campaignId:o.campaign.id,externalId:o.campaign.cabinetId,period:[o.periodStart,o.periodEnd],currency:o.currency,timeZone:o.timeZone,definition:o.definition,facts:o.metrics,calculations:o.finance,plan:o.plan,forecast:o.forecast,tool:o.tool,sourceRows:o.sourceRows,structure:context.structure})}));const review=g5EvalAiReview(s,true);
  const answerCount=review.answers?.length||0;
  if(s.directSelection&&review.fingerprint===fingerprint&&(review.analyzedAnswers??0)===answerCount){
    guruAiRender();return;
  }
  s.busy='Анализ фактов, отклонений и причин';s.error='';guruAiRender();try{const answer=await guruAiRequest({mode:'gate0_improve',domain:'gate4_optimization',phase:'analyze',project:{...context,sources,answers:review.answers||[],documents:G5_EVAL_DOCS}});if(s.workspace!==state||s!==guruAiPanelState||fingerprint!==g5EvalAiSignature(s))throw Error('Источники изменились во время анализа. Результат не записан.');if(answer.evaluation_profile!==1||s.directSelection&&answer.direct_profile!==1)throw Error('Сервер не подтвердил профиль оценки. Повторите после обновления.');if(!(answer.actions?.length||answer.questions?.length||answer.findings?.length))throw Error('ИИ вернул пустой результат. Повторите запрос.');const known=new Map(sources.map(x=>[x.id,x.text]));let actions=(answer.actions||[]).filter(a=>known.has(a.observation_id)&&a.evidence_quote&&known.get(a.observation_id).includes(a.evidence_quote));if(s.directSelection)actions=actions.map(a=>g5DirectActionContext(a,sources.find(o=>o.id===a.observation_id))).filter(Boolean);if(answer.actions?.length&&!actions.length)throw Error('Рекомендации не подтверждены источниками отчёта. Повторите запрос.');
  if(s.directSelection){
    const ineffective=new Set(context.optimizationHistory.recent.filter(row=>row.result===false&&row.sameConditions).map(row=>row.actionKey));
    actions=actions.filter(action=>!ineffective.has(g5DirectActionKey(action,action.context?.campaignId)));
  }review.history.push({at:new Date().toISOString(),fingerprint:review.fingerprint,summary:review.summary,items:structuredClone(review.items||[])});Object.assign(review,{fingerprint,analyzedAnswers:answerCount,rejectedActions:answer.rejected_actions||0,summary:answer.summary||'',findings:answer.findings||[],questions:answer.questions||[],items:actions.map(a=>({id:makeId('g5-ai-action'),action:{...a,documentKey:g5EvalDocKey(sources.find(o=>o.id===a.observation_id)?.direct?.tool||context.observations?.find(o=>o.snapshot.id===a.observation_id)?.tool||'other')}})),at:new Date().toISOString()});flashSaving();}catch(error){s.error=error.message;}finally{s.busy='';if(s===guruAiPanelState)guruAiRender();}}
const g5EvalPreviousAiRun=guruAiRunImprove;
guruAiRunImprove=function(){return guruAiPanelState?.domain==='evaluation'?g5EvalAiExchange(guruAiPanelState):g5EvalPreviousAiRun.apply(this,arguments);};
const g5EvalPreviousAiContinue=guruAiContinue;
guruAiContinue=function(){const s=guruAiPanelState;if(s?.domain!=='evaluation')return g5EvalPreviousAiContinue.apply(this,arguments);const review=g5EvalAiReview(s,true);for(const [index,q]of review.questions.entries())review.answers.push({question:q.question,answer:g5EvalText(s.pendingAnswers[index])||'Неизвестно',at:new Date().toISOString()});review.questions=[];s.pendingAnswers={};flashSaving();return g5EvalAiExchange(s);};
function g5EvalAiDecide(keys,decision){const s=guruAiPanelState,review=g5EvalAiReview(s);if(!review||review.fingerprint!==g5EvalAiSignature(s)){s.error='Источники изменились: рекомендацию нужно проверить заново.';guruAiRender();return;}if(s.directSelection)return g5DirectSaveDecision(s,review,keys,decision);for(const item of review.items.filter(i=>keys.includes(i.id)&&!i.decision)){item.decision=decision;item.decidedAt=new Date().toISOString();if(!s.directSelection&&s.improveEdits[item.id])item.action.what=s.improveEdits[item.id];if(decision==='accepted'){const o=s.directSelection?g5DirectAvailable(state).find(o=>o.snapshot.id===item.action.observation_id):g5EvalAiContext(s).observations.find(o=>o.snapshot.id===item.action.observation_id);if(!o)continue;(state.gate5.iterations||=[]).push({id:makeId('g5-iteration'),createdAt:item.decidedAt,campaignId:o.campaign.id,product_id:o.productId||'',level:({group:'Группа',ad:'Объявление',query:'Запрос',keyword:'Ключевая фраза',site:'Площадка'})[item.action.object_kind]||'Кампания',changeType:item.action.what,hypothesis:item.action.why,status:'Запланировано',evaluationAction:structuredClone(item.action),analysisAt:review.at,sourceSnapshotId:o.snapshot.id});}}flashSaving();guruAiRender();}
const g5EvalPreviousAiAccept=guruAiImprovementAccept;
guruAiImprovementAccept=function(keys){return guruAiPanelState?.domain==='evaluation'?g5EvalAiDecide(keys,'accepted'):g5EvalPreviousAiAccept.apply(this,arguments);};
const g5EvalPreviousAiReject=guruAiImprovementReject;
guruAiImprovementReject=function(key){return guruAiPanelState?.domain==='evaluation'?g5EvalAiDecide([key],'rejected'):g5EvalPreviousAiReject.apply(this,arguments);};
const g5EvalPreviousAiCancel=guruAiCancelPending;
guruAiCancelPending=function(){if(guruAiPanelState?.domain!=='evaluation')return g5EvalPreviousAiCancel.apply(this,arguments);const review=g5EvalAiReview(guruAiPanelState);if(review){review.questions=[];review.cancelledAt=new Date().toISOString();flashSaving();}guruAiRender();};
const g5EvalPreviousEnsureAiButton=guruGptFillEnsureButton;
guruGptFillEnsureButton=function(){if(guruAiPanelState?.domain==='evaluation'&&activeGateId==='gate-5'){guruAiRender();return;}return g5EvalPreviousEnsureAiButton.apply(this,arguments);};
document.addEventListener('click',event=>{const defer=event.target?.closest?.('[data-g5-eval-defer]');if(defer&&guruAiPanelState?.domain==='evaluation')g5EvalAiDecide([defer.dataset.g5EvalDefer],'deferred');});

// Delegate source navigation to native reveal helpers, without looking for a Gate0 text field.
document.addEventListener('click',event=>{const button=event.target?.closest?.('#guruAiPanel [data-guru-ai-improve-open]');if(button&&guruAiPanelState?.domain==='evaluation'){event.preventDefault();event.stopImmediatePropagation();const item=g5EvalAiReview(guruAiPanelState)?.items?.find(i=>i.id===button.dataset.guruAiImproveOpen);const target=item&&document.querySelector('[data-g5-eval-observation="'+CSS.escape(item.action.observation_id)+'"]');if(target)g3ProductJourneyRevealSource(target);}},true);
document.addEventListener('input',event=>{const s=guruAiPanelState;if(s?.domain!=='evaluation'||!event.target?.closest?.('#guruAiPanel'))return;g5EvalAiReview(s,true).draft={pendingAnswers:{...s.pendingAnswers},improveEdits:{...s.improveEdits}};flashSaving();});

function g5EvalSetDisclosure(node,open){
  node.open=open;
  guruSetDisclosurePreferenceV512(guruDisclosureKeyV512(node),open,{save:false});
}
function g5EvalActivateInstrument(instrument){
  const {g5EvalTool:tool,scope,productId}=instrument.dataset;
  if(guruAiPanelState?.domain==='evaluation')guruAiPanelClose();
  // Update both the live node and the shared disclosure preference before
  // renderGate captures the old DOM and reapplies the stored state.
  for(const previous of els.contentArea.querySelectorAll('.g5-eval-instrument[open]'))
    if(previous!==instrument)g5EvalSetDisclosure(previous,false);
  for(let node=instrument;node&&node!==els.contentArea;node=node.parentElement)
    if(node.matches('details'))g5EvalSetDisclosure(node,true);
  (state.ui||={}).g5EvalToolView={tool,scope,productId};
  guruScheduleUiPreferenceSave();
}
document.addEventListener('click',event=>{
  const summary=event.target?.closest?.('.g5-eval-instrument > summary[data-g5-eval-select]');
  const entry=event.target?.closest?.('[data-g5-eval-import]');
  const instrument=(summary||entry)?.closest('.g5-eval-instrument');
  if(!instrument)return;
  event.preventDefault();
  if(summary&&instrument.open&&instrument.querySelector(':scope > [data-g5-eval-function], :scope > [data-g5-search-workspace]')){
    g5EvalSetDisclosure(instrument,false);
    guruScheduleUiPreferenceSave();
    return;
  }
  g5EvalActivateInstrument(instrument);
  if(entry){
    g5EvalEntry=g5EvalExportContext(entry.dataset.g5EvalImport,entry.dataset.scope,entry.dataset.productId);
    g5YandexPendingImport=null;
  }
  renderGate();
  if(entry){document.querySelector('[data-g5-yandex-file]')?.click();return;}
  const selected=[...els.contentArea.querySelectorAll('[data-g5-eval-select]')].find(node=>
    node.dataset.g5EvalSelect===summary.dataset.g5EvalSelect&&node.dataset.scope===summary.dataset.scope&&
    node.dataset.productId===summary.dataset.productId);
  selected?.focus({preventScroll:true});
},true);

document.addEventListener('change',event=>{
  const field=event.target;
  if(field.matches('[data-g5-direct-files]')){
    const files=[...field.files];if(!files.length)return;
    void g5DirectLoad(files,state,g5DirectEventSelection(field));field.value='';return;
  }
  if(field.matches('[data-g5-direct-filter]')){
    const current=g5DirectEventSelection(field);
    const next={...current,[field.dataset.g5DirectFilter]:field.value};
    if(next.from&&next.to&&next.from>next.to){field.value=current[field.dataset.g5DirectFilter]||'';return;}
    g5DirectSetSelection(next);
    if(guruAiPanelState?.directSelection)guruAiPanelClose();
    g5DirectDraft=null;g5DirectFileRequest++;
    flashSaving();renderGate();return;
  }
  if(field.matches('[data-g5-direct-link]')){
    const value=field.value.trim(),url=g5DirectReportUrl(value);
    if(value&&!url){field.setCustomValidity('Введите HTTPS-ссылку на отчёт в direct.yandex.ru.');field.reportValidity();return;}
    field.setCustomValidity('');
    const g5=state.gate5 ||= gate5BlankState();
    const id=g5DirectEventSelection(field).campaignId;
    const account=g5.campaignRegistry.find(c=>c.id===id)?.evaluation?.accountId||'';
    const sources=g5.yandexDirect.reportLinksV1 ||= {};
    const links={...(Object.hasOwn(sources,account)?sources[account]:{}),[field.dataset.g5DirectLink]:url};
    g5.yandexDirect.reportLinksV1={...sources,[account]:links};
    flashSaving();renderGate();
  }
});
document.addEventListener('input',event=>{if(event.target?.matches?.('[data-g5-direct-link],[data-g5-direct-applied-at],[data-g5-direct-learning-until]'))event.target.setCustomValidity('');});
document.addEventListener('click',event=>{
  const destination=event.target?.closest?.('[data-g5-direct-target],[data-g5-direct-fact-link]');
  if(destination){
    const target=destination.dataset.g5DirectTarget;
    const productId=g5DirectEventSelection(destination).productId;
    if(target==='gate-1'||target==='gate-2')guruNavigateToGate(target);
    requestAnimationFrame(()=>{
      const selector=destination.dataset.g5DirectFactLink?
        '[data-g5-eval-observation="'+CSS.escape(destination.dataset.g5DirectFactLink)+'"]':
        target==='gate-2'?(productId?'[data-g2sb-id="product-yandex-metrika"]':'#g2-metrika-company-goals'):
        target==='reports'?'[data-g5-direct-section="reports"]':productId?
        '[data-gate-scope="product"]':'[data-gate-scope="company"] [data-company-matches-list]';
      const node=els.contentArea.querySelector(selector);
      if(node)g3ProductJourneyRevealSource(node);
    });
    return;
  }
  const control=event.target?.closest?.('[data-g5-direct-complete],[data-g5-direct-calendar],[data-g5-direct-next],[data-g5-direct-cycle-source]');
  if(control){
    const productId= g5DirectEventSelection(control).productId||'';
    if(control.dataset.g5DirectComplete)g5DirectCloseCycle(control.dataset.g5DirectComplete,'',productId);
    else if(control.dataset.g5DirectCalendar){
      const task=state.gate7Journal?.tasks?.find(row=>row.id===control.dataset.g5DirectCalendar&&row.directControlV1);
      if(task?.date){
        const cycle=g5DirectCycles(state,task.campaign_id).find(row=>row.id===task.directControlV1.cycleId);
        g6CalendarOpenEvent(g5DirectCalendarEvent(task.id),task.date,cycle?g5DirectControlOwner(cycle):'');
      }
    }else if(control.dataset.g5DirectCycleSource)g5DirectRevealCycle(control.dataset.g5DirectCycleSource,control.dataset.g5DirectProduct||'');
    else{
      const cycle=g5DirectCycles(state).find(row=>row.id===control.dataset.g5DirectNext&&row.completedAt&&g5DirectCanUseCycle(row,productId));
      if(!cycle)return;
      g5DirectSetSelection({productId,campaignId:cycle.campaignId,from:'',to:''});
      flashSaving();renderGate();
      const analysis=document.querySelector('[data-g5-direct-section="analysis"]');
      analysis?.scrollIntoView({block:'start'});analysis?.querySelector('button')?.focus({preventScroll:true});
    }
    return;
  }
  const done=event.target?.closest?.('[data-g5-direct-done]');
  if(done){
    const item=state.gate5?.iterations?.find(row=>row.id===done.dataset.g5DirectDone);
    if(item?.status==='Запланировано'&&item.evaluationAction?.operation){
      const cycle=g5DirectCycles(state,item.campaignId).find(row=>row.id===item.cycleId);
      if(cycle?.completedAt||cycle&&!g5DirectCanUseCycle(cycle,g5DirectEventSelection(done).productId))return;
      const at=new Date(),box=done.closest('[data-g5-direct-iteration]');
      const recorded=box.querySelector('[data-g5-direct-applied-at]');
      const learning=box.querySelector('[data-g5-direct-learning-until]');
      const lag=box.querySelector('[data-g5-direct-lag]');
      const changedAt=recorded.value?new Date(recorded.value):at;
      const zone=item.measurementV1?.conditions?.timeZone;
      const changedOn=g5DirectDateInZone(changedAt,zone);
      if(!Number.isFinite(+changedAt)||changedAt>at||
        recorded.value&&item.measurementV1&&changedOn<=item.measurementV1.periodEnd){
        recorded.setCustomValidity('Укажите фактическое время после базового периода и не позднее текущего момента.');
        recorded.reportValidity();return;
      }
      if(learning.value&&learning.value<changedOn){
        learning.setCustomValidity('Окончание обучения должно быть после применения изменения.');
        learning.reportValidity();return;
      }
      if(!lag.reportValidity())return;
      const campaign=state.gate5?.campaignRegistry?.find(row=>row.id===item.campaignId);
      const effective=g5DirectCampaignContext(campaign,g5DirectAvailable(state)).delivery;
      item.status='Выполнено';item.changedAt=changedAt.toISOString();item.implementedAt=item.changedAt;
      item.executionV1={waitingForResume:effective.status==='paused',resumedOn:'',learningUntil:learning.value,
        conversionLagDays:lag.value?Number(lag.value):null};
      if(cycle)g5DirectSyncControl(cycle,g5DirectAvailable(state),at);
      flashSaving();renderGate();
    }
    return;
  }
  const source=event.target?.closest?.('[data-g5-direct-structure]');
  if(source){
    const campaign=state.gate5?.campaignRegistry.find(row=>row.id===g5DirectEventSelection(source).campaignId);
    const account=campaign?.evaluation?.accountId;
    const structure=account&&g5DirectStructure(state,campaign);
    if(structure?.id!==source.dataset.g5DirectStructure||structure.sourceAccountId||structure.evaluation?.accountId)return;
    structure.sourceAccountId=account;flashSaving();renderGate();return;
  }
  if(!event.target?.closest?.('[data-g5-direct-cancel]'))return;
  g5DirectFileRequest++;g5DirectDraft=null;
  document.querySelector('[data-g5-direct-preview]')?.replaceChildren();
});
document.addEventListener('submit',event=>{
  const update=event.target.closest('[data-g5-direct-stop],[data-g5-direct-resume],[data-g5-direct-control-lag],[data-g5-direct-control-export],[data-g5-direct-delivery]');
  if(update){
    event.preventDefault();
    const values=new FormData(update);
    if(update.dataset.g5DirectStop){
      const reason=g5EvalText(values.get('reason'));
      if(reason)g5DirectCloseCycle(update.dataset.g5DirectStop,reason,g5DirectEventSelection(update).productId);
      return;
    }
    const executionId=update.dataset.g5DirectResume||update.dataset.g5DirectControlLag||update.dataset.g5DirectControlExport;
    if(executionId){
      const row=state.gate5?.iterations?.find(item=>item.id===executionId);
      const cycle=row&&g5DirectCycles(state,row.campaignId).find(item=>item.id===row.cycleId&&!item.completedAt);
      if(!cycle||!g5DirectCanUseCycle(cycle,g5DirectEventSelection(update).productId)||row.status!=='Выполнено'||!row.executionV1)return;
      const now=new Date();
      if(update.dataset.g5DirectResume){
        const day=g5EvalDate(values.get('resumedOn')),zone=row.measurementV1?.conditions?.timeZone;
        if(!day||!row.executionV1.waitingForResume||day<g5DirectDateInZone(row.changedAt,zone)||day>g5DirectDateInZone(now,zone))return;
        row.executionV1.resumedOn=day;
      }else if(update.dataset.g5DirectControlExport){
        const window=g5DirectControl(cycle,g5DirectAvailable(state),now).windows.find(item=>item.item.id===row.id);
        const day=g5EvalDate(values.get('exportedOn'));
        const importDay=g5DirectDateInZone(window?.candidate?.importedAt,row.measurementV1?.conditions?.timeZone);
        if(!window?.needsExport||!day||day<window.exportCutoff||!importDay||day>importDay)return;
        row.executionV1.confirmedReportId=window.candidate.importId;
        row.executionV1.reportExportedOn=day;
      }else{
        const input=values.get('lag'),lag=Number(input);
        if(!input||!Number.isSafeInteger(lag)||lag<0)return;
        row.executionV1.conversionLagDays=lag;
      }
      g5DirectSyncControl(cycle,g5DirectAvailable(state),now);
      flashSaving();renderGate();return;
    }
    const campaign=state.gate5?.campaignRegistry?.find(row=>row.id===update.dataset.g5DirectDelivery&&
      row.id===g5DirectEventSelection(update).campaignId);
    const status=values.get('status');
    if(!campaign?.evaluation||!['active','paused','draft','unknown'].includes(status))return;
    campaign.evaluation.deliveryV1={status,confirmedAt:new Date().toISOString(),source:'Подтверждение в GURU по кабинету Директа'};
    flashSaving();renderGate();return;
  }
  const form=event.target.closest('[data-g5-direct-confirm]'),draft=g5DirectDraft;
  if(!form)return;event.preventDefault();
  if(draft?.workspace!==state||draft.fileErrors||g5EvalStable(draft.selection)!==g5EvalStable(g5DirectEventSelection(form)))return;
  const data=new FormData(form),payloads=structuredClone(draft.payloads);
  for(const [name,value] of data) {
    if(name==='replace')continue;
    const [index,key,external]=name.split(':');
    const payload=payloads[index],meta=payload.evaluationV1;
    if(key==='kind'){
      payload.directReportV1.kind=value;
      meta.tool=G5_DIRECT_REPORTS.find(item=>item.id===value)?.tool||'';
    }else if(key==='campaignMappings'){if(value)meta.campaignMappings[external]=value;}
    else meta[key]=value.trim();
  }
  payloads.forEach(payload=>{payload.evaluationV1.confirmed=true;payload.evaluationV1.currency=payload.evaluationV1.currency.toUpperCase();});
  try {
    const results=g5DirectCommitBatch(payloads,data.has('replace')?'update':'skip',state,draft.selection);
    g5DirectDraft=null;
    if(results.some(result=>!result.skipped)){
      const available=g5DirectAvailable(state);
      for(const cycle of g5DirectCycles(state).filter(row=>!row.completedAt))g5DirectSyncControl(cycle,available);
      flashSaving();
    }
    renderGate();
    const host=document.querySelector('[data-g5-direct-preview]');
    if(host)host.innerHTML='<p role="status">Сохранено '+results.filter(result=>!result.skipped).length+
      ' · Пропущено совпадающих '+results.filter(result=>result.skipped).length+'</p>';
  }catch(error){
    form.querySelector('[role="alert"]')?.remove();
    const alert=document.createElement('p');alert.setAttribute('role','alert');alert.textContent=error.message;form.prepend(alert);
  }
});
const G5_GOAL_METRICS = {
  leads: { label: 'Заявки', unit: 'заявок', result: 'заявки', kind: 'count', nouns: ['заявка', 'заявки', 'заявок'] },
  sales: { label: 'Продажи', unit: 'продаж', result: 'продажи', kind: 'count', nouns: ['продажа', 'продажи', 'продаж'] },
  revenue: { label: 'Выручка', unit: 'выручки', kind: 'money' },
  profit: { label: 'Прибыль', unit: 'прибыли', kind: 'money' },
  roi: { label: 'Окупаемость', kind: 'rate' },
};
const G5_GOAL_PLURALS = new Intl.PluralRules('ru-RU');
const G5_GOAL_DATES = new Intl.DateTimeFormat('ru-RU', {day:'2-digit', month:'2-digit', year:'numeric', timeZone:'UTC'});
const G5_GOAL_DAY = 86400000;
let g5PendingGoalSave = null;
const g5GoalSaveLabels = new WeakMap();
const g5GoalWritesInFlight = new Map();

function g5GoalDraft(row) {
  if (row?.goalEditorV1) {
    const draft = structuredClone(row.goalEditorV1);
    draft.mode = draft.mode === 'weekly' ? 'weekly' : 'range';
    draft.details ||= {};
    return draft;
  }
  const old = g5DirectGoalSnapshot(row);
  return {
    plannedSales:old?.metric === 'sales' ? '' : String(row?.plannedSales ?? ''),
    metric: old?.metric || '', mode: 'range', start: old?.start || '', end: old?.end || '', weeks: '', budget: String(old?.budget ?? ''),
    details: old?.metric ? {[old.metric]: {range: String(old.target ?? ''), description: old.description, allowedCost: String(old.allowedCost ?? '')}} : {},
  };
}

function g5GoalAmount(raw, {count = false, signed = false} = {}) {
  const pattern = signed ? /^[+-]?\d+(?:\.\d{1,2})?$/ : /^\d+(?:\.\d{1,2})?$/;
  if (!pattern.test(raw)) return null;
  const value = Number(raw);
  if (!Number.isSafeInteger(Math.round(value * (count ? 1 : 100)))) return null;
  return count && !(Number.isInteger(value) && value > 0) ? null : value;
}

function g5GoalPlan(draft) {
  const metric = Object.hasOwn(G5_GOAL_METRICS, draft.metric) ? G5_GOAL_METRICS[draft.metric] : null;
  const weekly = draft.mode === 'weekly';
  const details = Object.hasOwn(draft.details, draft.metric) ? draft.details[draft.metric] : {};
  const usesWeeklyTarget = weekly && metric?.kind !== 'rate';
  const rawTarget = details[usesWeeklyTarget ? 'weekly' : 'range'] ?? '';
  const count = metric?.kind === 'count';
  const value = g5GoalAmount(rawTarget, {count, signed: metric?.kind === 'rate'});
  const weeks = g5GoalAmount(draft.weeks, {count: true});
  const start = g5EvalDate(draft.start);
  const from = Date.parse(start + 'T00:00:00Z');
  const endTime = from + (weeks * 7 - 1) * G5_GOAL_DAY;
  const weeklyEnd = start && weeks !== null && endTime <= Date.UTC(9999, 11, 31) ? new Date(endTime).toISOString().slice(0, 10) : '';
  const end = weekly ? weeklyEnd : g5EvalDate(draft.end);
  const multiplier = usesWeeklyTarget ? weeks : 1;
  const scale = count ? 1 : 100;
  const scaledTotal = Math.round(value * scale) * multiplier;
  const target = value !== null && multiplier !== null && Number.isSafeInteger(scaledTotal) ? scaledTotal / scale : null;
  const budget = g5GoalAmount(draft.budget);
  const allowedCost = g5GoalAmount(details.allowedCost ?? '');
  const plannedSales = draft.metric === 'sales' ? target : g5GoalAmount(draft.plannedSales ?? '', {count: true});
  const errors = {
    target: rawTarget && value === null ? count ? 'Введите целое число от 1.' : 'Укажите число с точностью до двух знаков.' : '',
    start: draft.start && !start ? 'Проверьте дату начала.' : '',
    end: !weekly && draft.end && start && (!end || end < start) ? 'Укажите дату не раньше начала периода.' : '',
    weeks: weekly && draft.weeks && (weeks === null || (start && !end) || (value !== null && target === null))
      ? 'Укажите целое число недель, которое помещается в период расчёта.' : '',
    budget: draft.budget && budget === null ? 'Укажите сумму от 0 ₽ с точностью до копеек.' : '',
    plannedSales: draft.metric !== 'sales' && draft.plannedSales && plannedSales === null ? 'Введите целое число от 1.' : '',
    allowedCost: details.allowedCost && allowedCost === null ? 'Укажите сумму от 0 ₽ с точностью до копеек.' : '',
  };
  const missing = [!draft.metric && 'показатель', target === null && 'целевое значение', !start && 'начало периода',
    (!end || end < start) && (weekly ? 'длительность' : 'конец периода')].filter(Boolean);
  return {metric, weekly, usesWeeklyTarget, details, rawTarget, start, end, from, weeks, value, target, budget, allowedCost, plannedSales, count,
    errors, missing, valid: !missing.length && !Object.values(errors).some(Boolean)};
}

function g5GoalTargetText(value, metric) {
  const number = g5EvalFormat(value);
  if (metric?.kind === 'money') return number + ' ₽';
  if (metric?.kind === 'rate') return number + ' %';
  return metric?.kind === 'count' ? number + ' ' + metric.nouns[{one:0,few:1}[G5_GOAL_PLURALS.select(value)] ?? 2] : number;
}

function g5GoalPlanHtml(plan, economics) {
  const hasPlan = !plan.missing.length && !plan.errors.weeks;
  const date = value => G5_GOAL_DATES.format(value);
  const money = value => g5GoalTargetText(value, {kind:'money'});
  const unit = plan.metric?.result;
  const costCents = plan.count && hasPlan && plan.budget !== null ? Math.floor(Math.round(plan.budget * 100) / plan.target) : null;
  const amount = Math.round(plan.allowedCost * 100) * plan.target;
  const budgetNote = costCents !== null && plan.allowedCost !== null && amount > Math.round(plan.budget * 100)
    ? Number.isSafeInteger(amount)
      ? 'При средней цене ' + money(plan.allowedCost) + ' на выполнение плана потребуется ' + money(amount / 100) + '.'
      : 'При введённой средней стоимости расходы превысят бюджет.'
    : '';
  const weeks = hasPlan && plan.usesWeeklyTarget
    ? (plan.weeks > 4 ? [0, 1, null, plan.weeks - 1] : Array.from({length:plan.weeks}, (_, index) => index))
    : [];
  return `<div class="g5-goal-plan">
    <h3>План на период</h3>
    <strong>${hasPlan ? g5GoalTargetText(plan.target, plan.metric) : 'Пока без плана'}</strong>
    <p>${hasPlan ? date(plan.from) + ' – ' + date(Date.parse(plan.end + 'T00:00:00Z')) +
      (plan.usesWeeklyTarget ? ' · минимум каждые 7 дней' : ' · цель за весь период') :
      (plan.missing.length ? 'Заполните: ' + plan.missing.join(', ') + '.' : plan.errors.weeks)}</p>
    ${weeks.length ? `<ul aria-label="Цели по неделям">${weeks.map(index => index === null ? '<li>…</li>' :
      `<li>${date(plan.from + index * 7 * G5_GOAL_DAY)} – ${date(plan.from + (index * 7 + 6) * G5_GOAL_DAY)} · <b>≥ ${g5GoalTargetText(plan.value, plan.metric)}</b></li>`).join('')}</ul>` : ''}
    </div>
    ${plan.count ? `<dl class="g5-goal-finance">
      <div><dt>Средняя стоимость ${unit}, чтобы уложиться в бюджет</dt><dd>${costCents !== null ? 'до ' + money(costCents / 100) :
        (!hasPlan ? 'Нужен план на период' : 'Укажите бюджет на весь период')}</dd></div>
      <div><dt>Экономический предел · Gate 1</dt><dd>${economics !== null ? money(economics) :
        'Нужен лимит ' + unit + ' с подтверждённым источником в юнит-экономике'}</dd></div>
    </dl>` : ''}
    ${budgetNote ? `<p class="g5-goal-budget-note">${budgetNote}</p>` : ''}
    <p class="muted g5-goal-hint">Достижимость цели оценивается в Gate 5.</p>`;
}

function g5GoalEconomicLimit(limits, metric) {
  const source = g5EvalText(limits?.source);
  if (!source || /^(?:[-–—]+|нет|не указан[оа]?|не задан[оа]?)$/i.test(source) || /оценк|предполож|не подтверж|не провер/i.test(source))
    return null;
  try { return g5EvalNumber(metric === 'leads' ? limits?.allowedCpl : limits?.allowedCpa); }
  catch { return null; }
}

function g5DirectGoalEditor(product,workspace=state) {
  if (!product) return '';
  const row = g5DirectBusinessGoal(workspace, product.id);
  const old = !row ? g5DirectProductGoals(workspace, product.id) : [];
  const draftRow = row || g5GoalDraftRow(workspace, product.id);
  const key = escapeAttr(product.id);
  const prefix = 'product-goal-' + escapeAttr(encodeURIComponent(product.id));
  const status = g5GoalSaveLabels.get(draftRow?.goalEditorV1) ||
    (draftRow?.goalEditorV1 && !g5GoalPlan(draftRow.goalEditorV1).valid ? 'Черновик сохранён' : row ? 'Сохранено' : 'Автосохранение');
  const body = old.length > 1
    ? '<p>Сохранено несколько прежних целей. Укажите основную запись, чтобы использовать её в плане и прогнозе.</p>' +
      old.map(item => `<button type="button" class="small-btn" data-g5-direct-goal-primary="${escapeAttr(item.id||'')}"
        data-product-id="${key}">${escapeHtml(g5DirectGoalSnapshot(item).description||item.id||'Цель без формулировки')}</button>`).join('')
    : g5GoalForm(g5GoalDraft(draftRow), product.id, prefix, workspace.unitV130?.items?.find(item => item.product_id === product.id && item.catalogKind !== "direction" && item.type !== "direction")?.steps?.adLimits);
  return `<section class="guru-product-context-surface-v246" data-g5-direct-goal-editor data-product-id="${key}" aria-labelledby="${prefix}-title">
    <header><h2 class="guru-strategic-foundation-title-v246" id="${prefix}-title">Бизнес-цель · Продукт/Услуга</h2>
      <span class="muted" data-g5-direct-goal-status role="status">${escapeHtml(status)}</span></header>
    ${body}</section>`;
}

function g5GoalForm(draft, productId, prefix, adLimits) {
  const plan = g5GoalPlan(draft);
  const field = (name, label, content, hidden = false, hint = '') => {
    const id = prefix + '-' + name;
    return `<div class="g5-goal-row" data-g5-goal-row="${name}"${hidden ? ' hidden' : ''}>
      <label for="${id}">${label}</label><div>${content(`id="${id}" name="${name}" class="g1-input" aria-describedby="${id}-error${hint ? ' ' + id + '-hint' : ''}"${plan.errors[name] ? ' aria-invalid="true"' : ''}`)}
      ${hint ? `<small id="${id}-hint">${escapeHtml(hint)}</small>` : ''}
      <small id="${id}-error" data-g5-goal-error="${name}"${plan.errors[name] ? '' : ' hidden'}>${escapeHtml(plan.errors[name] || '')}</small></div></div>`;
  };
  const options = Object.entries(G5_GOAL_METRICS).map(([id, metric]) => [id, metric.label]);
  if (draft.metric && !plan.metric) {
    const legacy = {clicks:'Клики', impressions:'Показы', cpl:'Стоимость заявки', cpa:'Стоимость продажи'};
    options.push([draft.metric, Object.hasOwn(legacy,draft.metric) ? legacy[draft.metric] : draft.metric]);
  }
  const select = (attrs, pairs, selected) => `<select ${attrs}>${pairs.map(([value, label]) =>
    `<option value="${escapeAttr(value)}"${value === selected ? ' selected' : ''}>${escapeHtml(label)}</option>`).join('')}</select>`;
  const input = (attrs, value, type, extra = '') => `<input ${attrs} type="${type}" value="${escapeAttr(value ?? '')}" ${extra}>`;
  const limits = {g5GoalLeads: g5GoalEconomicLimit(adLimits, 'leads'), g5GoalSales: g5GoalEconomicLimit(adLimits, 'sales')};
  return `<form data-g5-direct-goal="${escapeAttr(productId)}" data-metric="${escapeAttr(draft.metric)}" data-mode="${escapeAttr(draft.mode)}"
    data-g5-goal-leads="${limits.g5GoalLeads ?? ''}" data-g5-goal-sales="${limits.g5GoalSales ?? ''}" novalidate>
    ${field('metric', 'Показатель', attrs => select(attrs, [['','Выберите показатель'], ...options], draft.metric))}
    ${field('mode', 'Период оценки', attrs => select(attrs, [['weekly','По 7 дней'], ['range','По датам']], draft.mode))}
    ${field('target', g5GoalTargetLabel(plan), attrs => input(attrs,plan.rawTarget,'number',g5GoalTargetAttributes(plan)))}
    ${field('plannedSales', 'План продаж за весь период, ед.', attrs => input(attrs, draft.plannedSales, 'number','min="1" step="1" inputmode="numeric"'), !draft.metric || draft.metric === 'sales',
      'Сколько изделий или оказаний услуги запланировано за весь период. Нужно для юнит-экономики, не заменяет целевой показатель.')}
    ${field('description', 'Условия цели', attrs => `<textarea ${attrs} rows="2" placeholder="Какой результат засчитывается">${escapeHtml(plan.details.description || '')}</textarea>`)}
    ${field('start', 'Начало периода', attrs => input(attrs,draft.start,'date','min="0001-01-01" max="9999-12-31"'))}
    ${field('end', 'Конец периода', attrs => input(attrs,draft.end,'date','min="0001-01-01" max="9999-12-31"'), plan.weekly)}
    ${field('weeks', 'Длительность, недель', attrs => input(attrs,draft.weeks,'number','min="1" step="1" inputmode="numeric"'), !plan.weekly)}
    ${field('budget', 'Бюджет на весь период, ₽', attrs => input(attrs,draft.budget,'number','min="0" step="0.01" inputmode="decimal" placeholder="Не задан"'))}
    ${field('allowedCost', 'Допустимая стоимость результата, ₽', attrs => input(attrs,plan.details.allowedCost,'number','min="0" step="0.01" inputmode="decimal" placeholder="Не задана"'))}
    <div data-g5-goal-summary>${g5GoalPlanHtml(plan, g5GoalFormLimit(plan, limits))}</div>
    </form>`;
}

function g5GoalTargetLabel(plan) {
  if (plan.metric?.kind === 'rate') return 'Окупаемость за период, %';
  if (!plan.metric) return 'Целевое значение';
  return 'Минимум ' + plan.metric.unit + (plan.usesWeeklyTarget ? ' в неделю' : ' за период') + (plan.count ? '' : ', ₽');
}

function g5GoalTargetAttributes(plan) {
  return `step="${plan.count ? '1' : '0.01'}" inputmode="${plan.count ? 'numeric' : 'decimal'}"${plan.metric?.kind === 'rate' ? '' : ` min="${plan.count ? '1' : '0'}"`}`;
}

function g5GoalFormLimit(plan, limits) {
  const amount = plan.metric === G5_GOAL_METRICS.leads ? limits.g5GoalLeads : limits.g5GoalSales;
  return amount == null || amount === '' ? null : Number(amount);
}

function g5GoalUpdateForm(form, draft, restoreDetails) {
  const plan = g5GoalPlan(draft);
  const fields = form.elements;
  const target = fields.namedItem('target');
  form.dataset.metric = draft.metric;
  form.dataset.mode = draft.mode;
  form.querySelector('[data-g5-goal-row="target"] label').textContent = g5GoalTargetLabel(plan);
  target.step = plan.count ? '1' : '0.01';
  target.inputMode = plan.count ? 'numeric' : 'decimal';
  target.min = plan.metric?.kind === 'rate' ? '' : plan.count ? '1' : '0';
  if (restoreDetails) {
    target.value = plan.rawTarget;
    fields.namedItem('description').value = plan.details.description || '';
    fields.namedItem('allowedCost').value = plan.details.allowedCost || '';
  }
  form.querySelector('[data-g5-goal-row="plannedSales"]').hidden = !draft.metric || draft.metric === 'sales';
  form.querySelector('[data-g5-goal-row="weeks"]').hidden = !plan.weekly;
  form.querySelector('[data-g5-goal-row="end"]').hidden = plan.weekly;
  for (const [name, error] of Object.entries(plan.errors)) {
    const field = fields.namedItem(name);
    const hint = form.querySelector('[data-g5-goal-error="' + name + '"]');
    field.setAttribute('aria-invalid', String(Boolean(error || field.validity.badInput)));
    hint.hidden = !(error || field.validity.badInput);
    hint.textContent = error || (field.validity.badInput ? 'Проверьте введённое значение.' : '');
  }
  form.querySelector('[data-g5-goal-summary]').innerHTML = g5GoalPlanHtml(plan, g5GoalFormLimit(plan, form.dataset));
  return plan;
}

function g5GoalDraftRow(workspace, productId) {
  const drafts = workspace.gate5?.goalDraftsV1;
  return drafts && Object.hasOwn(drafts, productId) ? drafts[productId] : null;
}

function g5CaptureGoalEdit(form, controlChanged = '') {
  const productId = form.dataset.g5DirectGoal;
  if (activeGateId !== 'gate-0' || guruV194SelectedProduct(state)?.id !== productId) return;
  const existing = g5DirectBusinessGoal(state, productId);
  if (!existing && g5DirectProductGoals(state, productId).length > 1) return;
  if (g5PendingGoalSave && (g5PendingGoalSave.workspace !== state || g5PendingGoalSave.productId !== productId))
    g5FlushGoalSave();
  const row = existing || g5GoalDraftRow(state, productId) ||
    {id:makeId('g5-goal'), product_id:productId, createdAt:new Date().toISOString()};
  const draft = g5GoalDraft(row);
  const fields = form.elements;
  const read = name => fields.namedItem(name).value;
  const metric = controlChanged ? form.dataset.metric : read('metric');
  const mode = controlChanged ? form.dataset.mode : read('mode');
  const targetKey = metric === 'roi' ? 'range' : mode;
  const previous = Object.hasOwn(draft.details, metric) ? draft.details[metric] : {};
  draft.details = {...draft.details, [metric]: {...previous,
    [targetKey]: read('target'), description: read('description'), allowedCost: read('allowedCost')}};
  for (const name of ['metric','mode','start','end','weeks','budget','plannedSales']) draft[name] = read(name);
  if (!metric && draft.metric && !Object.hasOwn(draft.details, draft.metric)) {
    draft.details[draft.metric] = draft.details[''];
    delete draft.details[''];
  }
  const plan = g5GoalUpdateForm(form, draft, Boolean(controlChanged));
  row.goalEditorV1 = draft;
  const valid = plan.valid && ![...fields].some(field => !field.closest('[hidden]') && field.validity?.badInput);
  const savedFields = valid ? {description:plan.details.description || '', metric:draft.metric, targetValue:plan.target,
    periodStart:plan.start, deadline:plan.end, plannedSales:draft.metric === 'sales' ? '' : plan.plannedSales ?? '', budget:draft.budget, allowedCost:plan.details.allowedCost || ''} : null;
  const store = state.gate5 ||= gate5BlankState();
  if (savedFields) {
    if (!existing) {
      (store.goals ||= []).push(row);
      if (store.goalDraftsV1) delete store.goalDraftsV1[productId];
    }
    row.businessGoalV1 = true;
    Object.assign(row, savedFields, {updatedAt:new Date().toISOString()});
    const aliases = {goalDescription:'description',goalMetric:'metric',goalTargetValue:'targetValue',
      goalDeadline:'deadline',goalBudget:'budget',goalAllowedCost:'allowedCost'};
    for (const [alias, name] of Object.entries(aliases)) if (Object.hasOwn(row, alias)) row[alias] = row[name];
  } else if (!existing) {
    store.goalDraftsV1 = {...store.goalDraftsV1, [productId]:row};
  }

  const status = form.closest('[data-g5-direct-goal-editor]').querySelector('[data-g5-direct-goal-status]');
  status.textContent = 'Сохраняется…';
  g5GoalSaveLabels.set(draft, status.textContent);
  clearTimeout(g5PendingGoalSave?.timer);
  g5PendingGoalSave = {workspace:state, projectId:activeProjectId, productId, draft, status, valid, row,
    timer:setTimeout(g5FlushGoalSave, GURU_AUTOSAVE_DELAY_MS)};
}

function g5FlushGoalSave() {
  const pending = g5PendingGoalSave;
  if (!pending) return;
  g5PendingGoalSave = null;
  clearTimeout(pending.timer);
  const {workspace, projectId, productId, draft, row, valid, status} = pending;
  if (state === workspace) {
    guruInvalidateGateViewCache();
    uv130RefreshGoalFrames(productId);
  }
  const saved = guruPersistStateFast({workspace, projectId, durable:true});
  const write = Promise.resolve(saved).catch(() => false).then(ok => {
    const message = ok ? (valid ? 'Сохранено' : 'Черновик сохранён') : 'Не удалось сохранить';
    g5GoalSaveLabels.set(draft, message);
    if (row.goalEditorV1 !== draft || state !== workspace) return ok;
    const section = els.contentArea.querySelector(`[data-g5-direct-goal-editor][data-product-id="${CSS.escape(productId)}"]`);
    const label = section?.querySelector('[data-g5-direct-goal-status]') || status;
    label.textContent = message;
    if (ok) {
      nowGuideMarkWorkspaceChanged();
      nowGuideSearchAfterSave();
    }
    return ok;
  }).finally(() => {
    if (g5GoalWritesInFlight.get(projectId) === write) g5GoalWritesInFlight.delete(projectId);
  });
  g5GoalWritesInFlight.set(projectId, write);
}

document.addEventListener('input', event => {
  const form = event.target?.closest?.('[data-g5-direct-goal]');
  if (form && !['metric','mode'].includes(event.target.name)) g5CaptureGoalEdit(form);
});
document.addEventListener('change', event => {
  const form = event.target?.closest?.('[data-g5-direct-goal]');
  if (form && ['metric','mode'].includes(event.target.name)) g5CaptureGoalEdit(form, event.target.name);
});
document.addEventListener('submit', event => {
  const form = event.target?.closest?.('[data-g5-direct-goal]');
  if (!form) return;
  event.preventDefault();
  g5CaptureGoalEdit(form);
  g5FlushGoalSave();
});
window.addEventListener('pagehide', g5FlushGoalSave, true);

document.addEventListener('click',event=>{
  const button=event.target?.closest?.('[data-g5-direct-goal-primary]');
  if(!button||activeGateId!=='gate-0'||guruV194SelectedProduct(state)?.id!==button.dataset.productId)return;
  const group=g5DirectProductGoals(state,button.dataset.productId);
  const selected=group.find(goal=>goal.id&&goal.id===button.dataset.g5DirectGoalPrimary);
  if(!selected)return;
  for(const row of group)row.businessGoalV1=row===selected;
  selected.updatedAt=new Date().toISOString();
  uv130RefreshGoalFrames(button.dataset.productId);
  flashSaving();renderGate();
});

function g5DirectInitialForecast(key,campaign,workspace=state) {
  const plan=workspace.gate4Production?.campaigns?.[key];
  const product=plan?.product||'';
  const bound=product&&campaign.implementationKeysByProductV1?.[product]?.[plan.tool]===key;
  if(!g4spApproved(plan)||!bound&&gate5CampaignProductIdV230(campaign)!==product||!g5EvalBeforePeriod(plan.planApprovedAt,plan.periodStart,plan.timeZone)||
    !g5EvalBeforePeriod(new Date().toISOString(),plan.periodStart,plan.timeZone)||
    !Number.isFinite(plan.conversions)||/запущен|running|active|работает/i.test(plan.launchStatus||''))return;
  if((workspace.gate5?.periodSnapshots||[]).some(row=>row.campaignId===campaign.id&&
    row.periodStart<=plan.periodEnd&&row.periodEnd>=plan.periodStart))return;
  const root=workspace.gate8Forecast||={};
  if(product&&typeof gate8EnsureProductStateV230!=='function')return;
  const store=product?gate8EnsureProductStateV230(root,product):root;
  const history=store.history||=[];
  if(history.some(row=>row.campaignId===campaign.id&&row.tool===plan.tool&&row.initialForecastV1&&
    row.forecastPeriod?.start===plan.periodStart&&row.forecastPeriod?.end===plan.periodEnd))return;
  // Gate 3 already calculates this estimate from its groups. Freeze the original inputs alongside it.
  history.push({id:makeId('g8-forecast'),initialForecastV1:true,createdAt:new Date().toISOString(),
    product_id:product,campaignId:campaign.id,campaignName:campaign.name||'',forecastPeriod:{start:plan.periodStart,end:plan.periodEnd},
    metric:'leads',scenario:'base',forecastValue:plan.conversions,result:{value:plan.conversions,unit:'Заявки'},
    planKey:key,planApprovedAt:plan.planApprovedAt,businessGoalV1:plan.businessGoalV1,tool:plan.tool,currency:plan.currency,
    timeZone:plan.timeZone,metricDefinition:plan.conversionDefinition,conversionKind:plan.conversionKind,attributionModel:plan.attributionModel,
    vatMode:plan.vatMode,coverage:plan.coverage,modelVersion:typeof GATE8_WORKBENCH_VERSION==='undefined'?'':GATE8_WORKBENCH_VERSION,
    inputs:[['budget','Утверждённый бюджет',plan.spend,plan.currency],['clicks','Прогноз кликов',plan.clicks,'шт.']]
      .map(([key,label,value,unit])=>({key,label,value,unit,valid:Number.isFinite(value),kind:'plan',source:'Утверждённый план Gate 3'})),
    basis:structuredClone(plan.planBasisV1||{}),
  });
}

if(typeof g8ProductGoalV4==='function'){
  const previous=g8ProductGoalV4;
  g8ProductGoalV4=function(product){
    const row=product&&g5DirectBusinessGoal(state,product.id);
    const goal=g5DirectGoalSnapshot(row);
    if(!goal){
      const inherited=previous.apply(this,arguments);
      return product&&g5DirectProductGoals(state,product.id).length>1?{...inherited,valid:false,target:NaN,
        source:guruGateLabel('gate-0')+' → Выберите основную цель',goalId:'',directGoalV1:true}:inherited;
    }
    return {...previous.apply(this,arguments),present:Boolean(goal.description||goal.metric||goal.target!==null),
      valid:Boolean(goal.metric&&goal.target!==null),description:goal.description,metric:goal.metric,
      target:goal.target??NaN,deadline:goal.end,budget:goal.budget??NaN,allowedCost:goal.allowedCost??NaN,
      targetRecord:g8NumericV3(goal.target,{nonNegative:goal.metric!=='roi'}),budgetRecord:g8NumericV3(goal.budget),allowedCostRecord:g8NumericV3(goal.allowedCost),
      source: guruGateLabel('gate-0')+' → Бизнес-цель продукта',updatedAt:goal.updatedAt,goalId:goal.id,directGoalV1:true,
      missing:[!goal.metric&&'измеримый показатель цели',goal.target===null&&'целевое значение'].filter(Boolean)};
  };
}
if(typeof g8GoalCardV5==='function'){
  const previous=g8GoalCardV5;
  g8GoalCardV5=function(scope,goal,options={}){
    const html=previous.apply(this,arguments);
    if(scope!=='product'||!goal.directGoalV1||!options.product)return html;
    const jump=g8JumpButton('gate-5','Уточнить цель');
    return html.replace(escapeHtml(guruGateLabel('gate-5')+' · Цель продукта'),escapeHtml(goal.source))
      .replace(jump,'<button type="button" class="small-btn" data-g5-direct-open-goal>Уточнить цель</button>');
  };
}
document.addEventListener('click',event=>{
  if(!event.target?.closest?.('[data-g5-direct-open-goal]'))return;
  guruNavigateToGate('gate-0');
  requestAnimationFrame(()=>{
    const target=els.contentArea.querySelector('[data-g5-direct-goal-editor]');
    if(target)g3ProductJourneyRevealSource(target.querySelector('[name=metric]')||target);
  });
});
if(typeof g8StoreSnapshotV3==='function'){
  const previous=g8StoreSnapshotV3;
  g8StoreSnapshotV3=function(){
    const product=guruV194SelectedProduct(state);
    const store=product&&state.gate8Forecast?.byProduct?.[product.id];
    const pinned=(store?.history||[]).filter(row=>row.initialForecastV1);
    const result=previous.apply(this,arguments);
    if(store&&pinned.length){
      const ids=new Set((store.history||[]).map(row=>row.id));
      const missing=pinned.filter(row=>!ids.has(row.id));
      if(missing.length){store.history=[...missing,...store.history];flashSaving();}
    }
    return result;
  };
}
if(typeof g8CampaignContextV3==='function'){
  const previous=g8CampaignContextV3;
  g8CampaignContextV3=function(product,compact){
    return {...previous.apply(this,arguments),periodStart:compact.periodStart,periodEnd:compact.periodEnd};
  };
  const existingCompact=g8CompactStateV3;
  g8CompactStateV3=function(product,goal,root){
    const result=existingCompact.apply(this,arguments);
    const selected=product===undefined?guruV194SelectedProduct(state):product;
    if(!selected||!result||result.updatedAt)return result;
    const campaigns=g8ProductDataV3(selected).campaigns;
    const campaign=campaigns.find(row=>row.id===result.campaignId)||(campaigns.length===1?campaigns[0]:null);
    const plan=g5DirectApprovedPlan(state,campaign,'yandex_search')?.source;
    if(!plan)return result;
    return {...result,periodStart:plan.periodStart,periodEnd:plan.periodEnd};
  };
}
if(typeof g8ParameterBundleV3==='function'){
  const previous=g8ParameterBundleV3;
  g8ParameterBundleV3=function(product,context,observations){
    const result=previous.apply(this,arguments);
    const approved=g5DirectApprovedPlan(state,context.campaign,'yandex_search',context.periodStart,context.periodEnd);
    const plan=approved?.source;
    if(!product||!plan||!context.periodStart||!context.periodEnd||plan.currency!=='RUB')return result;
    const source=guruGateLabel('gate-4')+' → Утверждённый план Поиска';
    const fields=[
      ['budget','Утверждённый бюджет','₽',plan.spend],
      ['cpc','Стоимость клика','₽',g5EvalRatio(plan.spend,plan.clicks)],
      ['clickToLead','Конверсия клик → заявка','%',plan.conversionKind==='lead'&&plan.clicks>0?plan.conversions/plan.clicks*100:null],
      ['cpl','Стоимость заявки','₽',plan.conversionKind==='lead'?g5EvalRatio(plan.spend,plan.conversions):null],
    ];
    const parameters={...result.parameters};
    for(const [key,label,unit,value] of fields){
      if(!Number.isFinite(value)||value<0||key==='clickToLead'&&value>100||key!=='budget'&&parameters[key]?.kind==='fact')continue;
      parameters[key]={...g8AssumptionRecordV3(key,label,unit,value,source,product,context.campaignId),kind:'plan',
        periodStart:plan.periodStart,periodEnd:plan.periodEnd,updatedAt:plan.planApprovedAt};
    }
    return {...result,parameters};
  };
}
function g5DirectLinkedTasksHtml(matching) {
  const tasks=(state.gate5?.iterations||[]).filter(row=>row.recommendationId&&row.evaluationAction?.context&&matching(row.evaluationAction));
  if(!tasks.length)return '';
  return '<details class="g2u-related" data-g5-direct-linked-tasks open><summary>Согласованные рекомендации Gate 4 · '+tasks.length+
    '</summary>'+tasks.map(task=>'<article class="g2u-step" data-g5-direct-linked-task="'+escapeAttr(task.id)+'"><strong>'+
      escapeHtml(task.changeType)+'</strong><p>'+escapeHtml(task.status+' · '+task.evaluationAction.check)+'</p>'+
      '<button type="button" class="small-btn" data-g5-direct-review="'+escapeAttr(task.id)+'">Открыть факт и оценку</button></article>'
    ).join('')+'</details>';
}
function g5DirectActivityTasks(idea) {
  if(!idea)return '';
  const scope=idea.productId||(typeof g4PlanProductIdV1==='undefined'?'':g4PlanProductIdV1);
  return g5DirectLinkedTasksHtml(action=>action.operation==='revise_creative'&&action.context.ideaId===idea.id&&
    action.context.productId===scope);
}
if(typeof g4CompanyPromotionCardHtml==='function'){
  const previous=g4CompanyPromotionCardHtml;
  g4CompanyPromotionCardHtml=function(idea){
    const html=previous.apply(this,arguments),tasks=g5DirectActivityTasks(idea);
    return tasks?html.replace('<div class="g2sb-body">','<div class="g2sb-body">'+tasks):html;
  };
}
if(typeof g4SmmIdeaHtmlV299==='function'){
  const previous=g4SmmIdeaHtmlV299;
  g4SmmIdeaHtmlV299=function(idea){
    const html=previous.apply(this,arguments),tasks=g5DirectActivityTasks(idea);
    return tasks&&!html.includes('data-g5-direct-linked-tasks')?
      html.replace('<div class="g1-card-body g1-card-collapse-body">','<div class="g1-card-body g1-card-collapse-body">'+tasks):html;
  };
}
if(typeof g4RsyaAdsHtmlV289==='function'){
  const previous=g4RsyaAdsHtmlV289;
  g4RsyaAdsHtmlV289=function(product,channel,campaign,build){
    let html=previous.apply(this,arguments);
    for(const group of build?.groups||[]){
      const groupExternal=g5EvalText(group.externalGroupId||group.cabinetId);
      if(!groupExternal)continue;
      for(const ad of group.ads||[]){
        const external=g5EvalText(ad.externalAdId||ad.cabinetId);
        if(!external)continue;
        const registry=(state.gate5?.campaignRegistry||[]).filter(item=>gate5CampaignProductIdV230(item)===product&&
          campaign===state.gate4Production?.campaigns?.[item.implementationKeysByTool?.yandex_rsya]);
        if(registry.length!==1)continue;
        const tasks=g5DirectLinkedTasksHtml(action=>action.context.tool==='yandex_rsya'&&action.context.productId===product&&
          action.context.campaignId===registry[0].id&&action.object_kind==='ad'&&action.context.adId===external&&
          action.context.groupId===groupExternal);
        if(tasks){
          const marker='data-g4rsya-v289-ad-card="'+escapeAttr(ad.id)+'">';
          html=html.replace(marker,marker+tasks);
        }
      }
    }
    return html;
  };
}
if(typeof g8CompanyDataHtmlV4==='function'){
  const previous=g8CompanyDataHtmlV4;
  g8CompanyDataHtmlV4=function(){
    const html=previous.apply(this,arguments);
    const rows=(state.gate8Forecast?.history||[]).filter(row=>row.initialForecastV1&&!row.product_id);
    return rows.length?html+'<details class="g2u-related"><summary>Исходные прогнозы отдельных кампаний</summary>'+
      rows.map(row=>'<p>'+escapeHtml(row.campaignName+' · '+row.forecastPeriod.start+' — '+row.forecastPeriod.end)+
        ' · '+g5EvalFormat(row.forecastValue)+' заявок</p>').join('')+'</details>':html;
  };
}
document.addEventListener('click',event=>{
  const button=event.target?.closest?.('[data-g5-direct-open-idea],[data-g5-direct-review]');
  if(!button)return;
  const iteration=(state.gate5?.iterations||[]).find(row=>row.id===(button.dataset.g5DirectOpenIdea||button.dataset.g5DirectReview));
  if(!iteration)return;
  const context=iteration.evaluationAction?.context,ownerWorkspace=state;
  if(button.dataset.g5DirectOpenIdea){
    const idea=g5DirectIdeas(state,context?.productId).find(row=>row.id===context?.ideaId);
    if(!idea)return;
    const product=context.productId?guruV194Product(context.productId,state):null;
    if(context.productId&&!product)return;
    const ui=guruV194Ui(state);
    ui.selectedProductId=product?.id||'';
    ui.selectedCategoryId=product?megaPlatformProductCategoryIds(product,state)[0]||'__uncategorized__':'';
    guruNavigateToGate('gate-4');
    requestAnimationFrame(()=>{
      if(state!==ownerWorkspace||activeGateId!=='gate-4')return;
      const id=CSS.escape(idea.id),scope=product?'product':'company';
      const root=els.contentArea.querySelector('[data-gate-scope="'+scope+'"]');
      const target=root?.querySelector('[data-g4-smm-idea-card-v299="'+id+'"],[data-g4-product-smm-idea-panel-v2="'+id+'"]');
      if(target)g3ProductJourneyRevealSource(target);
    });
  }else{
    g5DirectOpenScope(iteration.campaignId,iteration.product_id||'');
    requestAnimationFrame(()=>{
      if(state!==ownerWorkspace||activeGateId!=='gate-5')return;
      const target=els.contentArea.querySelector('[data-g5-direct-iteration="'+CSS.escape(iteration.id)+'"]');
      if(target)g3ProductJourneyRevealSource(target);
    });
  }
});
/* Gate 3 → Gate 4 · утверждённый план поисковой кампании Яндекс Директа.

   Прогноз, утверждённый план и факт разделены:
   — прогноз считается заново из групп Gate 3 (продукт: gate4SearchBuild,
     компания: implementation.searchBuildV1) и нигде не копируется;
   — утверждённый план — снимок прогноза на период, сделанный кнопкой
     «Утвердить план». Он хранится в существующей записи кампании
     gate4Production.campaigns[key] теми полями, которые уже читают оценка
     Gate 4 (g5EvalPlan) и отчёты (g7ReportCurrentPlans): tool, periodStart,
     periodEnd, currency, timeZone, conversionDefinition, impressions, clicks,
     conversions, spend. Предыдущие утверждения не перезаписываются, а
     переходят в planHistoryV1;
   — факт приходит только из снимков Gate 4.
   Связь кампании Gate 4 с планом — существующее поле
   campaignRegistry[].implementationKeysByTool[tool] (его же пишет выбор
   «Подтверждённая связь с кампанией Gate3» в Gate 4). */

const G4SP_TOOL = "yandex_search";
const G4SP_COMPANY_KEY = "company__yandex_search";
const G4SP_DEFAULT_TIME_ZONE = "Europe/Moscow";
const G4SP_DEFAULT_DEFINITION = "Конверсии";
const G4SP_PLAN_FIELDS = Object.freeze(["tool", "periodStart", "periodEnd", "currency", "timeZone",
  "conversionDefinition", "conversionKind", "impressions", "clicks", "conversions", "spend",
  "planApprovedAt", "planBasisV1", "planGoalV1", "businessGoalV1", "attributionModel", "vatMode", "coverage", "planHistoryV1", "planDraftV1"]);
const G4SP_TIME_ZONES = Object.freeze(["Europe/Kaliningrad", "Europe/Moscow", "Europe/Samara", "Asia/Yekaterinburg",
  "Asia/Omsk", "Asia/Novosibirsk", "Asia/Krasnoyarsk", "Asia/Irkutsk", "Asia/Yakutsk", "Asia/Vladivostok",
  "Asia/Magadan", "Asia/Kamchatka", "Asia/Almaty", "Europe/Minsk"]);

/* ---------- Сохранность полей плана в записи кампании ----------
   Базовый писатель g4EnsureLaunchCampaigns пересобирает запись продукта по
   списку прежних полей. Поля плана возвращаются в ту же запись после него. */
const __g4spPrevEnsureLaunchCampaigns = g4EnsureLaunchCampaigns;
g4EnsureLaunchCampaigns = function () {
  const store = state?.gate4Production?.campaigns;
  const kept = new Map();
  Object.entries(store && typeof store === "object" ? store : {}).forEach(([key, record]) => {
    if (!record || typeof record !== "object") return;
    const fields = G4SP_PLAN_FIELDS.filter((field) => Object.hasOwn(record, field));
    if (fields.length) kept.set(key, Object.fromEntries(fields.map((field) => [field, record[field]])));
  });
  const result = __g4spPrevEnsureLaunchCampaigns.apply(this, arguments);
  const target = result && typeof result === "object" ? result : state?.gate4Production?.campaigns;
  kept.forEach((fields, key) => {
    const record = target?.[key];
    if (!record || typeof record !== "object") return;
    Object.entries(fields).forEach(([field, value]) => {
      if (!Object.hasOwn(record, field)) record[field] = value;
    });
  });
  return result;
};

/* ---------- Общие чтения ---------- */

function g4spText(value) {
  return String(value ?? "").trim();
}

function g4spNumber(value) {
  if (value === null || value === undefined || value === "") return null;
  const parsed = typeof value === "number" ? value
    : Number(String(value).replace(/ /g, "").replace(/\s+/g, "").replace(",", "."));
  return Number.isFinite(parsed) && parsed >= 0 ? parsed : null;
}

function g4spRound(value, digits = 2) {
  if (value === null || !Number.isFinite(value)) return null;
  const factor = 10 ** digits;
  return Math.round(value * factor) / factor;
}

function g4spIsoDate(value) {
  const text = g4spText(value);
  let match = text.match(/^(\d{4})-(\d{2})-(\d{2})$/);
  if (!match) {
    const ru = text.match(/^(\d{2})\.(\d{2})\.(\d{4})$/);
    if (ru) match = [ru[0], ru[3], ru[2], ru[1]];
  }
  if (!match) return "";
  const date = new Date(Date.UTC(Number(match[1]), Number(match[2]) - 1, Number(match[3])));
  const iso = `${match[1]}-${match[2]}-${match[3]}`;
  return date.toISOString().slice(0, 10) === iso ? iso : "";
}

function g4spPeriodDays(start, end) {
  const from = Date.parse(start), to = Date.parse(end);
  return Number.isFinite(from) && Number.isFinite(to) && to >= from ? Math.round((to - from) / 86400000) + 1 : 0;
}

function g4spValidTimeZone(value) {
  if (!g4spText(value)) return false;
  try { new Intl.DateTimeFormat("ru", { timeZone: value }); return true; } catch { return false; }
}

// Валюта расчётов из записи Директа Gate 2 → код ISO, который требует Gate 4.
function g4spCurrencyFromGate2(workspace = state) {
  const raw = typeof g2directFieldValue === "function" ? g2directFieldValue("currency", workspace) : "";
  const text = g4spText(raw);
  if (/^[A-Z]{3}$/.test(text)) return text;
  const pairs = [[/rub|руб|₽/i, "RUB"], [/usd|доллар|\$/i, "USD"], [/eur|евро|€/i, "EUR"], [/kzt|тенге|₸/i, "KZT"],
    [/byn|белорус/i, "BYN"], [/uah|грив/i, "UAH"], [/try|лир/i, "TRY"], [/uzs|сум/i, "UZS"], [/chf|франк/i, "CHF"]];
  return pairs.find(([pattern]) => pattern.test(text))?.[1] || "";
}

function g4spCampaigns(workspace = state) {
  const g4 = workspace?.gate4Production;
  return g4?.campaigns && typeof g4.campaigns === "object" ? g4.campaigns : null;
}

function g4spRecord(key, workspace = state) {
  return g4spCampaigns(workspace)?.[key] || null;
}

function g4spApproved(record) {
  return Boolean(record?.planApprovedAt && record.tool === G4SP_TOOL && record.periodStart && record.periodEnd);
}

function g4spDraft(record, defaults) {
  const draft = record?.planDraftV1 || {};
  const approved = g4spApproved(record);
  const pick = (key, fallback) => g4spText(draft[key]) || (approved ? g4spText(record[key]) : "") || fallback;
  return {
    currency: pick("currency", defaults.currency || ""),
    timeZone: pick("timeZone", G4SP_DEFAULT_TIME_ZONE),
    conversionDefinition: pick("conversionDefinition", G4SP_DEFAULT_DEFINITION),
    attributionModel:pick("attributionModel", ""),vatMode:pick("vatMode", ""),coverage:pick("coverage", ""),
  };
}

/* ---------- Прогноз на период по уровню ---------- */

// Продуктовые расчёты Поиска читают текущий workspace (state), как и сам конструктор.
function g4spProductProposal(productId, workspace = state) {
  const d = workspace?.gate4SearchBuild?.[normalizeAspectKey(productId || "no_product")];
  if (!d) return { ready: false, missing: ["группы Поиска ещё не созданы"] };
  const period = g4sbV419Period(productId, d);
  const summary = g4sbV405LaunchSummaryData(productId, d, g4sbV407SavedDuplicateCount(productId, d));
  const totals = g4sbV419ForecastTotals(productId, d);
  const basisDays = Number(period.budgetDays) > 0 ? Number(period.budgetDays) : 30;
  const scale = (value) => Number.isFinite(value) ? value * period.days / basisDays : null;
  const groups = summary.groups || 0;
  const budgetKnown = groups > 0 && summary.budgetKnown === groups;
  const plan = {
    periodStart: period.start?.iso || "", periodEnd: period.end?.iso || "",
    impressions: g4spRound(scale(totals.impressions), 0),
    clicks: g4spRound(scale(totals.clicks), 1),
    spend: budgetKnown ? g4spRound(scale(summary.budget), 2) : null,
    conversions: summary.hasCompleteClicks ? g4spRound(summary.weekly.base * period.days / 7, 2) : null,
  };
  const source = typeof g2ypSource === "function" ? g2ypSource(productId, workspace) : null;
  const goal = source?.goal ? { entryId: source.goal.entryId || "", goalId: g4spText(source.goal.goalId), name: g4spText(source.goal.name) } : null;
  const missing = [];
  // Период по умолчанию («от сегодня») не является планом кампании и не совпадёт с отчётом Gate 4.
  if (/база текущего бюджета/.test(String(period.source || ""))) missing.push("даты начала и окончания кампании в настройках Поиска");
  if (!groups) missing.push("нет зафиксированных групп");
  if (plan.clicks === null) missing.push("прогноз кликов");
  if (plan.spend === null) missing.push("прогноз бюджета");
  return { ready: !missing.length, missing, plan, goal, periodSource: period.source || "",
    basis: { source: "gate4SearchBuild", groups, basisDays, periodDays: period.days } };
}

function g4spCompanyProposal(workspace = state) {
  const implementation = typeof g4csImplementation === "function" ? g4csImplementation(workspace) : null;
  const build = implementation && typeof g4csBuild === "function" ? g4csBuild(implementation) : null;
  if (!build || !g4csGroups(build).length) return { ready: false, missing: ["группы Поиска компании ещё не созданы"] };
  const start = g4spIsoDate(build.settings?.dateFrom), end = g4spIsoDate(build.settings?.dateTo);
  const days = g4spPeriodDays(start, end);
  const totals = g4csTotals(build);
  const scale = (value) => value === null ? null : value * days / 30;
  const plan = { periodStart: start, periodEnd: end,
    impressions: g4spRound(scale(totals.impressions), 0), clicks: g4spRound(scale(totals.clicks), 1),
    spend: g4spRound(scale(totals.budget), 2), conversions: g4spRound(scale(totals.leads), 2) };
  const goalRecord = typeof g2MetrikaCompanyGoalV374 === "function" ? g2MetrikaCompanyGoalV374(build.settings?.goalRefId, workspace) : null;
  const goal = goalRecord ? { entryId: goalRecord.entryId || "", goalId: g4spText(goalRecord.goalId), name: g4spText(goalRecord.name) } : null;
  const missing = [];
  if (!days) missing.push("период кампании (старт и окончание)");
  if (plan.clicks === null) missing.push("прогноз кликов всех групп");
  if (plan.spend === null) missing.push("прогноз бюджета всех групп");
  return { ready: !missing.length, missing, plan, goal, periodSource: "Настройки запуска кампании компании",
    basis: { source: "company-search", groups: g4csGroups(build).length, basisDays: 30, periodDays: days },
    campaignName: g4spText(implementation.name) };
}

function g4spProposal(scope, workspace = state) {
  return scope.productId ? g4spProductProposal(scope.productId, workspace) : g4spCompanyProposal(workspace);
}

function g4spFingerprint(proposal) {
  return JSON.stringify([proposal?.plan?.periodStart, proposal?.plan?.periodEnd, proposal?.plan?.impressions,
    proposal?.plan?.clicks, proposal?.plan?.spend, proposal?.plan?.conversions]);
}

/* ---------- Gate 4: кампании и связь ---------- */

function g4spGate5Campaigns(productId, workspace = state) {
  const attributed=productId?new Set(g5DirectProductItems(workspace,productId).map(item=>item.campaign.id)):null;
  return (workspace?.gate5?.campaignRegistry || []).filter((campaign) => {
    if (gate5CampaignProductIdV230(campaign) !== (productId || "")&&!attributed?.has(campaign.id)) return false;
    const platform = String(campaign?.platform || "").toLocaleLowerCase("ru-RU");
    const type = String(campaign?.type || campaign?.campaignType || "").toLocaleLowerCase("ru-RU");
    return (!platform || /яндекс|yandex/.test(platform)) && (!type || /поиск|search|епк|единая перфоманс/.test(type));
  });
}

function g4spLinkedCampaign(key, productId, workspace = state) {
  return g4spGate5Campaigns(productId, workspace).find((campaign) =>
    campaign.implementationKeysByProductV1?.[productId]?.[G4SP_TOOL] === key ||
    campaign.implementationKeysByTool?.[G4SP_TOOL] === key ||
    (!Object.hasOwn(campaign.implementationKeysByTool || {}, G4SP_TOOL) && campaign.implementationKey === key)) || null;
}

/* ---------- Утверждение ---------- */

function g4spEnsureRecord(key, scope, workspace = state) {
  const g4 = workspace.gate4Production ||= {};
  g4.campaigns = g4.campaigns && typeof g4.campaigns === "object" ? g4.campaigns : {};
  if (!g4.campaigns[key] && scope.productId && workspace === state) g4EnsureLaunchCampaigns(); // штатный писатель записей продукта
  if (!g4.campaigns[key]) {
    if (scope.productId) return null;
    g4.campaigns[key] = { decision: "", product: "", campaignName: "", objective: "", landing: "", budget: "",
      utm: "", utmTemplate: "", creative: "", launchStatus: "", notes: "", scopeV1: "company" };
  }
  return g4.campaigns[key];
}

function g4spApprove(key, scope, workspace = state) {
  const proposal = g4spProposal(scope, workspace);
  const record = g4spEnsureRecord(key, scope, workspace);
  if (!record || !proposal.ready) return { ok: false, reason: proposal.missing?.join(", ") || "нет записи кампании" };
  const context = g4spDraft(record, { currency: g4spCurrencyFromGate2(workspace) });
  if (!/^[A-Z]{3}$/.test(context.currency)) return { ok: false, reason: "валюта ISO" };
  if (!g4spValidTimeZone(context.timeZone)) return { ok: false, reason: "часовой пояс IANA" };
  if (!context.conversionDefinition) return { ok: false, reason: "определение конверсии" };
  if (g4spApproved(record)) {
    record.planHistoryV1 = Array.isArray(record.planHistoryV1) ? record.planHistoryV1 : [];
    record.planHistoryV1.push(Object.fromEntries(G4SP_PLAN_FIELDS
      .filter((field) => !["planHistoryV1", "planDraftV1"].includes(field) && Object.hasOwn(record, field))
      .map((field) => [field, structuredClone(record[field])])));
  }
  Object.assign(record, {
    tool: G4SP_TOOL, ...proposal.plan, currency: context.currency, timeZone: context.timeZone,
    conversionDefinition: context.conversionDefinition, conversionKind: "lead",
    planApprovedAt: new Date().toISOString(), planGoalV1: proposal.goal || null,
    attributionModel:context.attributionModel,vatMode:context.vatMode,coverage:context.coverage,
    ...(typeof g5DirectBusinessGoal==='function'?{businessGoalV1:g5DirectGoalSnapshot(g5DirectBusinessGoal(workspace,scope.productId))}:{}),
    planBasisV1: { ...proposal.basis, periodSource: proposal.periodSource, fingerprint: g4spFingerprint(proposal) },
  });
  if (!scope.productId && proposal.campaignName && !g4spText(record.campaignName)) record.campaignName = proposal.campaignName;
  const linked=g4spLinkedCampaign(key,scope.productId,workspace);
  if(linked&&typeof g5DirectInitialForecast==='function')g5DirectInitialForecast(key,linked,workspace);
  return { ok: true, record };
}

function g4spLink(key, scope, campaignId, workspace = state) {
  const registry = workspace?.gate5?.campaignRegistry || [];
  registry.forEach((campaign) => {
    if (campaign.id === campaignId) return;
    const scoped=campaign.implementationKeysByProductV1?.[scope.productId];
    if(scoped?.[G4SP_TOOL]===key)delete scoped[G4SP_TOOL];
    if (campaign.implementationKeysByTool?.[G4SP_TOOL] === key) delete campaign.implementationKeysByTool[G4SP_TOOL];
    // Связь только через прежнее общее поле: снимается для этого инструмента явной пустой связью,
    // само поле implementationKey и связи других инструментов сохраняются.
    else if (campaign.implementationKey === key && !Object.hasOwn(campaign.implementationKeysByTool || {}, G4SP_TOOL) &&
      gate5CampaignProductIdV230(campaign) === (scope.productId || "")) (campaign.implementationKeysByTool ||= {})[G4SP_TOOL] = "";
  });
  const target = g4spGate5Campaigns(scope.productId, workspace).find((campaign) => campaign.id === campaignId);
  if (target) {
    if(scope.productId&&gate5CampaignProductIdV230(target)!==scope.productId)
      ((target.implementationKeysByProductV1||={})[scope.productId]||={})[G4SP_TOOL]=key;
    else (target.implementationKeysByTool ||= {})[G4SP_TOOL] = key;
    if(typeof g5DirectInitialForecast==='function')g5DirectInitialForecast(key,target,workspace);
  }
}

/* ---------- Разметка блока ---------- */

function g4spFormat(value, digits = 0) {
  return value === null || value === undefined || !Number.isFinite(Number(value)) ? "—"
    : Number(value).toLocaleString("ru-RU", { maximumFractionDigits: digits });
}

function g4spPeriodLabel(start, end) {
  const label = (iso) => iso ? iso.split("-").reverse().join(".") : "—";
  return start || end ? `${label(start)} — ${label(end)}` : "—";
}

function g4spStatus(record, proposal) {
  if (!g4spApproved(record)) return { key: "not_started", label: "Не утверждён" };
  if (proposal?.ready && record.planBasisV1?.fingerprint !== g4spFingerprint(proposal))
    return { key: "in_progress", label: "Прогноз изменился после утверждения" };
  return { key: "ready", label: "Утверждён" };
}

function g4spAttrs(key, scope) {
  return `data-g4sp-key="${escapeAttr(key)}" data-g4sp-product="${escapeAttr(scope.productId || "")}"`;
}

function g4spBlockHtml(key, scope, workspace = state) {
  const record = g4spRecord(key, workspace);
  const proposal = g4spProposal(scope, workspace);
  const status = g4spStatus(record, proposal);
  const approved = g4spApproved(record);
  const draft = g4spDraft(record, { currency: g4spCurrencyFromGate2(workspace) });
  const p = proposal.plan || {};
  const linked = g4spLinkedCampaign(key, scope.productId, workspace);
  const campaigns = g4spGate5Campaigns(scope.productId, workspace);
  const contextMissing = [
    ...(/^[A-Z]{3}$/.test(draft.currency) ? [] : ["валюта ISO (RUB, USD…)"]),
    ...(g4spValidTimeZone(draft.timeZone) ? [] : ["часовой пояс IANA"]),
    ...(draft.conversionDefinition ? [] : ["определение конверсии"]),
  ];
  const contextReady = !contextMissing.length;
  const missing = [...(proposal.ready ? [] : proposal.missing || []), ...contextMissing];
  const canApprove = proposal.ready && contextReady;
  const row = (label, forecast, plan, digits = 0) => `<tr><td>${escapeHtml(label)}</td><td>${forecast}</td><td>${plan}</td></tr>`;
  const field = (name, label, value, extra = "") => `<label class="g1-field g4sp-field"><span>${escapeHtml(label)}</span><input class="g1-input" value="${escapeAttr(value)}" ${g4spAttrs(key, scope)} data-g4sp-context="${name}" ${extra}></label>`;
  const goal = approved ? record.planGoalV1 : proposal.goal;
  const history = Array.isArray(record?.planHistoryV1) ? record.planHistoryV1.length : 0;
  return `<section class="g4sp" data-g4sp-block="${escapeAttr(key)}">
    <p class="g4sp-note">Прогноз пересчитывается из групп. Утверждённый план — зафиксированный снимок прогноза на период; именно он передаётся в ${escapeHtml(guruGateLabel("gate-5"))} для сравнения с фактом. ${escapeHtml(status.label)}.</p>
    <div class="gate5-table-wrap"><table class="gate5-table g4sp-table"><thead><tr><th>Показатель</th><th>Прогноз сейчас</th><th>Утверждённый план</th></tr></thead><tbody>
      ${row("Период", escapeHtml(g4spPeriodLabel(p.periodStart, p.periodEnd)), escapeHtml(approved ? g4spPeriodLabel(record.periodStart, record.periodEnd) : "—"))}
      ${row("Показы", g4spFormat(p.impressions), approved ? g4spFormat(record.impressions) : "—")}
      ${row("Клики", g4spFormat(p.clicks), approved ? g4spFormat(record.clicks) : "—")}
      ${row("Расход", g4spFormat(p.spend), approved ? `${g4spFormat(record.spend)} ${escapeHtml(record.currency)}` : "—")}
      ${row("Конверсии", g4spFormat(p.conversions, 1), approved ? g4spFormat(record.conversions, 1) : "—")}
    </tbody></table></div>
    ${missing.length ? `<p class="g4sp-missing">Для утверждения не хватает: ${escapeHtml(missing.join(", "))}</p>` : ""}
    <div class="g4sp-grid">
      ${field("currency", `Валюта ISO (из ${guruGateLabel("gate-2")} · Директ)`, draft.currency, 'maxlength="3" placeholder="RUB"')}
      <label class="g1-field g4sp-field"><span>Часовой пояс IANA</span><select class="g1-input" ${g4spAttrs(key, scope)} data-g4sp-context="timeZone">${[...new Set([draft.timeZone, ...G4SP_TIME_ZONES])].filter(Boolean).map((zone) => `<option value="${escapeAttr(zone)}"${zone === draft.timeZone ? " selected" : ""}>${escapeHtml(zone)}</option>`).join("")}</select></label>
      ${field("conversionDefinition", "Определение конверсии (как столбец в отчёте)", draft.conversionDefinition)}
      ${field("attributionModel", "Модель атрибуции", draft.attributionModel)}
      ${field("vatMode", "Режим НДС", draft.vatMode)}
      ${field("coverage", "Охват для сверки с фактом", draft.coverage)}
    </div>
    <p class="g4sp-note">Цель Метрики: ${escapeHtml(goal?.name ? `${goal.name}${goal.goalId ? ` · ID ${goal.goalId}` : ""}` : "не выбрана")}. Gate 4 сравнивает план с фактом только при совпадении периода, валюты, часового пояса и определения конверсии с отчётом.</p>
    <div class="g4sp-actions">
      <button type="button" class="small-btn" ${g4spAttrs(key, scope)} data-g4sp-approve ${canApprove ? "" : "disabled"}>${approved ? "Утвердить заново" : "Утвердить план"}</button>
      ${approved ? `<small>Утверждён ${escapeHtml(new Date(record.planApprovedAt).toLocaleString("ru-RU"))}${history ? ` · предыдущих версий: ${history}` : ""}</small>` : ""}
    </div>
    <label class="g1-field g4sp-field"><span>Кампания ${escapeHtml(guruGateLabel("gate-5"))} для сравнения</span><select class="g1-input" ${g4spAttrs(key, scope)} data-g4sp-link>
      <option value="">${campaigns.length ? "Связь не подтверждена" : "Нет поисковых кампаний этого уровня в реестре"}</option>
      ${campaigns.map((campaign) => `<option value="${escapeAttr(campaign.id)}"${campaign.id === linked?.id ? " selected" : ""}>${escapeHtml([campaign.name, campaign.cabinetId ? `ID ${campaign.cabinetId}` : ""].filter(Boolean).join(" · ") || campaign.id)}</option>`).join("")}
    </select></label>
    ${linked?g5DirectLinkedTasksHtml(action=>action.context.tool===G4SP_TOOL&&action.context.campaignId===linked.id):''}
  </section>`;
}

function g4spPlanMeta(key, scope) {
  return g4spStatus(g4spRecord(key), g4spProposal(scope)).label;
}

/* ---------- Продукт: шаг «3 · Утверждённый план» в карточке Поиска ---------- */

const __g4spPrevSearchChannelHtml = g4sbSearchChannelCardHtml;
g4sbSearchChannelCardHtml = function (channel, campaign, index, product) {
  const html = __g4spPrevSearchChannelHtml.apply(this, arguments);
  if (!g4IsYandexSearchChannel(channel) || !html.includes('data-g4sb-step="launch"') || html.includes("data-g4sp-block")) return html;
  const marker = "</div>\n  </article>";
  const at = html.lastIndexOf(marker);
  if (at < 0) return html;
  const key = g4CampaignStateKey(product, channel.key);
  const scope = { productId: String(product || "") };
  const d = state?.gate4SearchBuild?.[normalizeAspectKey(product || "no_product")];
  const open = Boolean(d?.searchStepOpen?.plan);
  const step = g4sbStepHtml(product, "3", `Утверждённый план → ${guruGateLabel("gate-5")}`, g4spPlanMeta(key, scope), "plan",
    open, open ? g4spBlockHtml(key, scope) : "");
  return `${html.slice(0, at)}${step}\n    ${html.slice(at)}`;
};

/* ---------- Gate 4: контекст отчёта из утверждённого плана ---------- */

function g4spImportPlans(evaluation, workspace = state) {
  const productId = evaluation?.scope === "product" ? g4spText(evaluation.productId) : "";
  return Object.entries(g4spCampaigns(workspace) || {}).filter(([, record]) =>
    g4spApproved(record) && record.tool === evaluation?.tool && g4spText(record.product) === productId);
}

if (typeof renderGate5YandexImport === "function") {
  const __g4spPrevImportHtml = renderGate5YandexImport;
  renderGate5YandexImport = function () {
    const html = __g4spPrevImportHtml.apply(this, arguments);
    const evaluation = typeof g5YandexPendingImport !== "undefined" ? g5YandexPendingImport?.evaluationV1 : null;
    if (!evaluation || !html.includes("data-g5-eval-meta")) return html;
    const plans = g4spImportPlans(evaluation);
    if (!plans.length) return html;
    const buttons = plans.map(([key, record]) => `<button type="button" class="small-btn" data-g4sp-import-context="${escapeAttr(key)}">${escapeHtml(record.campaignName || "План Поиска")} · ${escapeHtml(g4spPeriodLabel(record.periodStart, record.periodEnd))}</button>`).join(" ");
    return `${html}<div class="g4sp-import" data-g4sp-import>
      <p class="g4sp-note">Утверждённый план ${escapeHtml(guruGateLabel("gate-4"))} для этого инструмента: подставьте валюту, часовой пояс и определение конверсии, затем сверьте их с отчётом и подтвердите импорт.</p>${buttons}</div>`;
  };
}

/* ---------- События ---------- */

function g4spLocked() {
  return typeof megaPlatformDeleteWritesLockedV1 !== "undefined" && megaPlatformDeleteWritesLockedV1.has(activeProjectId);
}

function g4spSave() {
  if (typeof nowGuideMarkWorkspaceChanged === "function") nowGuideMarkWorkspaceChanged();
  if (typeof flashSaving === "function") flashSaving();
  guruQueueWorkspaceSave({ workspace: state, projectId: activeProjectId, durable: true });
}

function g4spRefresh(control) {
  const block = control.closest("[data-g4sp-block]");
  const key = control.dataset.g4spKey, scope = { productId: control.dataset.g4spProduct || "" };
  if (block) {
    const template = document.createElement("template");
    template.innerHTML = g4spBlockHtml(key, scope);
    block.replaceWith(template.content.firstElementChild);
  }
  if (scope.productId) {
    const meta = document.querySelector(`[data-g4sb-product="${CSS.escape(scope.productId)}"] [data-g4sb-step-meta="plan"]`) ||
      document.querySelector(`[data-g4sb-step-meta="plan"]`);
    if (meta) meta.textContent = g4spPlanMeta(key, scope);
  } else if (typeof g4csImplementation === "function" && g4csImplementation()) {
    g4csRerender(g4csImplementation());
  }
}

document.addEventListener("change", (event) => {
  const control = event.target;
  if (!control?.dataset || g4spLocked()) return;
  if (control.dataset.g4spContext !== undefined) {
    const scope = { productId: control.dataset.g4spProduct || "" };
    const record = g4spEnsureRecord(control.dataset.g4spKey, scope);
    if (!record) return;
    record.planDraftV1 = { ...(record.planDraftV1 || {}), [control.dataset.g4spContext]:
      control.dataset.g4spContext === "currency" ? g4spText(control.value).toUpperCase() : g4spText(control.value) };
    g4spSave();
    g4spRefresh(control);
    return;
  }
  if (control.dataset.g4spLink !== undefined) {
    g4spLink(control.dataset.g4spKey, { productId: control.dataset.g4spProduct || "" }, control.value);
    g4spSave();
    g4spRefresh(control);
  }
});

document.addEventListener("click", (event) => {
  const approve = event.target?.closest?.("[data-g4sp-approve]");
  if (approve && !g4spLocked()) {
    event.preventDefault();
    const result = g4spApprove(approve.dataset.g4spKey, { productId: approve.dataset.g4spProduct || "" });
    if (!result.ok) return;
    g4spSave();
    g4spRefresh(approve);
    return;
  }
  const fill = event.target?.closest?.("[data-g4sp-import-context]");
  if (!fill) return;
  const record = g4spRecord(fill.dataset.g4spImportContext);
  if (!g4spApproved(record)) return;
  const root = fill.closest("[data-g4sp-import]")?.parentElement || document;
  [["currency", record.currency], ["timeZone", record.timeZone], ["conversionDefinition", record.conversionDefinition]]
    .forEach(([name, value]) => {
      const input = root.querySelector(`[data-g5-eval-meta="${name}"]`) || document.querySelector(`[data-g5-eval-meta="${name}"]`);
      if (!input) return;
      input.value = value;
      input.dispatchEvent(new Event("input", { bubbles: true }));
    });
  fill.textContent = "Подставлено · проверьте и подтвердите импорт";
});

/* ---------- Gate 1 → Gate 3 · продукт без категории ----------
   Gate 1 хранит семантику и метрики фраз продукта внутри строки его категории
   (painV130.productMaps). Для продукта с категорией запись создаётся
   существующим кодом при чтении. У продукта без категории записи быть не
   может, поэтому группы Поиска недоступны обоснованно. Прежнее сообщение
   утверждало, что фраз нет, даже когда подтверждённые фразы есть. Здесь
   показывается фактическая причина и путь к её устранению; данные не
   меняются. */
function g4spUncategorizedNotice(productId, workspace = state) {
  const product = guruV194Product(g4spText(productId), workspace);
  if (!product || g4spText(product.categoryId)) return "";
  const phrases = guruGate1FinalConfirmedV259(product, workspace).length;
  if (!phrases) return "";
  return `Подтверждённые фразы продукта есть (${phrases}), но продукт не отнесён к категории. ${guruGateLabel("gate-1")} хранит семантику и метрики фраз продукта внутри его категории, поэтому группы Поиска станут доступны после назначения категории.`;
}

function g5DirectChannelRecommendations(productId,tool,key){
  if(!productId)return '';
  const scoped=state.gate5?.iterations||[];
  const items=scoped.filter(row=>row.product_id===productId&&row.evaluationAction?.context?.tool===tool&&
    state.gate5?.campaignRegistry?.some(c=>c.id===row.campaignId&&
      (c.implementationKeysByProductV1?.[productId]?.[tool]||c.implementationKeysByTool?.[tool])===key));
  return items.length?'<details class="g2u-related" data-g5-direct-channel-tasks="'+tool+
    '"><summary>Рекомендации из Gate 4 · '+items.length+'</summary>'+
    items.map(row=>'<p>'+escapeHtml(row.changeType+' · '+row.status)+' <button type="button" class="g8-link" data-g5-direct-review="'+
      escapeAttr(row.id)+'">Открыть решение и источник</button></p>').join('')+'</details>':'';
}
function g5DirectAppendChannelRecommendations(html,productId,tool,key){
  const recommendations=g5DirectChannelRecommendations(productId,tool,key);
  const articleEnd=html.lastIndexOf('</article>');
  const end=html.lastIndexOf('</div>',articleEnd);
  return recommendations&&html.includes('g1-card-body')&&end>=0?html.slice(0,end)+recommendations+html.slice(end):html;
}
if(typeof g4RsyaChannelCardV289==='function'){
  const previous=g4RsyaChannelCardV289;
  g4RsyaChannelCardV289=function(channel,campaign,index,product){
    const html=previous.apply(this,arguments);
    return product?g5DirectAppendChannelRecommendations(html,product,'yandex_rsya',g4CampaignStateKey(product,channel.key)):html;
  };
}
const __g4spPrevSearchCardNotice = g4sbSearchChannelCardHtml;
g4sbSearchChannelCardHtml = function (channel, campaign, index, product) {
  const html = __g4spPrevSearchCardNotice.apply(this, arguments);
  const marker = /В Gate \d+ пока нет заполненной семантики \(сегменты, JTBD, фразы\)[^<]*/;
  const recommendations=result=>product?g5DirectAppendChannelRecommendations(result,product,'yandex_search',g4CampaignStateKey(product,channel.key)):result;
  if (!marker.test(html)) return recommendations(html);
  const notice = g4spUncategorizedNotice(product);
  if (!notice) return recommendations(html);
  const link = typeof g4Gate3MapTargetLinkV290 === "function"
    ? ` ${g4Gate3MapTargetLinkV290({ gateId: "gate-1", productId: String(product || "") }, `Открыть ${guruGateLabel("gate-1")} · категория`)}` : "";
  return recommendations(html.replace(marker, `${escapeHtml(notice)}${link}`));
};

/* ---------- Gate 1 → Gate 3 · фразы групп в режиме чтения 5A ----------
   Фразы и метрики групп Поиска — служебные неперечисляемые поля
   (g4sbV566RuntimePhraseField): проекция Gate 1 только в памяти, в данные не
   сохраняется. Режим чтения 5A (g4FiveReadViewV523) рисует карточку по
   structuredClone(state), который такие поля не копирует, поэтому при первом
   раскрытии «Яндекс Директ / Поиск» сводка, запуск и план видели группы без
   фраз («Бюджет —»). Клон получает копии этих полей того же вида; исходные
   объекты и сохраняемые данные не меняются. */
const G4SP_RUNTIME_PHRASE_FIELDS = Object.freeze(["demandRows", "keywordRows", "forecastBaselineRows", "phraseSelection", "extraPhrases"]);

function g4spCopyRuntimePhraseFields(source, target) {
  if (!source || !target || typeof source !== "object" || typeof target !== "object" || source === target) return;
  G4SP_RUNTIME_PHRASE_FIELDS.forEach((field) => {
    const descriptor = Object.getOwnPropertyDescriptor(source, field);
    if (!descriptor || descriptor.enumerable || Object.hasOwn(target, field)) return;
    let value = structuredClone(source[field]);
    Object.defineProperty(target, field, { configurable: true, enumerable: false, get() { return value; }, set(next) { value = next; } });
  });
}

if (typeof g4FiveReadViewV523 === "function") {
  const __g4spPrevReadView = g4FiveReadViewV523;
  g4FiveReadViewV523 = function (render) {
    const live = state;
    return __g4spPrevReadView.call(this, () => {
      if (state && live && state !== live) {
        Object.entries(live.gate4SearchBuild || {}).forEach(([key, build]) => {
          const copy = state.gate4SearchBuild?.[key];
          if (!build || !copy) return;
          (Array.isArray(build.groupRows) ? build.groupRows : []).forEach((row, index) => g4spCopyRuntimePhraseFields(row, copy.groupRows?.[index]));
          (Array.isArray(build.clusters) ? build.clusters : []).forEach((row, index) => g4spCopyRuntimePhraseFields(row, copy.clusters?.[index]));
          g4spCopyRuntimePhraseFields(build.clusterDraft, copy.clusterDraft);
          Object.entries(build.jtbdDraftsV388 || {}).forEach(([draftKey, draft]) => g4spCopyRuntimePhraseFields(draft, copy.jtbdDraftsV388?.[draftKey]));
        });
      }
      return render();
    });
  };
}

/* ---------- Gate 3 · бюджет «за период» в сводке продукта ----------
   Прогноз групп считается на базу budgetDays (по умолчанию 30 дней), а строка
   сводки подписывала его как бюджет периода. Для этой строки бюджет
   пересчитывается так же, как утверждённый план (× дни периода / дни базы);
   данные и прочие расчёты сводки не меняются. */
if (typeof g4sbV419DirectMetricsHtml === "function") {
  const __g4spPrevDirectMetricsHtml = g4sbV419DirectMetricsHtml;
  g4sbV419DirectMetricsHtml = function (summary, period, model) {
    const basis = Number(period?.budgetDays) > 0 ? Number(period.budgetDays) : 30;
    const days = Number(period?.days) > 0 ? Number(period.days) : basis;
    const scaled = summary && Number.isFinite(summary.budget) && days !== basis
      ? { ...summary, budget: Math.round(summary.budget * days / basis * 100) / 100 } : summary;
    return __g4spPrevDirectMetricsHtml.call(this, scaled, period, model);
  };
}

const g5DirectCalendarSources=g6CalendarSourceEntries;
g6CalendarSourceEntries=function(workspace,scopeOwner){
  const rows=g5DirectCalendarSources(workspace,scopeOwner);
  for(const task of workspace.gate7Journal?.tasks||[]){
    const link=task.directControlV1;
    if(!link||!g6CalendarDate(task.date))continue;
    const cycle=g5DirectCycles(workspace,task.campaign_id).find(item=>item.id===link.cycleId);
    if(!cycle)continue;
    const productId=g5DirectControlOwner(cycle,workspace);
    if(scopeOwner!==undefined&&(productId||"")!==scopeOwner)continue;
    rows.push({id:g5DirectCalendarEvent(task.id),taskId:task.id,title:task.task,date:task.date,
      tool:'yandex_direct',type:'internal',productIds:productId?[productId]:[],status:task.status==='ready'?'done':task.status==='in_progress'?'working':'planned',
      legacy:true,originLabel:link.phase,details:[task.readinessCriterion,link.nextAction].filter(Boolean).join(' '),
      directCycleId:cycle.id});
  }
  return rows;
};
const g5DirectCalendarLinks=g6CalendarLinks;
g6CalendarLinks=function(row,date,view,products){
  return row.directCycleId?'<button type="button" class="g8-link" data-g5-direct-cycle-source="'+
    escapeAttr(row.directCycleId)+'" data-g5-direct-product="'+escapeAttr(row.productIds?.[0]||'')+'">Открыть цикл и отчёты в Gate 4 →</button>':g5DirectCalendarLinks(row,date,view,products);
};

const g5DirectReportEvents=g7ReportEvents;
g7ReportEvents=function(productId,tasks,forecasts,scopeKey,importRows){
  const events=g5DirectReportEvents(productId,tasks,forecasts,scopeKey,importRows);
  const own=g5DirectCycles(state).flatMap(cycle=>cycle.actions.filter(row=>!productId||row.product_id===productId||
      !row.product_id&&g5DirectCanUseCycle(cycle,productId))
    .map(row=>({row,cycle})));
  const ids=new Set(own.map(({row})=>row.id));
  const result=new Map();
  for(const {row,cycle} of own){
    g7ReportRecordEvent(result,row.createdAt,'gate-5',row.id,'Принята рекомендация Директа','',row.changeType);
    g7ReportRecordEvent(result,row.implementedAt,'gate-5',row.id,'Выполнено изменение Директа','',row.changeType);
    if(row.resultV1)g7ReportRecordEvent(result,cycle.completedAt,'gate-5',row.id,
      'Проверен результат изменения Директа',row.changeType,g5DirectOutcome(row.resultV1));
  }
  return [...events.filter(row=>row.gate!=='gate-5'||!ids.has(row.ref)),...result.values()]
    .sort((a,b)=>String(b.at).localeCompare(String(a.at)));
};

const g5DirectReportHistory=g7ReportHistoryHtml;
g7ReportHistoryHtml=function(report){
  const cycles=g5DirectCycles(state);
  const own=cycles.flatMap(cycle=>{
    const actions=report.productId?cycle.actions.filter(row=>row.product_id===report.productId||
      !row.product_id&&g5DirectCanUseCycle(cycle,report.productId)):cycle.actions;
    return actions.length?[{...cycle,actions}]:[];
  });
  const iterationIds=new Set(own.flatMap(cycle=>cycle.actions.map(row=>row.id)));
  const base=g5DirectReportHistory({...report,events:report.events.filter(row=>row.gate!=='gate-5'||!iterationIds.has(row.ref))});
  if(!own.length)return base;
  return base+'<details class="g2u-related"><summary>Циклы оптимизации Яндекс Директа</summary>'+
    own.slice().reverse().map(cycle=>'<article data-g5-direct-report-cycle="'+escapeAttr(cycle.id)+'"><h5>'+
      escapeHtml((state.gate5.campaignRegistry.find(row=>row.id===cycle.campaignId)?.name||cycle.campaignId)+' · цикл '+cycle.number)+'</h5>'+
      cycle.actions.map(item=>'<p>'+escapeHtml(item.changeType)+' · решение '+escapeHtml(item.createdAt.slice(0,10))+
        (item.implementedAt?' · выполнено '+escapeHtml(item.implementedAt.slice(0,10)):'')+
        (item.resultV1?' · '+escapeHtml(g5DirectOutcome(item.resultV1)):'')+'</p>').join('')+
      (cycle.completedAt?'<p>'+escapeHtml(cycle.completedAt.slice(0,10))+(report.productId?'':' · '+escapeHtml(cycle.closureReason))+'</p>':'')+
      '<button type="button" class="g8-link" data-g5-direct-cycle-source="'+escapeAttr(cycle.id)+'" data-g5-direct-product="'+escapeAttr(report.productId||'')+'">К источникам цикла в Gate 4</button></article>'
    ).join('')+'</details>';
};


// Search reports are a view of canonical Direct imports, not a second store.
const G5_SEARCH_TOOLS=Object.freeze({
  queries:{title:'Поисковые запросы',template:'GURU · 01 · Поиск · Поисковые запросы',purpose:'Запросы пользователей, ключевые и минус-фразы.'},
  search:{title:'Эффективность',template:'GURU · 02 · Поиск · Эффективность',purpose:'Трафик, расходы и измеримые результаты Поиска.'},
});
const G5_SEARCH_METRICS={impressions:'Показы',clicks:'Клики',spend:'Расход',ctr:'CTR',cpc:'CPC',conversions:'Конверсии',cr:'CR',cpa:'CPA',bounceRate:'Отказы',directRevenue:'Доход по атрибуции Директа',directOrders:'Заказы по отчёту Директа',directProfit:'Прибыль по отчёту Директа',directRoi:'ROI по отчёту Директа',directDrr:'ДРР по отчёту Директа'};
const G5_SEARCH_ADDITIVE=['impressions','clicks','spend','conversions','directRevenue','directOrders','directProfit'];
const G5_SEARCH_RATES=new Set(['ctr','cr','bounceRate','directRoi','directDrr']);
const G5_SEARCH_MONEY=new Set(['spend','cpc','cpa','directRevenue','directProfit']);
const g5SearchSessions=new WeakMap(),g5SearchWriting=new WeakSet();

function g5SearchPlacement(report,payload){
  const selection=/^(?:только )?поиск(?:овые площадки)?$/iu;
  const nonSearch=/(?:рся|rsya|рекламн\S* сет[ьи]|все площадки|смешан|не поиск|карты|поиск\s*и\s*[а-я])/iu;
  const placement=/^(?:тип площадки|тип места показа|место показа|placement type|network)$/iu;
  const values=payload.records.flatMap(row=>Object.entries(row.sourceFields||{}).filter(([key,value])=>
    placement.test(g5EvalText(key))&&g5EvalText(value)).map(([,value])=>g5EvalText(value)));
  const relevant=report.preamble.flat().map(g5EvalText).filter(value=>/тип площадки|место показа|площадки\s*:/iu.test(value));
  const filters=relevant.map(line=>line.match(/(?:тип площадки|место показа|площадки)\s*[:=]\s*([^;,]+)/iu)?.[1]?.trim()||'');
  if(['rsya','sites'].includes(report.kind)||payload.evaluationV1?.detectedTool==='yandex_rsya'||
      [...values,...relevant,report.coverage,report.title].some(value=>nonSearch.test(value))||
      values.some(value=>!selection.test(value))||filters.some(value=>value&&!selection.test(value)))return 'rejected';
  const complete=payload.records.length>0&&payload.records.every(row=>Object.entries(row.sourceFields||{}).some(([key,value])=>placement.test(g5EvalText(key))&&selection.test(g5EvalText(value))));
  return complete||filters.some(value=>selection.test(value))?'xlsx':'confirmation';
}

function g5SearchPrepare(fileName,sheets,kind){
  const payload=g5EvalParse(fileName,sheets), report=payload.directReportV1, meta=payload.evaluationV1;
  if(!report)throw Error('Не распознана шапка XLSX из Яндекс Директа.');
  const proof=g5SearchPlacement(report,payload);
  if(proof==='rejected')throw Error('Файл содержит неподтверждённое или отличное от Поиска место показа. Выгрузите шаблон с фильтром «Тип площадки → Поиск».');
  const actual=payload.type==='query'?'queries':payload.type==='perf'?'search':'';
  if(!actual)throw Error('Загрузите один из двух XLSX-шаблонов Поиска.');
  if(actual!==kind)throw Error('Загрузите файл в инструмент «'+G5_SEARCH_TOOLS[actual].title+'».');
  if(payload.errors.length)throw Error(payload.errors.join(' · '));
  if(!meta.accountId)throw Error('В XLSX не найден логин или ID кабинета.');
  const external=g5EvalEntityIds(payload);
  if(external.length!==1||!/^\d+$/.test(external[0]))throw Error('В XLSX должен быть один подтверждённый ID кампании.');
  const namedPeriod=payload.sourceColumns.some(header=>/^(?:период с|periodstart|period start|дата начала|начало периода)$/iu.test(g5EvalText(header)))&&
    payload.sourceColumns.some(header=>/^(?:период по|periodend|period end|дата окончания|конец периода)$/iu.test(g5EvalText(header)));
  if(!(report.from&&report.to||namedPeriod||payload.records.every(row=>row.date))||
      !meta.periodStart||!meta.periodEnd||meta.periodStart>meta.periodEnd)throw Error('Не найден корректный отчётный период в XLSX.');
  if(payload.records.some(row=>[row.campaignId,row.groupId,row.adId].some(id=>id&&!/^\d+$/.test(id))))
    throw Error('В XLSX есть ID кампании, группы или объявления в нецелочисленном формате.');
  if(report.totals.length>1)throw Error('В XLSX несколько строк «Итого». Выгрузите одну кампанию за один период.');
  // Confirming a template establishes placement, not missing conversion/VAT definitions or arbitrary filters.
  payload.searchTemplateV1={proof,kind};
  report.kind=kind;
  meta.tool='yandex_search';
  meta.detectedTool='yandex_search';
  meta.scope='company';
  meta.directCompanyAnalysis=true;
  return payload;
}

function g5SearchOwnership(g5,campaign,account,extraRows=[]){
  const ownerIds=new Set([campaign?.productId,campaign?.product_id].filter(Boolean));
  const groups=new Map(),ads=new Map(),observedGroups=new Map();
  const add=(map,id,owners)=>{
    if(!id||!owners.length)return;
    const set=map.get(id)||new Set();
    for(const owner of owners){set.add(owner);ownerIds.add(owner);}
    map.set(id,set);
  };
  const record=(row,group,ad)=>{
    const owners=[row.productId,row.product_id].filter(Boolean);
    for(const id of owners)ownerIds.add(id);
    add(observedGroups,group,owners);
    if(ad)add(ads,g5EvalStable([group,ad]),owners);
    else add(groups,group,owners);
  };
  for(const rows of Object.values(g5.reports||{}))for(const row of rows)
    if(campaign&&row.campaignInternalId===campaign.id&&(!row.evaluation?.accountId||row.evaluation.accountId===account))
      record(row,row.groupId,row.adId);
  for(const doc of g5.yandexDirect?.imports||[])for(const rows of Object.values(doc.previousData?.reports||{}))for(const row of rows)
    if(campaign&&row.campaignInternalId===campaign.id&&doc.evaluation?.accountId===account)record(row,row.groupId,row.adId);
  for(const row of extraRows)record(row,row.groupId,row.adId);
  for(const list of [g5.setup?.groups,g5.setup?.ads,g5.yandexDirect?.groups,g5.yandexDirect?.ads])
    for(const row of Object.values(list||{})){
      const knownAccount=row.accountId||row.sourceAccountId||row.evaluation?.accountId;
      if(!campaign||!(row.campaignInternalId===campaign.id||knownAccount===account&&
          String(row.campaignId)===campaign.cabinetId))continue;
      const isAd=list===g5.setup?.ads||list===g5.yandexDirect?.ads;
      const group=String(row.groupId||(!isAd&&row.id)||''),ad=isAd?String(row.adId||row.id||''):'';
      if(isAd){
        const owners=[row.productId,row.product_id].filter(Boolean);
        add(ads,ad?g5EvalStable([group,ad]):'',owners);
        add(observedGroups,group,owners);
        // An ad assignment alone is not proof of ownership of other ads in its group.
      }else record(row,group,ad);
    }
  const registered=gate5CampaignProductIdV230(campaign||{});
  return row=>{
    const ids=[...new Set([row.product_id,row.productId].filter(Boolean))];
    if(ids.length)return ids.length===1?ids[0]:'';
    const ad=row.adId&&ads.get(g5EvalStable([row.groupId,row.adId]));
    if(ad?.size)return ad.size===1?[...ad][0]:'';
    const group=row.groupId&&groups.get(row.groupId);
    if(group?.size){
      const recorded=observedGroups.get(row.groupId);
      return group.size===1&&(!recorded||recorded.size===1&&recorded.has([...group][0]))?[...group][0]:'';
    }
    return ownerIds.size===1&&ownerIds.has(registered)?registered:'';
  };
}

function g5SearchCampaign(g5,external,account){
  const matches=(g5.campaignRegistry||[]).filter(row=>String(row.cabinetId)===external&&
    row.evaluation?.accountId===account&&g5EvalFamily(row.evaluation.tool)==='yandex_direct');
  return matches.length===1?matches[0]:null;
}
function g5SearchCommitBatch(workspace,payloads,productId,confirmation,mappings={},revisionConfirmed=false){
  const shadow={...workspace};
  for(const entry of payloads){
    const p={...entry.payload,searchTemplateV1:{...entry.payload.searchTemplateV1,revisionConfirmed},
      evaluationV1:{...entry.payload.evaluationV1,campaignMappings:{...mappings}}};
    const c=p.evaluationV1, external=p.records[0].campaignId;
    const kind=p.searchTemplateV1.kind, g5=shadow.gate5||{};
    if(p.searchTemplateV1.proof!=='xlsx'&&!confirmation)throw Error('Подтвердите шаблон и фильтр «Поиск».');
    Object.assign(c,{confirmed:true});
    const old=(g5.campaignRegistry||[]).find(row=>!row.sourceKey&&row.id===mappings[external]&&row.cabinetId===external);
    const campaign=g5SearchCampaign(g5,external,c.accountId)||old;
    const ownership=productId?g5SearchOwnership(g5,campaign,c.accountId,p.records):null;
    if(ownership&&!p.records.some(row=>ownership(row)===productId))
      throw Error('Нет подтверждённой связи с продуктом по ID кампании, группы, объявления или product_id. Загрузите файл на уровне компании.');
    // Preserve revisions independently for genuinely different settings. The placement
    // confirmation is kept separately from coverage needed for comparability.
    const normalized=[...p.records].sort((a,b)=>a.sourceRow-b.sourceRow);
    const peers=(g5.yandexDirect?.imports||[]).filter(doc=>doc.searchTemplateV1?.kind===kind&&doc.entityIds?.length===1&&
      doc.entityIds[0]===external&&doc.evaluationKey===g5EvalImportKey(p));
    if(peers.some(doc=>doc.originalXlsxV1?.digest===entry.digest&&entry.digest||
      JSON.stringify(doc.sourceRecords)===JSON.stringify(normalized)&&
      JSON.stringify(doc.directReportV1)===JSON.stringify(p.directReportV1)))continue;
    const result=g5EvalImport(p,'update',shadow);
    if(!result.skipped){
      const doc=shadow.gate5.yandexDirect.imports.find(row=>row.id===result.importId);
      doc.searchTemplateV1={kind,placement:p.searchTemplateV1.proof==='xlsx'?'xlsx':'confirmed-template',template:G5_SEARCH_TOOLS[kind].template};
      doc.originalXlsxV1={base64:entry.base64,digest:entry.digest,uploadProductId:productId,
        singleWorksheet:entry.singleWorksheet===true};
    }
  }
  return shadow.gate5;
}

// A report and its source must be written together. Never publish an optimistic
// workspace if IDB/localStorage rejected the exact revision.
async function g5SearchPersist(workspace,projectId,prepare){
  const current=()=>state===workspace&&activeProjectId===projectId&&activeGateId==='gate-5';
  if(!current()||g5SearchWriting.has(workspace))throw Error('Контекст изменился или запись уже выполняется.');
  g5SearchWriting.add(workspace);
  try{
    return await g6CalendarWithLock(projectId,async()=>{
      if(guruWorkspaceIdbWrites.has(projectId))await guruWorkspaceIdbWrites.get(projectId).catch(()=>false);
      const expected=await g6CalendarReadStored(projectId), base=g6CalendarWorkspaceBasis.get(workspace);
      const message='Проект изменился в другой вкладке. Откройте актуальную версию.';
      const rejectConflict=()=>{
        g6CalendarWriteConflicts.add(workspace);
        if(current())els.saveStatus.textContent=message;
        return false;
      };
      if(!current())throw Error('Вы покинули исходный инструмент. Изменение не сохранено.');
      if(g6CalendarWriteConflicts.has(workspace)||g6CalendarUnconfirmed.has(workspace)||
         (typeof base==='string'?base!==expected.raw:g6CalendarStoredAhead(JSON.parse(expected.raw),workspace))){
        if(!g6CalendarUnconfirmed.has(workspace))rejectConflict();
        throw Error(g6CalendarUnconfirmed.has(workspace)?'Сначала завершите подтверждение записи календаря.':message);
      }
      const patch=prepare(workspace);
      if(!patch)return false;
      const saved=await guruCommitWorkspacePatch({workspace,projectId,expected,rejectConflict,
        snapshot:value=>({...value,gate5:patch(value.gate5)}),
        publish(){workspace.gate5=patch(workspace.gate5);},
      });
      if(!saved)throw Error(g6CalendarWriteConflicts.has(workspace)?message:'Хранилище не подтвердило запись. Предыдущие данные сохранены.');
      if(workspace===state)guruInvalidateGateViewCache();
      return true;
    });
  }finally{g5SearchWriting.delete(workspace);}
}

// The API is another import source, not a second analytics interface.
function g5AcceptPassportDirect(workspace,slice,account) {
  const shadow={...workspace};
  const errors=[], source=slice.details||{}, period=slice.period, resource=slice.resource;
  if(!account || ![resource.id,resource.account].includes(String(account).toLowerCase()))return {gate5:workspace.gate5,errors:['account mismatch']};
  const reports = [
    ['search','perf',source.perf?.filter(row=>row[4]==='SEARCH')],
    ['rsya','placement',source.perf?.filter(row=>row[4]==='AD_NETWORK')],
    ['queries','query',source.queries],
  ];
  for(const [kind,type,input]of reports){
    const groups=new Map();
    for(const row of input||[]){
      if(!groups.has(row[0]))groups.set(row[0],[]);
      groups.get(row[0]).push(row);
    }
    for(const [external,rows]of groups){
      const g5=shadow.gate5||{};
      const campaign=g5SearchCampaign(g5,external,account);
      if(!campaign?.sourceKey){errors.push(external);continue;}
      const docs=g5.yandexDirect?.imports||[];
      const samePeriod=doc=>doc.evaluation?.accountId===account&&doc.evaluation.periodStart===period.start&&
        doc.evaluation.periodEnd===period.end&&doc.directReportV1?.kind===kind&&doc.entityIds?.includes(external);
      if(docs.some(doc=>!doc.supersededBy&&samePeriod(doc)&&doc.passportApiV1?.revision===slice.revision))continue;
      const tool=kind==='rsya'?'yandex_rsya':'yandex_search';
      const fields=kind==='queries'?['CampaignId','AdGroupId','Query']:['CampaignId','AdGroupId','AdId','AdNetworkType'];
      const metrics=['Impressions','Clicks','Cost','Conversions'];
      const evaluationV1={tool,detectedTool:tool,accountId:account,currency:resource.currency,timeZone:slice.method.zone,
        scope:'company',companyId:workspace.project?.id,confirmed:true,directCompanyAnalysis:true,
        periodStart:period.start,periodEnd:period.end,vatMode:'excluded',
        // No "same methodology" claim for totals/placement or conversions.
        coverage:'direct-api:'+kind,conversionDefinition:'Директ · цели кабинета, без сопоставления с заявками и продажами'};
      const records=rows.map((row,index)=>{
        const [campaignId,campaignName,groupId,adId,placement,query,impressions,clicks,spend,conversions]=row;
        const values=kind==='queries'?[campaignId,groupId,query]:[campaignId,groupId,adId,placement];
        const sourceFields=Object.fromEntries([...fields,...metrics].map((key,i)=>[key,[...values,impressions,clicks,spend,conversions][i]??'']));
        return {...Object.fromEntries(Object.keys(G5_EVAL_METRICS).map(key=>[key,null])),
          campaignId,campaignName,groupId,adId,query,sourceRow:index+1,sourceFields,dimensions:{placement},impressions,clicks,spend,conversions,
          directRevenue:null,date:'',productId:'',conversionRate:null};
      });
      const directReportV1={kind,login:account,from:period.start,to:period.end,currency:resource.currency,
        dimensions:fields,catalogRows:[],totals:[],headers:[...fields,...metrics],
        title:'API Яндекс Директа · '+({search:'Эффективность',queries:'Поисковые запросы',rsya:'РСЯ'})[kind],
        coverage:evaluationV1.coverage, filters:[], selection:[],notes:[]};
      const payload={fileName:directReportV1.title,type,records,errors:[],sourceColumns:[...fields,...metrics],
        evaluationV1,directReportV1,searchTemplateV1:{kind,proof:'api',revisionConfirmed:true}};
      try {
        const result=g5EvalImport(payload,'update',shadow);
        if(!result.skipped){
          const doc=shadow.gate5.yandexDirect.imports.find(row=>row.id===result.importId);
          doc.searchTemplateV1={kind,placement:'api'};
          doc.passportApiV1={revision:slice.revision,receivedAt:slice.receivedAt,resourceId:resource.id,
            account:resource.account,observedThrough:slice.observedThrough};
        }
      } catch { errors.push(external); }
    }
  }
  return {gate5:shadow.gate5,errors};
}
// A Passport sync may finish while another view edits the same workspace.
// Publish only our import/rows, never the temporary copy of Gate 4 as a whole.
function g5PassportDirectPatch(prior,next) {
  if(!next || prior===next)return current=>current;
  const before=prior?.yandexDirect?.imports||[];
  const known=new Map(before.map(doc=>[doc.id,doc]));
  const docs=(next.yandexDirect?.imports||[]).filter(doc=>doc.passportApiV1&&
    (!known.has(doc.id) || known.get(doc.id)?.supersededBy!==doc.supersededBy));
  if(!docs.length)return current=>current;
  const newIds=new Set(docs.filter(doc=>!known.has(doc.id)).map(doc=>doc.id));
  const retired=new Map(docs.filter(doc=>known.has(doc.id)&&doc.supersededBy).map(doc=>[doc.id,doc]));
  const mergeRows=(current=[],accepted=[])=>{
    const existing=new Set(current.map(row=>row.importId));
    return [...current.filter(row=>!retired.has(row.importId)),...accepted.filter(row=>newIds.has(row.importId)&&!existing.has(row.importId))];
  };
  return (current={})=>{
    const originals=current.yandexDirect?.imports||[];
    const exists=new Set(originals.map(doc=>doc.id));
    const imports=[...originals.map(doc=>{
      const patch=retired.get(doc.id);
      return patch?{...doc,supersededBy:patch.supersededBy,status:patch.status,previousData:patch.previousData}:doc;
    }),...docs.filter(doc=>newIds.has(doc.id)&&!exists.has(doc.id))];
    const reports={...current.reports};
    for(const [key,accepted]of Object.entries(next.reports||{}))reports[key]=mergeRows(reports[key],accepted);
    return {...current,yandexDirect:{...current.yandexDirect,imports},reports,
      periodSnapshots:mergeRows(current.periodSnapshots,next.periodSnapshots),links:mergeRows(current.links,next.links)};
  };
}
function g5PassportOverlapped(doc, docs) {
  if(!doc.passportApiV1)return false;
  const signature=rows=>g5EvalStable(rows.map(row=>g5EvalStable([
    row.campaignId,row.groupId,row.adId,row.query||'',row.impressions,row.clicks,row.spend,row.conversions,
  ])).sort());
  const axis=record=>g5EvalStable([
    record.evaluation?.accountId,record.evaluation?.periodStart,record.evaluation?.periodEnd,
    record.evaluation?.tool,record.evaluation?.currency,record.evaluation?.timeZone,record.evaluation?.vatMode,
    record.evaluation?.coverage,record.evaluation?.attributionModel,record.evaluation?.conversionDefinition,
    record.directReportV1?.kind,record.directReportV1?.filters,record.directReportV1?.selection,
  ]);
  const sourceAxis=axis(doc);
  return docs.some(peer=>!peer.passportApiV1&&!peer.supersededBy&&peer.evaluation?.confirmed===true&&
    sourceAxis===axis(peer)&&g5EvalStable(peer.entityIds)===g5EvalStable(doc.entityIds)&&
    Array.isArray(peer.sourceRecords)&&peer.sourceRecords.length===doc.sourceRecords?.length&&
    signature(peer.sourceRecords)===signature(doc.sourceRecords));
}
function g5SearchDocs(workspace,kind,productId){
  const g5=workspace.gate5||{}, select=[], ownership=new Map();
  const docs=g5.yandexDirect?.imports||[];
  for(const doc of docs){
    const meta=doc.evaluation,report=doc.directReportV1;
    if(doc.passportApiV1&&g5PassportOverlapped(doc,docs))continue;
    if(meta?.tool!=='yandex_search'||meta.confirmed!==true||report?.kind!==kind||doc.entityIds?.length!==1)continue;
    if(!doc.searchTemplateV1&&g5SearchPlacement(report,{records:doc.sourceRecords||[]})!=='xlsx')continue;
    const campaign=g5SearchCampaign(g5,doc.entityIds[0],meta.accountId);
    if(!campaign)continue;
    const records=doc.sourceRecords||[];
    if(productId&&!ownership.has(campaign.id))ownership.set(campaign.id,g5SearchOwnership(g5,campaign,meta.accountId));
    const owner=ownership.get(campaign.id);
    const rows=productId?records.filter(row=>owner(row)===productId):records;
    if(productId&&!rows.length)continue;
    const snapshot=(doc.supersededBy?doc.previousData?.snapshots:g5.periodSnapshots)?.find(row=>row.importId===doc.id&&row.campaignId===campaign.id);
    const rawAllowed=!productId||rows.length===records.length;
    const downloadAllowed=!productId||rawAllowed&&doc.originalXlsxV1?.uploadProductId===productId&&doc.originalXlsxV1.singleWorksheet;
    select.push({doc,meta,campaign,productId,rows,snapshot,rawAllowed,downloadAllowed,
      groups:[...new Set(rows.map(row=>row.groupId).filter(Boolean))].sort()});
  }
  return select.sort((a,b)=>String(b.meta.periodEnd).localeCompare(a.meta.periodEnd)||String(b.doc.importedAt).localeCompare(a.doc.importedAt));
}

function g5SearchSum(rows,key){
  if(!rows.length||!rows.every(row=>Number.isFinite(row[key])))return null;
  const value=rows.reduce((total,row)=>total+row[key],0);
  return Number(value.toFixed(8));
}
function g5SearchFacts(item,group=''){
  const rows=group?item.rows.filter(row=>row.groupId===group):item.rows;
  const total=!item.productId&&!group&&item.doc.directReportV1.totals.length===1?item.doc.directReportV1.totals[0]:null;
  const detail=Object.fromEntries(G5_SEARCH_ADDITIVE.map(key=>[key,g5SearchSum(rows,key)]));
  const metrics={...detail};
  if(total)for(const key of G5_SEARCH_ADDITIVE)if(Number.isFinite(total[key]))metrics[key]=total[key];
  const ratio=(key,num,denom,scale=1)=>metrics[key]=Number.isFinite(metrics[num])&&metrics[denom]>0?metrics[num]/metrics[denom]*scale:null;
  ratio('ctr','clicks','impressions',100);
  ratio('cpc','spend','clicks');
  ratio('cr','conversions','clicks',100);
  ratio('cpa','spend','conversions');
  const bounceCount=row=>Object.entries(row.sourceFields||{}).find(([header,value])=>
    /^(?:отказы|количество отказов)(?:[, ]+шт\.?)?$/iu.test(g5EvalText(header))&&/^\d+$/.test(g5EvalText(value)))?.[1];
  const bounceRate=row=>{
    if(!row||!Number.isFinite(row.bounceRate))return null;
    const valid=Object.entries(row.sourceFields||{}).some(([header,value])=>
      /отказ/iu.test(header)&&(/%/u.test(header)||/%$/u.test(g5EvalText(value))));
    return valid&&row.bounceRate<=100?row.bounceRate:null;
  };
  const counted=(total?[total]:rows).map(row=>({count:bounceCount(row),visits:row.visits}));
  const knownBase=counted.length>0&&counted.every(row=>row.count!==undefined&&row.visits>0&&Number(row.count)<=row.visits);
  metrics.bounceRate=bounceRate(total??(rows.length===1?rows[0]:null))??(knownBase?
    counted.reduce((sum,row)=>sum+Number(row.count),0)/counted.reduce((sum,row)=>sum+row.visits,0)*100:null);
  metrics.directRoi=total?.directRoi??(rows.length===1?rows[0].directRoi:null)??null;
  metrics.directDrr=total?.directDrr??(rows.length===1?rows[0].directDrr:null)??null;
  // Do not substitute nonzero row values for an explicit zero in the official total.
  const delta=Object.fromEntries(G5_SEARCH_ADDITIVE.filter(key=>Number.isFinite(total?.[key])&&Number.isFinite(detail[key]))
    .map(key=>[key,Number((detail[key]-total[key]).toFixed(8))]));
  return {rows,detail,total,metrics,delta};
}
function g5SearchDays(meta){return (Date.parse(meta.periodEnd)-Date.parse(meta.periodStart))/86400000+1;}
function g5SearchTrend(item,docs,group=''){
  const c=item.meta;
  if(!c.coverage||!c.timeZone||!g5DirectComparable(c))return {reason:'В источнике не подтверждены охват, часовой пояс, цели, атрибуция или НДС. Сравнение недостоверно.'};
  const key=it=>g5EvalStable([g5DirectComparisonKey(it.meta),g5SearchDays(it.meta),it.rawAllowed,
    it.doc.directReportV1.dimensions.map(g5EvalHeader).sort(),
    group?[group]:it.groups]);
  const signature=key(item);
  const candidates=docs.filter(previous=>previous.campaign.id===item.campaign.id&&!previous.doc.supersededBy&&
    previous.meta.periodEnd<c.periodStart&&(!group||previous.groups.includes(group))&&key(previous)===signature);
  if(!candidates.length)return {reason:'Нет более раннего сопоставимого периода той же длины без пересечения.'};
  if(candidates[1]?.meta.periodEnd===candidates[0].meta.periodEnd)return {reason:'Найдено несколько предыдущих срезов с одинаковым окончанием. Нельзя выбрать однозначное сравнение.'};
  const previous=candidates[0],old=g5SearchFacts(previous,group).metrics,current=g5SearchFacts(item,group).metrics;
  return {previous,metrics:Object.fromEntries(Object.keys(G5_SEARCH_METRICS).map(k=>{
    const {absolute,relative}=g5EvalDeviation(old[k]??null,current[k]??null);
    return [k,{absolute,relative:G5_SEARCH_RATES.has(k)?null:relative}];
  }))};
}

function g5SearchGuide(kind){
  const cfg=G5_SEARCH_TOOLS[kind], docs='https://yandex.ru/support/direct/ru/statistics/new-reports-wizard';
  return g5EvalInstructionSections(
    `<p>Откройте сохранённый шаблон «${cfg.template}». Если его ещё нет, настройте отчёт один раз и сохраните его с этим названием.</p><p>Для регулярной проверки берите 14 завершённых дней. Исторический отчёт можно загрузить за любой корректный период.</p>`,
    `<p>В Директе откройте «Статистика → Мои отчёты». Выберите одну кампанию и период. В фильтрах проверьте «Площадки → Тип площадки → Поиск» и выгрузите XLSX.</p><p>${kind==='queries'?'Используйте срез «Поисковые запросы» и включите идентификаторы кампании, группы и объявления.':'Включите идентификаторы кампании, группы и объявления, показы, клики, расход и конверсии. Не добавляйте срез «Поисковые запросы».'} Если нужный срез недоступен для этого типа кампании, проверьте ограничения в справке.</p><a href="${docs}" target="_blank" rel="noopener noreferrer">Мастер отчётов · справка Яндекса</a> · <a href="${docs}/settings/save-report" target="_blank" rel="noopener noreferrer">Сохранение отчёта</a>`,
    '<p>Сверьте ID кампании, даты, тип площадки, валюту, цели и модель атрибуции. Сохраните строку «Итого». Если выгрузка не содержит фильтр, GURU попросит подтвердить его.</p>');
}
function g5SearchSession(workspace,productId,kind){
  let map=g5SearchSessions.get(workspace);
  if(!map)g5SearchSessions.set(workspace,map=new Map());
  const key=g5EvalStable([productId,kind]);
  let session=map.get(key);
  if(!session)map.set(key,session={workspace,projectId:activeProjectId,productId,kind,docId:'',group:'',page:0,opened:new Set()});
  return session;
}
function g5SearchNumber(key,v,currency){
  if(v===null||v===undefined||!Number.isFinite(v))return '—';
  const unit=G5_SEARCH_RATES.has(key)?'%':G5_SEARCH_MONEY.has(key)?currency==='RUB'?'₽':currency:'';
  return new Intl.NumberFormat('ru-RU',{maximumFractionDigits:2}).format(v)+(unit?' '+unit:'');
}
function g5SearchKv(entries){
  return '<dl class="g5-search-metrics">'+entries.map(([key,value])=>`<div><dt>${escapeHtml(key)}</dt><dd>${escapeHtml(value)}</dd></div>`).join('')+'</dl>';
}
function g5SearchDisclosure(session,id,title,body=''){
  return `<details class="g2u-related" data-g5-search-disclosure="${id}"${session.opened.has(id)?' open':''}><summary>${title}</summary><div data-g5-search-body>${body}</div></details>`;
}
function g5SearchWorkspace(productId){
  const panels=Object.keys(G5_SEARCH_TOOLS).map(kind=>{
    const session=g5SearchSession(state,productId,kind);
    return `<section class="g2u-step g5-search-panel" data-g5-search-panel="${kind}" data-product-id="${escapeAttr(productId)}">${g5SearchPanel(session)}</section>`;
  }).join('');
  return '<div class="g5-search-workspace" data-g5-search-workspace>'+panels+'</div>';
}
function g5SearchModel(session){
  const docs=g5SearchDocs(session.workspace,session.kind,session.productId);
  const item=docs.find(row=>row.doc.id===session.docId)||docs.find(row=>!row.doc.supersededBy)||docs[0];
  const group=item?.groups.includes(session.group)?session.group:'';
  return {docs,item,group,facts:item&&g5SearchFacts(item,group)};
}
function g5SearchPanel(session,model=g5SearchModel(session)){
  const {kind,draft,busy,message}=session,{item,group,facts}=model,cfg=G5_SEARCH_TOOLS[kind];
  const selected=item&&`<div class="g5-search-source">
    <strong>${escapeHtml(item.campaign.name)} · №${escapeHtml(item.campaign.cabinetId)}</strong>
    <p>${escapeHtml(item.meta.periodStart)} — ${escapeHtml(item.meta.periodEnd)} · ${escapeHtml(item.meta.accountId)}</p>
    <p>${escapeHtml(item.doc.fileName)} · ${escapeHtml(new Date(item.doc.importedAt).toLocaleString('ru-RU'))}${item.doc.supersededBy?' · историческая редакция':''}</p>
    </div><label class="g5-search-level">Уровень анализа<select data-g5-search-group${busy?' disabled':''}>
      <option value="">${escapeHtml(item.productId?'Весь продукт · Все подтверждённые группы':'Вся кампания · Все группы')}</option>
      ${item.groups.map(id=>`<option value="${escapeAttr(id)}"${group===id?' selected':''}>Группа №${escapeHtml(id)}</option>`).join('')}
    </select></label>${g5SearchKv(['spend','impressions','clicks','ctr','cpc','conversions','cpa'].map(key=>[G5_SEARCH_METRICS[key],g5SearchNumber(key,facts.metrics[key],item.meta.currency)]))}
    ${item.productId?'<p class="gate5-muted">Только строки, отнесённые к выбранному продукту по подтверждённым ID.</p>':''}`;
  return `<header class="g5-search-header"><div><h4 class="g2u-title">${cfg.title}</h4><p class="g2u-purpose">${cfg.purpose}</p></div>
    <span class="g2u-purpose" role="status">${busy?'Обработка…':item?'Отчёт загружен':'Отчёт не загружен'}</span></header>
    <div class="gate5-actions"><button type="button" class="btn secondary" data-g5-search-action="upload"${busy?' disabled':''}>Загрузить XLSX</button>
    <input type="file" accept=".xlsx" multiple hidden data-g5-search-files>
    <button type="button" class="btn secondary" data-g5-search-action="analyze"${!item||busy?' disabled':''}>ИИ · Анализ и оптимизация</button></div>
    <p class="gate5-muted" role="status" data-g5-search-message>${escapeHtml(message||'')}</p>
    ${draft?g5SearchPreview(session):''}${selected||''}
    ${Object.entries({history:'История загрузок',metrics:'Все показатели',trend:'Динамика',analysis:'Результаты анализа',guide:'Как получить отчёт'}).map(([id,title])=>
      g5SearchDisclosure(session,id,title,session.opened.has(id)?g5SearchDisclosureBody(session,id,model):'')).join('')}`;
}
function g5SearchPreview(session){
  const draft=session.draft;
  if(!draft?.length)return '';
  const ambiguity=draft.some(({payload:p})=>p.searchTemplateV1.proof!=='xlsx');
  const g5=session.workspace.gate5||{};
  const ids=new Map();
  for(const {payload:p} of draft)ids.set(p.records[0].campaignId,p.evaluationV1.accountId);
  const keys=new Set();
  for(const {payload:p,digest} of draft){
    if(p.evaluationV1.coverage)continue;
    const key=g5EvalImportKey(p),peers=(g5.yandexDirect?.imports||[]).filter(doc=>doc.evaluationKey===key);
    if(peers.some(doc=>doc.originalXlsxV1?.digest===digest))continue;
    keys.add(key);
  }
  const revision=[...keys].some(key=>(g5.yandexDirect?.imports||[]).some(doc=>doc.evaluationKey===key&&!doc.supersededBy)||
    draft.filter(({payload:p})=>g5EvalImportKey(p)===key).length>1);
  const options=[...ids].flatMap(([external])=>{
    const old=(g5.campaignRegistry||[]).filter(row=>!row.sourceKey&&row.cabinetId===external);
    return old.length?[`<label>Прежний ID кампании №${escapeHtml(external)}<select required name="campaign-${escapeAttr(external)}">
      <option value="">Подтвердите связь с прежней кампанией</option>${old.map(row=>`<option value="${escapeAttr(row.id)}">${escapeHtml(row.name)} · ${escapeHtml(row.id)}</option>`).join('')}</select></label>`]:[];
  });
  return `<form class="g5-eval-import-meta" data-g5-search-confirm>
    <strong>Проверка XLSX перед сохранением</strong>
    <ul>${draft.map(({payload:p})=>`<li>${escapeHtml(p.fileName)} · №${escapeHtml(p.records[0].campaignId)} · ${escapeHtml(p.meta.from)} — ${escapeHtml(p.meta.to)} · ${p.records.length} строк</li>`).join('')}</ul>
    ${ambiguity?`<label><span><input type="checkbox" name="placement" required> Подтверждаю, что файлы без указанного места показа выгружены из шаблона «${G5_SEARCH_TOOLS[session.kind].template}» с фильтром «Тип площадки → Поиск».</span></label>`:''}
    ${revision?`<label><span><input type="checkbox" name="revision" required> Подтверждаю, что фильтры и охват совпадают с текущей выгрузкой за тот же период. Предыдущая редакция останется в истории.</span></label>`:''}
    ${options.join('')}<div class="gate5-actions"><button class="btn secondary" type="submit"${session.busy?' disabled':''}>Импортировать отчёт</button>
    <button class="btn secondary" type="button" data-g5-search-action="cancel"${session.busy?' disabled':''}>Отменить</button></div></form>`;
}
function g5SearchMetricBody(item,facts,session){
  const fields=Object.entries(G5_SEARCH_METRICS);
  const size=50,max=Math.ceil(facts.rows.length/size),page=Math.min(session.page,Math.max(0,max-1));
  const columns=item.doc.sourceColumns||[];
  const table=`<div class="gate5-table-wrap"><table class="gate5-table"><thead><tr><th>Строка XLSX</th>${columns.map(h=>`<th>${escapeHtml(h)}</th>`).join('')}</tr></thead><tbody>
    ${facts.rows.slice(page*size,(page+1)*size).map(row=>`<tr><th scope="row">${row.sourceRow}</th>${columns.map((col,i)=>`<td>${escapeHtml(g5EvalText(row.sourceCells?.[i]??row.sourceFields?.[col])||'—')}</td>`).join('')}</tr>`).join('')}</tbody></table></div>`;
  return g5SearchKv(fields.map(([key,title])=>[title,g5SearchNumber(key,facts.metrics[key],item.meta.currency)]))+
    (facts.total?`<p>Сводка использует официальную строку «Итого», если показатель в ней есть. Расхождение с детализацией</p><ul>
      ${Object.entries(facts.delta).filter(([,v])=>v!==0).map(([k,v])=>`<li>${escapeHtml(G5_SEARCH_METRICS[k])} · ${escapeHtml(g5SearchNumber(k,facts.detail[k],item.meta.currency))} по строкам · ${v>0?'+':''}${escapeHtml(g5SearchNumber(k,v,item.meta.currency))} к итогу</li>`).join('')||'<li>Нет расхождений среди сопоставимых показателей.</li>'}</ul>`:'')+
    (session.kind==='queries'?`<p>Строк без поискового запроса · ${facts.rows.filter(row=>!g5DirectQuery(row.query)).length}. Они входят в статистику, но не используются как поисковые фразы.</p>`:'')+
    '<p class="gate5-muted">Конверсии и доход в Директе не означают оплаченные продажи. «—» означает отсутствие подтверждённого значения.</p>'+
    `<div class="g5-search-pagination"><button type="button" class="btn secondary" data-g5-search-action="prev"${page===0?' disabled':''}>Назад</button>
    <span>Страница ${page+1} из ${max} · ${facts.rows.length} строк</span><button type="button" class="btn secondary" data-g5-search-action="next"${page+1>=max?' disabled':''}>Далее</button></div>`+table;
}
function g5SearchDisclosureBody(session,id,{docs,item,group,facts}){
  if(id==='guide')return g5SearchGuide(session.kind);
  if(!item)return '<p>Загрузите XLSX этого инструмента.</p>';
  if(id==='history')return '<ul class="g5-search-history">'+docs.map(row=>`<li>
    <div><strong>${escapeHtml(row.doc.fileName)}</strong><small>${escapeHtml(row.meta.accountId)} · №${escapeHtml(row.campaign.cabinetId)} · ${escapeHtml(row.meta.periodStart)} — ${escapeHtml(row.meta.periodEnd)} · ${escapeHtml(new Date(row.doc.importedAt).toLocaleString('ru-RU'))}${row.doc.supersededBy?' · архив':''}</small></div>
    <div class="gate5-actions"><button type="button" class="btn secondary" data-g5-search-action="open" data-search-doc="${escapeAttr(row.doc.id)}"${session.busy||row===item?' disabled':''}>${row===item?'Открыт':'Открыть'}</button>
    ${row.downloadAllowed&&row.doc.originalXlsxV1?.base64?`<button type="button" class="btn secondary" data-g5-search-action="download" data-search-doc="${escapeAttr(row.doc.id)}">Скачать XLSX</button>`:`<small>${row.doc.originalXlsxV1?'Исходный файл целиком доступен на уровне компании.':row.doc.passportApiV1?'Источник: API Яндекс Директа (TSV).':'Оригинал не сохранялся при прежнем импорте.'}</small>`}</div></li>`).join('')+'</ul>';
  if(id==='metrics')return g5SearchMetricBody(item,facts,session);
  if(id==='trend'){
    const trend=g5SearchTrend(item,docs,group);
    if(!trend.previous)return '<p>'+escapeHtml(trend.reason)+'</p>';
    const value=(key,delta)=>delta.absolute===null?'—':(delta.absolute>0?'+':'')+
      (G5_SEARCH_RATES.has(key)?new Intl.NumberFormat('ru-RU',{maximumFractionDigits:2}).format(delta.absolute)+' п. п.':
        g5SearchNumber(key,delta.absolute,item.meta.currency))+(delta.relative===null?'':' ('+g5SearchNumber('ctr',delta.relative*100,'')+')');
    return `<p>${escapeHtml(trend.previous.meta.periodStart)} — ${escapeHtml(trend.previous.meta.periodEnd)} → ${escapeHtml(item.meta.periodStart)} — ${escapeHtml(item.meta.periodEnd)}</p>`+
      g5SearchKv(Object.entries(trend.metrics).map(([key,delta])=>[G5_SEARCH_METRICS[key],value(key,delta)]));
  }
  return g5SearchAnalysisHtml(session,item,group);
}

const G5_SEARCH_AI_VERSION='search-analysis-v2';
const G5_SEARCH_SEMANTIC=new Set(['add_keyword','keep_keyword','revise_keyword','pause_keyword','watch_keyword','add_negative']);
const G5_SEARCH_DIAGNOSTIC=new Set(['collect','test']);
const G5_SEARCH_DIAGNOSTICS={
  queries:new Set(['validate-relevance','verify-phrase-overlap']),
  search:new Set(['goal-tracking','reconcile-source','verify-landing','review-creative','request-template']),
};
async function g5SearchDigest(value){
  const bytes=typeof value==='string'?new TextEncoder().encode(value):value;
  return Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',bytes)),b=>b.toString(16).padStart(2,'0')).join('');
}
// Only one unambiguous text and landing per exact ad in this revision can
// support a draft. Never turn fragments of distinct combinations into a brief.
function g5SearchCreativeSources(item,owner){
  const columns={headline:['заголовок','заголовок 1','title','title 1','headline'],
    text:['текст','текст объявления','description','ad text','text'],
    type:['тип объявления','ad type'],url:['ссылка','посадочная страница','landing page','url']};
  const aliases=new Map(Object.entries(columns).flatMap(([field,headers])=>headers.map(header=>[header,field])));
  const sets=new Map();
  for(const row of item.rows){
    if(!row.groupId||!row.adId||owner&&owner({groupId:row.groupId,adId:row.adId})!==item.productId)continue;
    const key=g5EvalStable([row.groupId,row.adId]);
    const entry=sets.get(key)||{signature:'',ambiguous:false,material:null,evidenceRow:null};
    const material={headline:'',text:'',type:'',url:''};
    for(const [header,raw] of Object.entries(row.sourceFields||{})){
      const field=aliases.get(g5EvalHeader(header)),value=g5EvalText(raw);
      if(!field||!value)continue;
      if(material[field]&&material[field]!==value)entry.ambiguous=true;
      else material[field]=value;
    }
    const valid=material.headline&&material.text&&/^https?:\/\/[^\s]+$/iu.test(material.url)&&
      /^(?:комбинаторное|текстово[- ]графическое)(?: объявление)?$/iu.test(material.type);
    if(valid){
      const fingerprint=g5EvalStable(material);
      if(entry.signature&&entry.signature!==fingerprint)entry.ambiguous=true;
      else{
        entry.signature=fingerprint;entry.material=material;
        if(row.clicks>0&&!entry.evidenceRow)entry.evidenceRow=row.sourceRow;
      }
    }else if(material.headline||material.text||material.type||material.url)entry.ambiguous=true;
    sets.set(key,entry);
  }
  return new Map([...sets.values()].filter(entry=>!entry.ambiguous&&entry.material&&entry.evidenceRow)
    .map(entry=>[entry.evidenceRow,entry.material]));
}
function g5SearchAnalysisContext(workspace,item,kind,docs){
  const productId=item.productId,ctx=g5EvalContext(workspace,productId,false);
  const structure=g5DirectStructure(workspace,item.campaign);
  const account=structure?.sourceAccountId||structure?.evaluation?.accountId;
  const detail=g5SearchFacts(item),trend=g5SearchTrend(item,docs);
  const rowBindings=new Set(item.rows.filter(row=>row.adId&&row.groupId).map(row=>g5EvalStable([row.groupId,row.adId])));
  const owner=productId?g5SearchOwnership(workspace.gate5,item.campaign,item.meta.accountId):null;
  const semanticGroups=item.groups.filter(groupId=>!owner||owner({groupId})===productId);
  const related=account===item.meta.accountId?(structure.records||[]).filter(row=>{
    const groupId=String(row.groupId||''),adId=String(row.adId||'');
    return !owner||rowBindings.has(g5EvalStable([groupId,adId]))||owner({groupId,adId})===productId;
  }):[];
  const basis={'scope':productId&&!item.rawAllowed?'только подтверждённые строки продукта':'полный срез отчёта',
    'tool':G5_SEARCH_TOOLS[kind].title,'campaign':item.campaign.cabinetId,'sourceDoc':item.doc.id,
    'period':[item.meta.periodStart,item.meta.periodEnd],'currency':item.meta.currency,
    'timeZone':item.meta.timeZone,'conversionDefinition':item.meta.conversionDefinition,
    'attributionModel':item.meta.attributionModel,'vatMode':item.meta.vatMode,'coverage':item.meta.coverage,
    'trend':trend.previous?{period:[trend.previous.meta.periodStart,trend.previous.meta.periodEnd],metrics:trend.metrics}:null,
    'delta':detail.delta,'rows':item.rows.length,
    'guard':'Не объединяй статистику отчётов. Не отождествляй конверсии с продажами. За пределами фактов — только гипотезы и диагностика.'};
  const semantics=kind==='queries'?{
    currentKeywords:[...new Set(related.map(row=>g5EvalText(row.phrase)).filter(Boolean))],
    targetKeywords:[...new Set(related.filter(row=>/^(?:актив|показывается|on)/iu.test(row.phraseStatus))
      .map(row=>g5EvalText(row.phrase)).filter(Boolean))],
    negatives:[...new Set([...related.map(row=>row.groupNegatives),item.rawAllowed&&related.length?item.campaign.campaignNegatives:'']
      .flatMap(value=>g5EvalText(value).split(/[,;\n]+/)).map(value=>value.trim()).filter(Boolean))],
  }:{};
  const relatedKeys=new Set(related.map(row=>g5EvalStable([String(row.groupId),String(row.adId)])));
  const relatedGroups=new Set(related.map(row=>String(row.groupId)));
  const anyUnmatched=item.rows.some(row=>row.groupId&&(!relatedGroups.has(row.groupId)||row.adId&&!relatedKeys.has(g5EvalStable([row.groupId,row.adId]))));
  const structureVerified=kind==='queries'&&item.rawAllowed&&related.length>0&&
    item.groups.every(id=>related.some(row=>String(row.groupId)===id))&&!anyUnmatched;
  // Rich text from another tool or unknown owner is not a source of numeric facts.
  const planId=item.campaign.implementationKeysByProductV1?.[productId]?.yandex_search||
    item.campaign.implementationKeysByTool?.yandex_search;
  const linkedPlan=planId&&workspace.gate4Production?.campaigns?.[planId];
  const origin=item.snapshot&&item.rawAllowed?g5DirectOrigin({...item,
    rows:productId?item.rows.map(row=>({...row,product_id:productId})):item.rows,facts:detail.metrics},workspace):null;
  const otherKind=kind==='queries'?'search':'queries';
  const history=docs.filter(d=>d.campaign.id===item.campaign.id&&d.doc.id!==item.doc.id&&
    d.meta.periodEnd<item.meta.periodStart).flatMap(d=>(g5SearchApplicableReview(d)?.actions||[])
      .map(a=>({period:[d.meta.periodStart,d.meta.periodEnd],action:a.what,completed:a.steps.every(step=>a.checked?.[step.id]===true)}))).slice(0,20);
  const adMaterials=kind==='search'?g5SearchCreativeSources(item,owner):new Map();
  const context={projectId:ctx.projectId,productId,kind,searchReportProfile:2,report:basis,history,otherTool:otherKind,
    guidance:kind==='queries'?'Владелец задач по запросам, ключевым фразам и минус-фразам. Не дублируй диагностику отслеживания, бюджета и посадочных.':
      'Владелец диагностики трафика, расходов, объявлений, посадочных и отслеживания. Не предлагай ключевые или минус-фразы.',
    catalog:(workspace.project?.catalogItemsV189||[]).filter(p=>productId?p.id===productId:
      item.rows.some(row=>(row.productId||row.product_id||gate5CampaignProductIdV230(item.campaign))===p.id))
      .map(p=>({id:p.id,name:p.name,description:p.description,offer:p.offer,url:p.url})),
    goals:ctx.goals,companyGoals:ctx.companyGoals,strategy:ctx.strategy,gate1:ctx.gate1,unitEconomics:ctx.unitEconomics,
    relatedPlan:linkedPlan&&(linkedPlan.product||'')===productId?{id:planId,description:linkedPlan.campaignName,tool:linkedPlan.tool}:null,
    approvedPlan:origin?.plan?.source||null,forecast:origin?.forecast||null,
    sourceStructure:related.map(row=>[row.groupId,row.adId,row.phrase,row.title1,row.title2,row.adText,row.landing]),
    documents:{yandex:G5_EVAL_DOCS.yandex},
  };
  if(JSON.stringify(context).length>170000)throw Error('Связанный контекст превышает лимит анализа. Сузьте данные источника или обратитесь к администратору.');
  const makeSource=(rows,scope,part)=>{
    const sourceFacts=scope==='campaign'?detail.metrics:scope==='unclassified'?g5SearchFacts({...item,productId:'subset',rows}).metrics:g5SearchFacts(item,scope).metrics;
    const direct={campaignId:item.campaign.cabinetId,tool:'yandex_search',analysisScope:scope,searchReportKind:kind,productSlice:!item.rawAllowed,
      metadataVerified:Boolean(item.meta.coverage&&item.meta.timeZone&&g5DirectComparable(item.meta)),
      structureVerified:structureVerified&&semanticGroups.includes(scope),...semantics,facts:sourceFacts,rows,references:scope==='campaign'?origin?.references||{}:{},
      context:{productId,groupId:scope==='campaign'||scope==='unclassified'?'':scope}};
    // The existing server embeds both direct and text. Keep text as trusted
    // summary for citation, not a second copy of every source row.
    return {id:item.doc.id+':'+scope+':'+part,text:JSON.stringify({scope,part,sourceFacts,period:basis.period}),direct};
  };
  const groups=new Map();
  for(const row of item.rows){
    const group=row.groupId||'unclassified',list=groups.get(group)||[];
    const keyword=g5DirectDimensionValue(row,['ключевая фраза','фраза','keyword']);
    list.push({sourceRow:row.sourceRow,group:row.groupId,ad:row.adId,
      ...(kind==='queries'?{query:g5DirectQuery(row.query),keyword}:{}),
      condition:row.conditionName,metrics:Object.fromEntries(G5_SEARCH_ADDITIVE.map(key=>[key,row[key]??null])),
      context:{productId,groupId:row.groupId,adId:row.adId,...(adMaterials.has(row.sourceRow)?{material:adMaterials.get(row.sourceRow)}:{})}});
    groups.set(group,list);
  }
  const sources=[makeSource([],'campaign',1)];
  for(const [group,rows] of groups){
    let part=1,queue=[],chars=0;
    for(const row of rows){
      const size=JSON.stringify(row).length;
      if(chars+size>42000&&queue.length){sources.push(makeSource(queue,group,part++));queue=[];chars=0;}
      queue.push(row);chars+=size;
    }
    sources.push(makeSource(queue,group,part));
  }
  const batches=[];
  let batch=[],chars=JSON.stringify(context).length;
  for(const source of sources){
    const size=JSON.stringify(source).length;
    if(chars+size>210000&&batch.length){batches.push(batch);batch=[];chars=JSON.stringify(context).length;}
    batch.push(source);chars+=size;
  }
  if(batch.length)batches.push(batch);
  return {context,sources,batches,signature:g5EvalStable([G5_SEARCH_AI_VERSION,context,sources])};
}

function g5SearchAction(action,source,item,kind){
  const creative=kind==='search'&&action?.operation==='revise_creative';
  if(!source||!action||!creative&&!G5_SEARCH_DIAGNOSTIC.has(action.operation)&&!(kind==='queries'&&G5_SEARCH_SEMANTIC.has(action.operation)))return null;
  if(G5_SEARCH_DIAGNOSTIC.has(action.operation)&&!G5_SEARCH_DIAGNOSTICS[kind].has(action.value))return null;
  if(!['hypothesis','insufficient','observed'].includes(action.proof)||!['high','medium','low'].includes(action.priority)||
     !['what','why','where','check','reasoning','review_after','expected','value'].every(k=>g5EvalText(action[k])))return null;
  if(!g5DirectActionContext(action,source))return null;
  const row=source.direct.rows.find(row=>String(row.sourceRow)===action.source_row);
  if(action.object_kind==='campaign'&&source.direct.analysisScope!=='campaign')return null;
  // Campaign-wide negatives must first be checked against every group. The
  // report view alone cannot establish that a group has no conflicting ads.
  if((action.operation==='add_negative'&&action.object_kind==='campaign')||action.operation==='pause_keyword')return null;
  if(G5_SEARCH_SEMANTIC.has(action.operation)&&(!item.rawAllowed||!source.direct.structureVerified||!row?.query||!row.group))return null;
  const group=row?.group||'',ad=action.object_kind==='ad'?row?.ad||'':'';
  if(!action.evidence_quote||action.evidence_quote!==JSON.stringify(action.metric)+':'+JSON.stringify(Number(action.observed)))return null;
  const copy=creative&&action.ad_copy,material=row?.context?.material;
  if(creative&&(!ad||!group||source.direct.analysisScope!==group||action.value!=='draft-search-ad'||action.proof!=='hypothesis'||
    !material||!(row.metrics.clicks>0)||!Array.isArray(copy)||copy.length<2||copy.length>3||!copy.every(variant=>
      typeof variant?.headline==='string'&&variant.headline.trim()&&[...variant.headline].length<=56&&
      typeof variant?.text==='string'&&variant.text.trim()&&[...variant.text.replace(/\p{P}/gu,'')].length<=81&&
      typeof variant?.quote==='string'&&variant.quote&&[material.headline,material.text].some(text=>text.includes(variant.quote)))))return null;
  const value=G5_SEARCH_SEMANTIC.has(action.operation)?action.value:'';
  const identity=[action.campaign_id,group,ad,action.object_kind,action.object_id,action.operation,value||action.value];
  if(creative)identity.push(copy.map(variant=>[variant.headline,variant.text]));
  const id=g5EvalStable(identity);
  const steps=[
    {id:'find-object',text:'Открыть Директ и найти кампанию №'+action.campaign_id+(group?' и группу №'+group:'')+(ad?' · объявление №'+ad:'')+'.'},
    {id:'verify-source',text:'Сверить период отчёта, объект и фактическое основание в XLSX.'},
    {id:'inspect-parameter',text:action.what},
    ...(value?[{id:'check-conflicts',text:'Сверить значение с действующими ключевыми и минус-фразами, не создавать дубль.'},
      {id:'apply-confirmed',text:'Применить только подтверждённое изменение в указанной группе и проверить его в кабинете.'}]:[]),
    ...(creative?[{id:'review-original',text:'Сверить текущие заголовок, текст, формат и посадочную с XLSX. Если они изменились, сначала выгрузить свежий отчёт.'},
      {id:'review-variants',text:'Выбрать один черновик, сверить каждое утверждение с посадочной и проверить предварительный вид объявления.'},
      {id:'compare-creative',text:'При ручном тесте сохранить посадочную и условия показов. Сопоставить клики и подтверждённые целевые действия с контрольным объявлением.'}]:[]),
    {id:'verify-result',text:action.check},
  ];
  return {...action,id,group,ad,steps,copyValue:value,...(creative?{adCopy:copy.map(({headline,text,quote})=>({headline,text,quote}))}:{}),checked:{}};
}
function g5SearchAnalysisDocument(doc,key,next){
  const all={...doc.searchAnalysisV1},before=all[key];
  const actions=next.actions.map(action=>{
    const same=before?.actions.find(row=>row.id===action.id);
    return {...action,checked:Object.fromEntries(action.steps.filter(step=>same?.checked?.[step.id]&&
      same.steps.some(old=>old.id===step.id&&old.text===step.text)).map(step=>[step.id,true]))};
  });
  const history=before?[...(before.history||[]),{...before,history:undefined}]:[];
  all[key]={...next,actions,history};
  return {...doc,searchAnalysisV1:all};
}
function g5SearchUpdateDocument(g5,docId,transform){
  const index=g5.yandexDirect.imports.findIndex(doc=>doc.id===docId);
  if(index<0)throw Error('Редакция больше недоступна.');
  const imports=g5.yandexDirect.imports.slice();
  imports[index]=transform(imports[index]);
  return {...g5,yandexDirect:{...g5.yandexDirect,imports}};
}
function g5SearchAnalysisScope(item){
  return item.productId?item.rows.map(row=>row.sourceRow).join(','):'company';
}
function g5SearchApplicableReview(item){
  if(!item)return null;
  const review=item.doc.searchAnalysisV1?.[g5EvalStable([item.productId])];
  return review?.scope===g5SearchAnalysisScope(item)?review:null;
}
function g5SearchAnalysisHtml(session,item,group){
  const review=g5SearchApplicableReview(item);
  if(!review)return '<p>Запустите ИИ-анализ, чтобы получить рекомендации по этой редакции. Выбор группы не запускает ИИ.</p>';
  const list=review.actions.filter(action=>!group||action.group===group);
  const shared=group&&review.actions.some(action=>!action.group);
  const kinds={campaign:'Кампания',group:'Группа',ad:'Объявление',query:'Поисковый запрос',keyword:'Ключевая фраза'};
  const proof={observed:'Наблюдаемый факт',insufficient:'Недостаточно данных',hypothesis:'Гипотеза для проверки'};
  const priority={high:'Высокий',medium:'Средний',low:'Низкий'};
  return `${!group&&review.findings.length?`<ul>${review.findings.map(row=>`<li>Гипотеза · ${escapeHtml(row.text)}</li>`).join('')}</ul>`:''}
    ${!group&&review.questions.length?`<ul>${review.questions.map(row=>`<li>Что уточнить · ${escapeHtml(row.question)}. ${escapeHtml(row.why||'')}</li>`).join('')}</ul>`:''}
    ${shared?'<p class="gate5-muted">Общие задачи доступны при выборе всех групп. Они не относятся к отдельной группе.</p>':''}
    ${list.length?'':'<p>Для выбранной области нет подтверждённых задач в этом анализе.</p>'}
    ${list.map(action=>{
      const done=action.steps.filter(step=>action.checked?.[step.id]).length;
      return `<article class="g5-search-recommendation"><header class="g5-search-header"><div><h5>${escapeHtml(action.what)}</h5>
        <p>${priority[action.priority]} приоритет · ${proof[action.proof]}</p></div><span>${done} / ${action.steps.length}</span></header>
        <p>${escapeHtml(kinds[action.object_kind]||'Объект')} · №${escapeHtml(item.campaign.cabinetId)}${action.group?' · группа №'+escapeHtml(action.group):''} · ${escapeHtml(action.object_id)}</p>
        <p>${escapeHtml(G5_SEARCH_METRICS[action.metric]||action.metric)} · ${escapeHtml(g5SearchNumber(action.metric,+action.observed,item.meta.currency))} · ${escapeHtml(item.meta.periodStart)} — ${escapeHtml(item.meta.periodEnd)} · ${action.source_row?'строка XLSX '+escapeHtml(action.source_row):'итог области отчёта'}</p>
        <p>${escapeHtml(action.why)} ${escapeHtml(action.reasoning)}</p>
        <p><strong>Где нажать / Как проверить</strong> · <a href="https://direct.yandex.ru/" target="_blank" rel="noopener noreferrer">Яндекс Директ</a> ·
        <a href="${G5_EVAL_DOCS.yandex.url}" target="_blank" rel="noopener noreferrer">Справка</a></p>
        <div class="g5-search-checks">${action.steps.map(step=>`<label><input type="checkbox" data-g5-search-check="${escapeAttr(step.id)}" data-search-task="${escapeAttr(action.id)}"${action.checked?.[step.id]?' checked':''}${session.busy?' disabled':''}> ${escapeHtml(step.text)}</label>`).join('')}</div>
        ${action.copyValue?`<button type="button" class="btn secondary" data-g5-search-action="copy" data-search-task="${escapeAttr(action.id)}">Скопировать значение</button>`:''}
        ${action.adCopy?.length?`<div data-g5-search-ad-copy><p>Черновики. Проверьте текущий текст и посадочную перед ручным тестом. <a href="https://yandex.ru/support/direct/ru/efficiency/text-and-title" target="_blank" rel="noopener noreferrer">Ограничения Яндекс Директа</a></p>
          ${action.adCopy.map((variant,index)=>`<div><h6>Вариант ${index+1}</h6>
            ${[['headline','Заголовок'],['text','Текст']].map(([key,title])=>`<p><strong>${title}</strong> · ${escapeHtml(variant[key])}</p>
            <button type="button" class="btn secondary" data-g5-search-action="copy" data-search-task="${escapeAttr(action.id)}" data-search-variant="${index}" data-search-field="${key}">Скопировать ${title.toLowerCase()}</button>`).join('')}
            <p class="gate5-muted">Из исходного объявления · «${escapeHtml(variant.quote)}»</p></div>`).join('')}</div>`:''}
        <p><strong>Сверка</strong> · ${escapeHtml(action.check)}</p>
        <p><strong>Контроль эффективности</strong> · ${escapeHtml(action.review_after)}. ${escapeHtml(action.expected)} Сравните с новой сопоставимой выгрузкой. Отметки не подтверждают изменения в кабинете или их эффект.</p>
        ${item.snapshot?`<button type="button" class="btn secondary" data-g5-eval-source="gate-4">Открыть Gate 3 «Реализация»</button>`:''}</article>`;
    }).join('')}`;
}

function g5SearchHost(session){
  if(session.workspace!==state||session.projectId!==activeProjectId||activeGateId!=='gate-5')return null;
  return [...els.contentArea.querySelectorAll('[data-g5-search-panel]')].find(node=>
    node.dataset.g5SearchPanel===session.kind&&node.dataset.productId===session.productId);
}
function g5SearchPaint(session){
  const host=g5SearchHost(session);
  if(!host)return;
  host.innerHTML=g5SearchPanel(session);
}
function g5SearchMessage(session,message){
  session.message=message;
  const status=g5SearchHost(session)?.querySelector('[data-g5-search-message]');
  if(status)status.textContent=message;
}
function g5SearchEventSession(target){
  if(activeGateId!=='gate-5')return null;
  const panel=target?.closest?.('[data-g5-search-panel]');
  return panel?g5SearchSession(state,panel.dataset.productId,panel.dataset.g5SearchPanel):null;
}
async function g5SearchLoad(session,files){
  session.busy=true;session.draft=null;session.message='Проверяем XLSX…';g5SearchPaint(session);
  try{
    const parsed=[];
    for(const file of files){
      try{
        if(!/\.xlsx$/iu.test(file.name))throw Error('Поддерживается формат XLSX.');
        const bytes=await file.arrayBuffer();
        const {sheets}=await g5ReadYandexFile({name:file.name,arrayBuffer:async()=>bytes});
        const payload=g5SearchPrepare(file.name,sheets,session.kind);
        const base64=await new Promise((resolve,reject)=>{
          const reader=new FileReader();
          reader.onerror=()=>reject(Error('Не удалось прочитать оригинал.'));
          reader.onload=()=>resolve(String(reader.result).split(',')[1]);
          reader.readAsDataURL(new Blob([bytes]));
        });
        parsed.push({payload,base64,digest:await g5SearchDigest(bytes),singleWorksheet:Object.keys(sheets).length===1});
      }catch(error){throw Error(file.name+' — '+error.message);}
    }
    session.draft=parsed;session.message='Проверьте параметры выгрузки.';
  }catch(error){session.message=error.message;}finally{session.busy=false;g5SearchPaint(session);}
}
async function g5SearchSubmit(session,values){
  session.busy=true;session.message='Сохраняем отчёт…';g5SearchPaint(session);
  try{
    let selected='';
    const saved=await g5SearchPersist(session.workspace,session.projectId,workspace=>{
      const mappings=Object.fromEntries([...values].filter(([key])=>key.startsWith('campaign-')).map(([key,id])=>[key.slice(9),id]));
      const next=g5SearchCommitBatch(workspace,session.draft,session.productId,values.has('placement'),mappings,values.has('revision'));
      selected=(next?.yandexDirect?.imports||[]).at(-1)?.id||'';
      if(next===workspace.gate5)return null;
      return current=>({...current,reports:next.reports,links:next.links,campaignRegistry:next.campaignRegistry,
        periodSnapshots:next.periodSnapshots,yandexDirect:{...current?.yandexDirect,imports:next.yandexDirect.imports}});
    });
    if(saved){session.docId=selected;session.group='';session.page=0;}
    session.draft=null;
    session.message=saved?'Отчёт и оригинал XLSX сохранены.':'Такой отчёт уже сохранён. Дубликат не добавлен.';
  }catch(error){session.message=error.message;}finally{session.busy=false;g5SearchPaint(session);}
}
function g5SearchDownload(item){
  if(!item.downloadAllowed||!item.doc.originalXlsxV1?.base64)return;
  const bytes=Uint8Array.from(atob(item.doc.originalXlsxV1.base64),c=>c.charCodeAt(0));
  const blob=new Blob([bytes],{type:'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet'});
  const url=URL.createObjectURL(blob), a=document.createElement('a');
  a.href=url;a.download=item.doc.fileName;a.click();setTimeout(()=>URL.revokeObjectURL(url),2000);
}
async function g5SearchAnalyze(session){
  const {item,docs}=g5SearchModel(session);
  if(!item)return;
  session.busy=true;session.message='Готовим анализ по всем подтверждённым группам…';g5SearchPaint(session);
  try{
    const {context,sources,batches,signature}=g5SearchAnalysisContext(session.workspace,item,session.kind,docs);
    const digest=await g5SearchDigest(signature),key=g5EvalStable([session.productId]);
    if(item.doc.searchAnalysisV1?.[key]?.digest===digest){
      session.opened.add('analysis');session.message='Показан сохранённый анализ. Новый запрос не отправлен.';return;
    }
    const actions=new Map(),findings=[],questions=[];
    for(const batch of batches){
      if(!g5SearchHost(session))throw Error('Инструмент больше не открыт. Анализ не сохранён.');
      const answer=await guruAiRequest({mode:'gate0_improve',domain:'gate4_optimization',phase:'analyze',
        request_scope:g5EvalStable([session.projectId,'gate-5',session.productId,session.kind,item.doc.id]),
        project:{...context,sources:batch,directAnalysis:true}});
      if(answer.evaluation_profile!==1||answer.direct_profile!==1||answer.search_report_profile!==2||!Array.isArray(answer.actions)||
         !Array.isArray(answer.findings)||!Array.isArray(answer.questions))throw Error('ИИ вернул неподтверждённый формат анализа.');
      const known=new Map(batch.map(source=>[source.id,source]));
      for(const row of answer.actions){
        const valid=g5SearchAction(row,known.get(row?.observation_id),item,session.kind);
        if(valid&&!actions.has(valid.id))actions.set(valid.id,valid);
      }
      findings.push(...answer.findings.filter(row=>g5EvalText(row?.text)&&row.source_ids?.length&&row.source_ids.every(id=>known.has(id))));
      questions.push(...answer.questions.filter(row=>g5EvalText(row?.question)));
    }
    if(!actions.size&&!findings.length&&!questions.length)throw Error('ИИ не вернул рекомендаций или диагностических выводов с подтверждённым источником.');
    const current=g5SearchModel(session);
    if(!g5SearchHost(session)||!current.item||current.item.doc.id!==item.doc.id||
       g5SearchAnalysisContext(session.workspace,current.item,session.kind,current.docs).signature!==signature)
      throw Error('Источники изменились во время анализа. Прежний результат сохранён.');
    const reviewedAt=new Date().toISOString();
    const written=await g5SearchPersist(session.workspace,session.projectId,()=>{
      if(!g5SearchHost(session))throw Error('Инструмент больше не открыт. Анализ не сохранён.');
      return current=>g5SearchUpdateDocument(current,item.doc.id,doc=>g5SearchAnalysisDocument(doc,key,
        {digest,sourceCount:sources.length,at:reviewedAt,scope:g5SearchAnalysisScope(item),actions:[...actions.values()],findings,questions}));
    });
    if(!written)throw Error('Анализ не сохранён.');
    session.opened.add('analysis');session.message='Анализ сохранён.';
  }catch(error){session.message=error.message;}finally{session.busy=false;g5SearchPaint(session);}
}
async function g5SearchCheck(session,field){
  const {item}=g5SearchModel(session),key=g5EvalStable([session.productId]);
  const check=field.dataset.g5SearchCheck, id=field.dataset.searchTask, checked=field.checked;
  if(!item)return;
  session.busy=true;g5SearchPaint(session);
  try{
    await g5SearchPersist(session.workspace,session.projectId,()=>current=>g5SearchUpdateDocument(current,item.doc.id,doc=>{
      const review=doc.searchAnalysisV1?.[key];
      if(review?.scope!==g5SearchAnalysisScope(item)||!review?.actions.some(action=>action.id===id&&action.steps.some(step=>step.id===check)))throw Error('Рекомендация уже изменена.');
      return {...doc,searchAnalysisV1:{...doc.searchAnalysisV1,[key]:{...review,
        actions:review.actions.map(action=>action.id===id?{...action,checked:{...action.checked,[check]:checked}}:action)}}};
    }));
    session.message='Отметка сохранена.';
  }catch(error){session.message=error.message;}finally{session.busy=false;g5SearchPaint(session);}
}
// Legacy Gate4 submits cannot replace the canonical arrays while the shared
// save barrier owns them. Navigation and unrelated form edits remain enabled.
for(const type of ['submit','change','click'])document.addEventListener(type,event=>{
  if(!g5SearchWriting.has(state))return;
  const target=event.target;
  const legacy=target?.closest?.('.g5-evaluation [data-g5-eval-tool]:not([data-g5-eval-tool="yandex_search"])');
  if(legacy&&!target.closest('summary')&&(type!=='click'||target.closest('button:not([data-g5-eval-source])'))){
    event.preventDefault();event.stopImmediatePropagation();
  }
},true);
document.addEventListener('toggle',event=>{
  const detail=event.target;
  if(!detail?.matches?.('[data-g5-search-disclosure]')||!detail.isConnected)return;
  const session=g5SearchEventSession(detail);
  if(!session)return;
  const id=detail.dataset.g5SearchDisclosure;
  if(detail.open){
    if(session.opened.has(id))return;
    session.opened.add(id);
    detail.querySelector('[data-g5-search-body]').innerHTML=g5SearchDisclosureBody(session,id,g5SearchModel(session));
  }else if(session.opened.delete(id))detail.querySelector('[data-g5-search-body]').replaceChildren();
},true);
document.addEventListener('change',event=>{
  const field=event.target,session=g5SearchEventSession(field);
  if(!session||session.busy)return;
  if(field.matches('[data-g5-search-files]')&&field.files?.length)void g5SearchLoad(session,[...field.files]);
  else if(field.matches('[data-g5-search-group]')){session.group=field.value;session.page=0;g5SearchPaint(session);}
  else if(field.matches('[data-g5-search-check]'))void g5SearchCheck(session,field);
});
document.addEventListener('submit',event=>{
  const form=event.target,session=g5SearchEventSession(form);
  if(!session||!form.matches('[data-g5-search-confirm]'))return;
  event.preventDefault();
  if(!session.busy&&session.draft?.length)void g5SearchSubmit(session,new FormData(form));
});
document.addEventListener('click',event=>{
  const action=event.target?.closest?.('[data-g5-search-action]'),session=g5SearchEventSession(action);
  if(!session||!action)return;
  const key=action.dataset.g5SearchAction;
  if(session.busy&&key!=='download')return;
  if(key==='upload')return g5SearchHost(session)?.querySelector('[data-g5-search-files]').click();
  if(key==='cancel'){session.draft=null;session.message='';return g5SearchPaint(session);}
  if(key==='analyze')return void g5SearchAnalyze(session);
  if(key==='prev'||key==='next'){
    session.page=Math.max(0,session.page+(key==='next'?1:-1));return g5SearchPaint(session);
  }
  const {docs,item}=g5SearchModel(session);
  if(key==='copy'){
    const review=g5SearchApplicableReview(item);
    const task=review?.actions.find(row=>row.id===action.dataset.searchTask);
    const field=action.dataset.searchField;
    const value=['headline','text'].includes(field)?task?.adCopy?.[Number(action.dataset.searchVariant)]?.[field]:task?.copyValue;
    if(value)navigator.clipboard.writeText(value).then(()=>g5SearchMessage(session,'Значение скопировано.'),
      ()=>g5SearchMessage(session,'Браузер не разрешил копирование.'));
    return;
  }
  const selected=docs.find(row=>row.doc.id===action.dataset.searchDoc);
  if(!selected)return;
  if(key==='download')g5SearchDownload(selected);
  if(key==='open'){session.docId=selected.doc.id;session.group='';session.page=0;g5SearchPaint(session);}
});
