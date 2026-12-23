import { createServer } from 'node:http';

/** Two synthetic project sites: `reports` arrives connected with finished statistics, `setup` only authorized. */
export const REPORTS_SITE = 'https://reports.example.test/';
export const SETUP_SITE = 'https://setup.example.test/';
/** The advertiser that invited the token's `CHIEF` representative; the token's own cabinet has no setup ads. */
export const MANAGED_LOGIN = 'setup-ads';

const HOST_ID = 'https:setup.example.test:443';
const HOST = `/v4/user/555/hosts/${encodeURIComponent(HOST_ID)}`;
const REPORTS_CAMPAIGN = 7101;
const SETUP_CAMPAIGNS = [7201, 7202];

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
];
const client = (ClientId, Login) => ({
  ClientId,
  Login,
  Currency: 'RUB',
  Type: 'CLIENT',
  Representatives: [{ Login, Role: 'CHIEF' }],
});
const campaign = (Id, Name) => ({
  Id,
  Name,
  State: 'ON',
  Status: 'ACCEPTED',
  Type: 'TEXT_CAMPAIGN',
});
const ad = (Id, CampaignId, Href) => ({
  Id,
  CampaignId,
  AdGroupId: Id + 10,
  Type: 'TEXT_AD',
  TextAd: { Href },
});

const tsv = (...rows) => rows.map((row) => `${row.join('\t')}\n`).join('');
const days = (from, to) => (Date.parse(to) - Date.parse(from)) / 86_400_000 + 1;

/** Direct reports of the one reports campaign, by the columns the API asks for. */
function report({ params }) {
  const { DateFrom, DateTo } = params.SelectionCriteria;
  const n = days(DateFrom, DateTo);
  const values = {
    CampaignId: REPORTS_CAMPAIGN,
    CampaignName: 'Reports search',
    AdGroupId: 551,
    AdId: 9001,
    AdNetworkType: 'SEARCH',
    Slot: 'OTHER',
    Query: 'synthetic coffee',
    Impressions: 1000 * n,
    Clicks: 50 * n,
    Cost: 100 * n,
    Conversions: 3,
  };
  return tsv(
    params.FieldNames,
    params.FieldNames.map((field) => values[field] ?? '--'),
  );
}

function answer(method, url, headers, body) {
  const json = (value) => ({ json: value });
  const direct = (result) => json({ result });
  const managed = headers['client-login'] === MANAGED_LOGIN;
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
        hosts: [
          { host_id: HOST_ID, ascii_host_url: SETUP_SITE, verified: true },
        ],
      });
    case `GET ${HOST}`:
      return json({ host_id: HOST_ID, verified: true });
    case `GET ${HOST}/verification`:
      return json({ verification_state: 'VERIFIED' });
    case `GET ${HOST}/summary`:
      return json({
        sqi: 30,
        searchable_pages_count: 48,
        excluded_pages_count: 2,
        site_problems: { FATAL: 0, CRITICAL: 1 },
      });
    case 'GET /management/v1/counters':
      return json({ rows: counters.length, counters });
    case 'GET /management/v1/counter/1001':
      return json({
        counter: { ...counters[0], time_zone_name: 'Europe/Moscow' },
      });
    case 'GET /stat/v1/data': {
      const q = Object.fromEntries(url.searchParams);
      const n = days(q.date1, q.date2);
      const metrics = q.metrics.split(',');
      return json({
        query: {
          ids: [Number(q.ids ?? q.id)],
          date1: q.date1,
          date2: q.date2,
          metrics,
          dimensions: q.dimensions ? q.dimensions.split(',') : [],
          filters: q.filters,
        },
        data: [],
        total_rows: 0,
        totals: metrics.map((metric) =>
          metric === 'ym:s:visits' ? 100 * n : 80 * n,
        ),
        sampled: false,
        data_lag: 60,
      });
    }
    case 'POST /json/v5/clients':
      return direct({ Clients: [client(3001, 'synthetic-owner')] });
    case 'POST /json/v501/clients':
      return managed
        ? direct({ Clients: [client(3002, MANAGED_LOGIN)] })
        : undefined;
    case 'POST /json/v501/campaigns':
      return direct({
        Campaigns: managed
          ? SETUP_CAMPAIGNS.map((id) => campaign(id, `Setup ${id}`))
          : [campaign(REPORTS_CAMPAIGN, 'Reports search')],
      });
    case 'POST /json/v501/ads':
      return direct({
        Ads: managed
          ? [
              ad(1, SETUP_CAMPAIGNS[0], `${SETUP_SITE}menu?utm_source=yandex`),
              ad(2, SETUP_CAMPAIGNS[1], 'https://other.example.test/'),
            ]
          : [ad(3, REPORTS_CAMPAIGN, REPORTS_SITE)],
      });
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
