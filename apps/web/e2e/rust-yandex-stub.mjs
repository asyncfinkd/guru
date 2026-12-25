import { createServer } from 'node:http';

/**
 * Synthetic project sites: `reports` arrives connected with finished statistics, `setup` only authorized and
 * `traffic` connected with campaigns confirmed for its pages.
 */
export const REPORTS_SITE = 'https://reports.example.test/';
export const SETUP_SITE = 'https://setup.example.test/';
export const TRAFFIC_SITE = 'https://traffic.example/';
/** The advertiser that invited the token's `CHIEF` representative; the token's own cabinet has no setup ads. */
export const MANAGED_LOGIN = 'setup-ads';

const hostId = (site) => `https:${new URL(site).hostname}:443`;
const HOSTS = [SETUP_SITE, TRAFFIC_SITE];
const REPORTS_CAMPAIGN = 7101;
const SETUP_CAMPAIGNS = [7201, 7202];
/** The product page's campaign follows another goal, the home page's campaign another counter and no goal. */
export const TRAFFIC_CAMPAIGNS = { product: 7301, home: 7302 };

const counter = (id, name, site) => ({
  id,
  name,
  site,
  owner_login: 'synthetic-owner',
  permission: 'own',
});
const counters = [
  counter(1001, 'Reports', 'reports.example.test'),
  counter(2001, 'Setup main', 'setup.example.test'),
  counter(2002, 'Setup spare', 'setup.example.test'),
  counter(3001, 'Traffic', 'traffic.example'),
];
const goals = [
  {
    id: 501,
    name: 'Заказ',
    type: 'url',
    conditions: [{ type: 'exact', url: '/thanks' }],
  },
  { id: 502, name: 'Звонок', type: 'call' },
  { id: 503, name: 'Старая цель', type: 'action', status: 'Deleted' },
];
/** Ecommerce item IDs that Metrika saw. */
const items = { 'SKU-1': 'Эфиопия 250 г', 'SKU-2': 'Эфиопия 1 кг' };
const client = (ClientId, Login) => ({
  ClientId,
  Login,
  Currency: 'RUB',
  Type: 'CLIENT',
  Representatives: [{ Login, Role: 'CHIEF' }],
});
const campaign = (Id, Name, TextCampaign) => ({
  Id,
  Name,
  State: 'ON',
  Status: 'ACCEPTED',
  Type: 'TEXT_CAMPAIGN',
  TextCampaign,
});
const strategy = (Search) => ({
  Search,
  Network: { BiddingStrategyType: 'SERVING_OFF' },
});
const ownCampaigns = [
  campaign(REPORTS_CAMPAIGN, 'Reports search'),
  campaign(TRAFFIC_CAMPAIGNS.product, 'Traffic product', {
    CounterIds: { Items: [3001] },
    BiddingStrategy: strategy({
      BiddingStrategyType: 'AVERAGE_CPA',
      AverageCpa: { GoalId: 501 },
    }),
  }),
  campaign(TRAFFIC_CAMPAIGNS.home, 'Traffic home', {
    CounterIds: { Items: [1001] },
    BiddingStrategy: strategy({ BiddingStrategyType: 'WB_MAXIMUM_CLICKS' }),
  }),
];
const ad = (Id, CampaignId, Href) => ({
  Id,
  CampaignId,
  AdGroupId: Id + 10,
  Type: 'TEXT_AD',
  TextAd: { Href },
});

/** The product campaign's one Search group, as the paid tools read it. */
const productAd = ad(4, TRAFFIC_CAMPAIGNS.product, `${TRAFFIC_SITE}ethiopia`);
Object.assign(productAd, { State: 'ON', Status: 'ACCEPTED' });
Object.assign(productAd.TextAd, { Title: 'Эфиопия', Text: 'Свежая обжарка' });
const groupRow = { CampaignId: productAd.CampaignId };
const adGroups = [
  {
    ...groupRow,
    Id: productAd.AdGroupId,
    Name: 'Кофе Эфиопия',
    NegativeKeywords: { Items: ['растворимый'] },
  },
];
const keywords = [
  {
    ...groupRow,
    Id: 61,
    AdGroupId: productAd.AdGroupId,
    Keyword: 'кофе эфиопия',
    State: 'ON',
    Status: 'ACCEPTED',
  },
];
const setupCampaigns = SETUP_CAMPAIGNS.map((id) => campaign(id, `Setup ${id}`));
const ads = [
  ad(1, SETUP_CAMPAIGNS[0], `${SETUP_SITE}menu?utm_source=yandex`),
  ad(2, SETUP_CAMPAIGNS[1], 'https://other.example.test/'),
  ad(3, REPORTS_CAMPAIGN, REPORTS_SITE),
  productAd,
  ad(5, TRAFFIC_CAMPAIGNS.home, TRAFFIC_SITE),
];

/** The rows whose campaign or group the request names; all of them without a list. */
function selected(rows, key, body) {
  const { Ids, CampaignIds, AdGroupIds } =
    JSON.parse(body).params.SelectionCriteria;
  if (AdGroupIds)
    return rows.filter(({ AdGroupId }) => AdGroupIds.includes(AdGroupId));
  const wanted = Ids ?? CampaignIds;
  return wanted ? rows.filter((row) => wanted.includes(row[key])) : rows;
}

const tsv = (...rows) => rows.map((row) => `${row.join('\t')}\n`).join('');
const days = (from, to) => (Date.parse(to) - Date.parse(from)) / 86_400_000 + 1;

/** Direct reports of the selected campaigns, by the columns the API asks for. */
function report({ params }) {
  const { DateFrom, DateTo, Filter = [] } = params.SelectionCriteria;
  const n = days(DateFrom, DateTo);
  const ids = Filter.find(({ Field }) => Field === 'CampaignId')?.Values;
  const rows = ownCampaigns.filter(
    ({ Id }) => ids?.includes(String(Id)) ?? true,
  );
  const values = ({ Id, Name }) => ({
    CampaignId: Id,
    CampaignName: Name,
    AdGroupId: 551,
    AdId: 9001,
    AdNetworkType: 'SEARCH',
    Slot: 'OTHER',
    Query: 'synthetic coffee',
    Impressions: 1000 * n,
    Clicks: 50 * n,
    Cost: 100 * n,
    Conversions: 3,
  });
  return tsv(
    params.FieldNames,
    ...rows
      .map(values)
      .map((row) => params.FieldNames.map((field) => row[field] ?? '--')),
  );
}

/** Metrika statistics; every answer echoes the query, as the API requires. */
function statistics(url) {
  const q = Object.fromEntries(url.searchParams);
  const metrics = q.metrics.split(',');
  const row = (metric, ...names) => ({
    dimensions: names.map((name) => ({ name })),
    metrics: [metric],
  });
  let data = [];
  // One marked control view, at a local time of the counter's zone.
  if (q.dimensions === 'ym:pv:URL,ym:pv:dateTime')
    data = [row(1, q.filters.split("'")[1], '2026-12-21 20:59:00')];
  if (q.dimensions === 'ym:s:productID,ym:s:productName')
    data = Object.entries(items)
      .filter(([id]) => q.filters.includes(`'${id}'`))
      .map(([id, name]) => row(4, id, name));
  // Only the totals reads have calendar bounds on both sides.
  const n = q.date2 === 'today' ? 1 : days(q.date1, q.date2);
  return {
    query: {
      ids: [Number(q.ids ?? q.id)],
      date1: q.date1,
      date2: q.date2,
      metrics,
      dimensions: q.dimensions ? q.dimensions.split(',') : [],
      filters: q.filters,
    },
    data,
    total_rows: data.length,
    totals: metrics.map((metric) =>
      metric === 'ym:s:visits' ? 100 * n : 80 * n,
    ),
    sampled: false,
    data_lag: 60,
  };
}

/** The Webmaster reads of one verified host. */
function webmasterHost(site, read) {
  switch (read) {
    case '':
      return { host_id: hostId(site), verified: true };
    case '/verification':
      return { verification_state: 'VERIFIED' };
    case '/summary':
      return {
        sqi: 30,
        searchable_pages_count: 48,
        excluded_pages_count: 2,
        site_problems: { FATAL: 0, CRITICAL: 1 },
      };
    case '/diagnostics':
      return {
        problems: {
          NO_SITEMAPS: { severity: 'POSSIBLE_PROBLEM', state: 'PRESENT' },
          DNS_ERROR: { severity: 'FATAL', state: 'ABSENT' },
        },
      };
    case '/sitemaps':
      return {
        sitemaps: [
          {
            sitemap_id: 'a',
            sitemap_url: `${site}sitemap.xml`,
            last_access_date: '2026-12-01T10:00:00.000+03:00',
            errors_count: 2,
          },
        ],
      };
    default:
      return undefined;
  }
}

function answer(method, url, headers, body) {
  const json = (value) => ({ json: value });
  const direct = (result) => json({ result });
  const managed = headers['client-login'] === MANAGED_LOGIN;
  const root = '/v4/user/555/hosts/';
  if (method === 'GET' && url.pathname.startsWith(root)) {
    const [id, ...read] = url.pathname.slice(root.length).split('/');
    const site = HOSTS.find((s) => hostId(s) === decodeURIComponent(id));
    const value =
      site && webmasterHost(site, read.map((part) => `/${part}`).join(''));
    return value && json(value);
  }
  switch (`${method} ${url.pathname}`) {
    case 'POST /token':
      return json({
        access_token: 'synthetic-access',
        refresh_token: 'synthetic-refresh',
        expires_in: 3600,
        token_type: 'bearer',
      });
    case 'POST /revoke_token':
      return json({});
    case 'GET /info':
      return json({ id: '4242', login: 'synthetic-owner' });
    case 'GET /v4/user':
      return json({ user_id: 555 });
    case 'GET /v4/user/555/hosts':
      return json({
        hosts: HOSTS.map((site) => ({
          host_id: hostId(site),
          ascii_host_url: site,
          verified: true,
        })),
      });
    case 'GET /management/v1/counters':
      return json({ rows: counters.length, counters });
    case 'GET /management/v1/counter/1001':
      return json({
        counter: { ...counters[0], time_zone_name: 'Europe/Moscow' },
      });
    case 'GET /management/v1/counter/2001':
      return json({
        counter: { ...counters[1], time_zone_name: 'Europe/Moscow' },
      });
    case 'GET /management/v1/counter/3001':
      return json({ counter: { ...counters[3], visit_threshold: 1800 } });
    case 'GET /management/v1/counter/3001/goals':
      return json({ goals });
    case 'GET /stat/v1/data':
      return json(statistics(url));
    case 'POST /json/v5/clients':
      return direct({ Clients: [client(3001, 'synthetic-owner')] });
    case 'POST /json/v501/clients':
      return managed
        ? direct({ Clients: [client(3002, MANAGED_LOGIN)] })
        : undefined;
    case 'POST /json/v501/campaigns':
      return direct({
        Campaigns: selected(
          managed ? setupCampaigns : ownCampaigns,
          'Id',
          body,
        ),
      });
    case 'POST /json/v501/ads':
      return direct({ Ads: selected(ads, 'CampaignId', body) });
    case 'POST /json/v501/adgroups':
      return direct({ AdGroups: selected(adGroups, 'Id', body) });
    case 'POST /json/v501/keywords':
      return direct({ Keywords: selected(keywords, 'Id', body) });
    case 'POST /json/v501/reports':
      return { text: report(JSON.parse(body)) };
    default:
      return undefined;
  }
}

/** A loopback Yandex for the local API started with `YANDEX_API_BASE`: no request leaves the machine. */
export async function startYandexStub(port) {
  const unexpected = [];
  const server = createServer(async (request, response) => {
    let body = '';
    for await (const chunk of request) body += chunk;
    const url = new URL(request.url, 'http://127.0.0.1');
    const result = answer(request.method, url, request.headers, body);
    if (!result) unexpected.push(`${request.method} ${url.pathname}`);
    response.writeHead(result ? 200 : 404, {
      'content-type': result?.text
        ? 'text/tab-separated-values'
        : 'application/json',
    });
    response.end(result?.text ?? JSON.stringify(result?.json ?? {}));
  });
  await new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(port, '127.0.0.1', resolve);
  });
  return {
    unexpected,
    close() {
      server.closeAllConnections();
      return new Promise((resolve) => server.close(resolve));
    },
  };
}
