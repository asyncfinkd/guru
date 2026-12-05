'use strict';
// Provider adapters. Credentials never leave the server; request paths are fixed.
const crypto = require('node:crypto');
const {GuruPassportPeriods}=require('./platform-relations.js');
const DAY = 86400000;
const WORDSTAT_END = '2026-10-07';
const OAUTH_SCOPE = Object.freeze({ metrika: 'metrika:read', direct: 'direct:api' });
const SOURCES = new Set(['webmaster', 'metrika', 'direct', 'wordstat']);
const error = (code, retryAfter = 0) => Object.assign(new Error(code), { code, retryAfter });
const day = value => new Date(value).toISOString().slice(0, 10);
const date = value => typeof value === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(value) &&
  Number.isFinite(Date.parse(value)) && day(Date.parse(value)) === value ? value : '';
const id = value => (typeof value === 'string' || Number.isSafeInteger(value)) && /^[1-9]\d{0,19}$/.test(String(value)) ? String(value) : '';
const login = value => typeof value === 'string' && /^[a-z\d][a-z\d._-]{0,99}$/i.test(value) ? value.toLowerCase() : '';
const hash = value => crypto.createHash('sha256').update(JSON.stringify(value)).digest('hex');
const digest = value => crypto.createHash('sha256').update(value).digest('hex');
const wordstatKey = (namespace,projectId) => digest(namespace)+':webmaster:wordstat:'+digest(projectId);
const bounded = (value, n) => typeof value === 'string' && value.length <= n ? value : '';
const num = value => typeof value === 'number' && Number.isFinite(value) && value >= 0;
const count = value => Number.isSafeInteger(value) && value >= 0;
function dateInZone(time, zone) {
  try {
    const parts = new Intl.DateTimeFormat('en-CA', { timeZone: zone, year: 'numeric', month: '2-digit', day: '2-digit' }).formatToParts(new Date(time));
    return ['year', 'month', 'day'].map(key => parts.find(part => part.type === key).value).join('-');
  } catch { throw error('api_schema'); }
}
function window30(now, zone, anchor) {
  const end = day(Date.parse(dateInZone(now, zone)) - DAY);
  if (anchor && (!date(anchor.end) || day(Date.parse(anchor.end) - 29 * DAY) !== anchor.start || anchor.end > end))
    throw error('invalid_period');
  return anchor ? { start: anchor.start, end: anchor.end } : { start: day(Date.parse(end) - 29 * DAY), end };
}
function measurementPeriods(now, zone, start) {
  if (!date(start)) return null;
  const today = Date.parse(dateInZone(now, zone));
  const launch = Date.parse(start);
  const days = Math.min(30, (today-launch)/DAY);
  if (days <= 0) return null;
  const before = {start:day(launch-30*DAY),end:day(launch-DAY)};
  return {start, days, current:{start:day(today-days*DAY),end:day(today-DAY)}, before,
    comparison:{start:day(launch-days*DAY),end:before.end}};
}
const evaluation=GuruPassportPeriods.verify;
const evaluationPair=GuruPassportPeriods.pair;
function evaluationRanges(plan, now, zone) {
  return GuruPassportPeriods.windows(plan,dateInZone(now,zone));
}
function evaluationPrefix(rows, period) {
  const dates=new Set(rows.flatMap(row=>Array.isArray(row?.details?.days)?row.details.days.map(point=>point[0]):[]));
  let at=Date.parse(period.start),end=Date.parse(period.end),last='';
  for(;at<=end&&dates.has(day(at));at+=DAY)last=day(at);
  return last;
}
const TRACKING = 'utm_(?:source|medium|campaign|term|content|id)';
function exactUrl(raw, target, catalog = true) {
  try {
    const url = new URL(raw);
    if (typeof raw !== 'string' || raw.length > 1024 || url.origin !== new URL(target).origin ||
        url.username || url.password || url.hash || !catalog && (url.search || url.pathname === '/')) return '';
    if (!catalog) return url.href;
    const retained = url.search.slice(1).split('&').filter(pair=>pair && !new RegExp('^'+TRACKING+'=','i').test(pair));
    if (url.pathname === '/' && !retained.length) return '';
    return url.origin + url.pathname + (retained.length?'?'+retained.join('&'):'');
  } catch { return ''; }
}
function inputs(input, target) {
  const source = input.source;
  if (!SOURCES.has(source)) throw error('invalid_source');
  const hostname = new URL(target).hostname;
  const asArray = (value, n) => Array.isArray(value) && value.length <= n ? value : [];
  const goal = id(input.goal);
  const catalogV2 = input.catalogV2 === true && (['metrika','webmaster'].includes(source)||source==='direct'&&input.v7===true);
  const directV7=source==='direct'&&catalogV2;
  const groups = new Map(), duplicates = new Set(), duplicateIds = new Set(), seenIds = new Set(), seenUrls = new Set();
  const capacity=catalogV2?(input.v7===true?1024:200):40;
  if(catalogV2&&input.v7===true&&Array.isArray(input.products)&&input.products.length>capacity)throw error('catalog_too_large');
  for (const row of asArray(input.products,capacity)) {
    if (!row || typeof row.productId !== 'string' || !(catalogV2&&input.v7===true?/^(?:category:)?[\w-]{1,180}$/:/^[\w-]{1,180}$/).test(row.productId)) continue;
    const url = exactUrl(row.url, target, catalogV2);
    if (!url && (!directV7||row.url)) continue;
    if (url&&seenUrls.has(url)) duplicates.add(url);
    if (url)seenUrls.add(url);
    if (seenIds.has(row.productId)) duplicateIds.add(row.productId);
    seenIds.add(row.productId);
    groups.set(directV7?row.productId:url, { productId: row.productId, url,
      ...(directV7&&row.sharedLanding===true?{sharedLanding:true}:{}),
      ...(catalogV2 ? {start:date(row.start),goal:id(row.goal),history:row.history===true,...(input.v7===true?{evaluation:evaluation(row.evaluation),skipBaseline:row.skipBaseline===true}:{})} : {}) });
  }
  const products = [...groups.values()].filter(row=>!duplicateIds.has(row.productId)&&(directV7||!duplicates.has(row.url)))
    .map(row=>directV7&&duplicates.has(row.url)?{...row,sharedLanding:true}:row)
    .sort((a,b) => a.productId.localeCompare(b.productId));
  const directOwnership=source==='direct'&&catalogV2?asArray(input.directOwnership,1500).flatMap(row=>{
    const campaign=id(row?.campaign),group=id(row?.group),ad=id(row?.ad);
    const start=date(row?.start),end=date(row?.end),owner=bounded(row?.owner,180);
    const url=exactUrl(row?.url,target),category=bounded(row?.category,180);
    if(!campaign||row.ad&&(!ad||!group)||row.group&&!group||!group&&(!category||owner||row.source!=='xlsx')||!start||!end||start>end||
      owner&&!/^[\w-]{1,180}$/.test(owner)||category&&!/^[\w-]{1,180}$/.test(category)||!owner&&!category||
      row.url&&!url||!['xlsx','direct-url'].includes(row.source)||row.source==='direct-url'&&(!owner||!ad||!url))return [];
    return [{campaign,group,ad,start,end,owner,url,source:row.source,...(category?{category}:{}),
      ...(row.ownerByUrl===true?{ownerByUrl:true}:{}),...(row.categoryByUrl===true?{categoryByUrl:true}:{})}];
  }):[];
  return { source, target, hostname, counter: id(input.counter), goal, account: login(input.account) || id(input.account),
    campaignIds: [...new Set(asArray(input.campaignIds, 50).map(id).filter(Boolean))].sort(),
    products, anchor: input.anchor || null,...(directOwnership.length?{directOwnership}:{}), ...(catalogV2 ? {catalogV2, start:date(input.start), history:input.fullHistory===true,
      v7:input.v7===true,evaluation:input.v7===true?evaluation(input.evaluation):null,skipBaseline:input.skipBaseline===true,
      assessmentOnly:input.v7===true&&input.assessmentOnly===true, dayKey:date(input.dayKey),
      batch:asArray(input.productBatch, 6).filter(value=>typeof value==='string' && value.length<=189)} : {}) };
}
function dataset(source, period, resource, metrics, method, now, options = {}) {
  const content = { source, period, resource, method, metrics, observedThrough: options.observedThrough || period.end,
    scope: options.scope || '', complete: options.complete !== false, details: options.details || {} };
  return { ...content, receivedAt: new Date(now).toISOString(), revision: hash(content) };
}
function webmasterHistory(raw, period, resource, now) {
  const source = raw?.indicators;
  if (!source || typeof source !== 'object') throw error('api_schema');
  const collect = (key, valid) => {
    const map = new Map();
    if (!Array.isArray(source[key])) return map;
    for (const row of source[key]) {
      const dt = date(typeof row?.date === 'string' && row.date.length<48 ? row.date.slice(0,10) : '');
      if (!dt || dt < period.start || dt > period.end) continue;
      if (!valid(row.value) || map.has(dt)) throw error('api_schema');
      map.set(dt, row.value);
    }
    return map;
  };
  const views = collect('TOTAL_SHOWS',count), clicks = collect('TOTAL_CLICKS',count), positions = collect('AVG_SHOW_POSITION',num);
  const dates = [...views.keys()].filter(dt => clicks.has(dt)).sort();
  if(dates.some(dt=>clicks.get(dt)>views.get(dt)))throw error('api_schema');
  if (!dates.length) return null;
  const sum = (series, list = dates) => list.reduce((total,dt) => total + series.get(dt), 0);
  const seenPeriod = { start: dates[0], end: dates[dates.length - 1] };
  const complete = dates.length === (Date.parse(seenPeriod.end) - Date.parse(seenPeriod.start)) / DAY + 1;
  if (!complete) return null; // No missing days are treated as zero.
  const metrics = { organicImpressions: sum(views), organicClicks: sum(clicks) };
  if (metrics.organicImpressions > 0) {
    metrics.organicCtr = 100 * metrics.organicClicks / metrics.organicImpressions;
    if (dates.every(dt => !views.get(dt) || positions.get(dt) >= 1))
      metrics.organicPosition = dates.reduce((total, dt) => total + (positions.get(dt) || 0) * views.get(dt), 0) / metrics.organicImpressions;
  }
  return dataset('webmaster', seenPeriod, resource, metrics,
    { report: 'all-search-history', devices: 'all', regions: 'all', zone: 'Europe/Moscow' }, now,
    { complete: seenPeriod.start === period.start && seenPeriod.end === period.end,
      details: { days: dates.map(dt => [dt, views.get(dt), clicks.get(dt), positions.get(dt) ?? null]) } });
}
// Monitoring returns actual daily URL totals, not a sum over search
// queries. Its coverage is typically shorter than a 30-day Passport window.
function webmasterPrefix(raw, period) {
  const values=raw?.indicators;
  if(!values)return '';
  const shown=new Set((values.TOTAL_SHOWS||[]).map(row=>String(row.date).slice(0,10)));
  const clicked=new Set((values.TOTAL_CLICKS||[]).map(row=>String(row.date).slice(0,10)));
  return evaluationPrefix([{details:{days:[...shown].filter(date=>clicked.has(date)).map(date=>[date])}}],period);
}
function webmasterPages(response, jobs, periodFor, resource, now, prefix=false) {
  const values=response?.text_indicator_to_statistics;
  if (!count(response?.count)||!Array.isArray(values)||values.length>response.count)throw error('api_schema');
  const pages=new Map(jobs.map(job=>[job.url,job]));
  const fixtures=new Map();
  for(const entry of values){
    const text=entry?.text_indicator;
    const value=text?.type==='URL'&&typeof text.value==='string'?text.value:'';
    // The host-specific API usually returns a path, not an absolute URL.
    const absolute=value.startsWith('/')&&!value.startsWith('//') ? new URL(resource.site).origin+value : value;
    const url=exactUrl(absolute,resource.site);
    const job=pages.get(url);
    if(!job || absolute!==job.url || !Array.isArray(entry.statistics))continue;
    if(fixtures.has(url)){fixtures.set(url,null);continue;}
    const source={TOTAL_SHOWS:[],TOTAL_CLICKS:[],AVG_SHOW_POSITION:[]};
    for(const point of entry.statistics){
      const metric={IMPRESSIONS:'TOTAL_SHOWS',CLICKS:'TOTAL_CLICKS',POSITION:'AVG_SHOW_POSITION'}[point?.field];
      if(metric)source[metric].push(point);
    }
    fixtures.set(url,source);
  }
  return jobs.flatMap(job=>{
    const source=fixtures.get(job.url);
    if(!source)return [];
    let period=periodFor(job);
    if(!period)return [];
    if(prefix){
      const end=webmasterPrefix({indicators:source},period);
      if(!end)return [];
      period={...period,end};
    }
    const row=webmasterHistory({indicators:source},period,resource,now);
    if(!row)return [];
    return [dataset('webmaster',row.period,resource,row.metrics,{report:'url-monitoring',devices:'all',regions:'all',
      zone:'Europe/Moscow',url:job.url},now,{scope:job.productId,complete:row.complete,details:row.details})];
  });
}
function exportDays(period) {
  const start=Date.parse(period.start),end=Date.parse(period.end);
  if(!date(period.start)||!date(period.end)||end<start||end-start>=30*DAY)return [];
  return Array.from({length:1+(end-start)/DAY},(_,index)=>day(start+index*DAY));
}
function parseWebmasterExport(csv, job, allowed) {
  // Documented CSV has eight columns, with the query supporting quoted commas,
  // line breaks and escaped quotes. Do not retain or return query text.
  if(typeof csv!=='string'||!csv.trim())throw error('api_schema');
  const first=(csv.split(/\r?\n/,1)[0]||'').replace(/^\uFEFF/,'');
  const separator=first.includes(';')?';':',';
  const lines=[];let fields=[],field='',quoted=false;
  for(let index=0;index<=csv.length;index++){
    const c=csv[index]||'\n';
    if(c==='"'&&(quoted||!field)){
      if(quoted&&csv[index+1]==='"'){field+='"';index++;}
      else quoted=!quoted;
    }else if(!quoted&&(c===separator||c==='\n')){
      fields.push(field.replace(/\r$/,''));field='';
      if(c==='\n'){
        if(fields.some(Boolean))lines.push(fields);
        fields=[];
      }
    }else field+=c;
  }
  if(quoted||fields.length)throw error('api_schema');
  const header=lines.shift()?.map(item=>item.trim().replace(/^\uFEFF/,'').toLowerCase());
  if(!header||header.length!==8||!['date','дата'].includes(header[0])||!['url','адрес'].includes(header[2])||
    !['clicks','клики'].includes(header[5])||!['impressions','показы'].includes(header[6])||
    !['position','позиция'].includes(header[7]))throw error('api_schema');
  const dates=new Map(),seen=new Set(),target=new URL(job.url);
  for(const row of lines){
    const [day,host,raw,query,region,clicks,impressions,position]=row;
    const url=raw?.startsWith('/')&&!raw.startsWith('//')?target.origin+raw:raw;
    if(row.length!==8||!allowed.has(day)||![target.host,target.origin,target.origin+'/'].includes(host)||
       url!==job.url||!query||!region||!/^[0-9]+$/.test(clicks)||!/^[0-9]+$/.test(impressions))
      throw error('api_schema');
    const key=JSON.stringify([day,query,region]);
    const v=Number(impressions),c=Number(clicks),p=Number(position.replace(',','.'));
    if(seen.has(key)||!count(v)||!count(c)||c>v||(v>0&&(!num(p)||p<1)))throw error('api_schema');
    seen.add(key);
    const sum=dates.get(day)||[day,0,0,0];
    sum[1]+=v;sum[2]+=c;if(v)sum[3]+=v*p;
    if(!count(sum[1])||!count(sum[2])||!num(sum[3]))throw error('api_schema');
    dates.set(day,sum);
  }
  return [...dates.values()].sort((a,b)=>a[0].localeCompare(b[0]));
}
const METRIKA = 'https://api-metrika.yandex.net';
function metrikaThrough(raw, now, zone) {
  // Reporting API returns its data freshness in seconds. A partially
  // processed local day does not belong to the completed prefix.
  const lag=raw?.data_lag;
  return count(lag)&&lag<=550*DAY/1000?day(Date.parse(dateInZone(Number(new Date(now))-1000*lag,zone))-DAY):'';
}
function metrikaValues(raw, fields, period, counter, attribution) {
  const query = raw?.query;
  if (!Array.isArray(raw?.totals) || raw.totals.length !== fields.length || !raw.totals.every(num) ||
      !Array.isArray(query?.metrics) || query.metrics.join() !== fields.join() ||
      String(query.ids) !== counter || query.date1 !== period.start || query.date2 !== period.end ||
      attribution && query.attribution && query.attribution !== attribution || typeof raw.sampled !== 'boolean') throw error('api_schema');
  if (raw.sampled && (!num(raw.sample_share) || raw.sample_share <= 0 || raw.sample_share > 1)) throw error('api_schema');
  return raw.totals;
}
function metrikaDomain(counter, hostname){
  return [counter.site,counter.site2?.site,...(Array.isArray(counter.mirrors2)?counter.mirrors2.map(item=>item?.site):[])].some(value=>{
    if(typeof value!=='string')return false;
    try{return new URL(value.includes('://')?value:'https://'+value).hostname===hostname;}catch{return false;}
  });
}
function metrikaResource(counter,input){
  const n=id(counter?.id);
  if(!n||counter.status==='Deleted'||!metrikaDomain(counter,input.hostname))return null;
  return {id:n,account:bounded(counter.owner_login,100),name:bounded(counter.name,240),site:input.target};
}
async function metrikaDiscover(input,read){
  const selected=[];
  if(input.counter){
    const row=(await read(METRIKA+'/management/v1/counter/'+input.counter)).counter;
    const candidate=metrikaResource(row,input);
    if(!candidate||candidate.id!==input.counter)throw error('resource_mismatch');
    selected.push(candidate);
  }else{
    for(let offset=1;offset<=400;offset+=100){
      const raw=await read(METRIKA+'/management/v1/counters?per_page=100&offset='+offset);
      if(!Array.isArray(raw?.counters)||raw.counters.length>100)throw error('api_schema');
      for(const row of raw.counters){
        const candidate=metrikaResource(row,input);
        if(candidate&&!selected.some(item=>item.id===candidate.id))selected.push(candidate);
      }
      if(raw.counters.length<100 || Number.isSafeInteger(raw.rows)&&offset+99>=raw.rows)break;
      if(offset===301)throw error('inventory_partial');
    }
  }
  if(input.goal){
    if(selected.length!==1)throw error('counter_required');
    const goals=(await read(METRIKA+'/management/v1/counter/'+selected[0].id+'/goals')).goals;
    if(!Array.isArray(goals)||!goals.some(goal=>id(goal.id)===input.goal&&!['Deleted','Archived'].includes(goal.status)))throw error('goal_access_missing');
  }
  return selected;
}
// The API totals deduplicate users within one explicitly filtered page.
function pageExpression(href) {
  const quote = value => value.replace(/[.*+?^${}()|[\]\\]/g,'\\$&');
  const url = new URL(href);
  const pairs = url.search.slice(1).split('&').filter(Boolean).map(quote);
  const tag = TRACKING.replace(/[a-z]/g,letter=>'['+letter+letter.toUpperCase()+']')+'=[^&#]*';
  const suffix = pairs.length ? '\\?(?:'+tag+'&)*'+pairs.join('(?:&'+tag+')*&')+'(?:&'+tag+')*'
    : '(?:\\?'+tag+'(?:&'+tag+')*)?';
  return '^'+quote(url.origin+url.pathname)+suffix+'$';
}
async function metrikaProduct(input, job, period, read, resource, zone, goal, now) {
  const expression = pageExpression(job.url).replace(/['\\]/g,'\\$&');
  const visits = ['ym:s:visits','ym:s:users','ym:s:bounceRate','ym:s:pageDepth','ym:s:avgVisitDurationSeconds',
    ...(goal ? ['ym:s:goal'+goal+'visits','ym:s:goal'+goal+'reaches'] : [])];
  const hits = ['ym:pv:pageviews','ym:pv:users'];
  const attribution='lastsign';
  const stat=async (fields, filter, dimensions='')=>{
    const params={ids:input.counter,date1:period.start,date2:period.end,metrics:fields.join(','),filters:filter,accuracy:'full',lang:'ru',
      ...(dimensions?{dimensions,attribution,limit:'100'}:{})};
    const raw=await read(METRIKA+'/stat/v1/data?'+new URLSearchParams(params));
    // Hit metrics do not request traffic-source attribution. Metrika
    // returns its default model in their metadata even for a pure URL filter.
    const totals=metrikaValues(raw,fields,period,input.counter,dimensions?attribution:'');
    if(raw.query.filters!==filter || !Array.isArray(raw.data))throw error('api_schema');
    return {raw,totals};
  };
  const entry = "ym:s:startURL=~'"+expression+"'";
  const page = "ym:pv:URL=~'"+expression+"'";
  const results=await Promise.allSettled([stat(visits,entry,'ym:s:lastsignTrafficSource'),stat(hits,page)]);
  for(const item of results)if(['authorization_revoked','changed_connection','rate_limit'].includes(item.reason?.code))throw item.reason;
  const datasets=[];
  if(results[0].status==='fulfilled'){
    const {raw,totals:v}=results[0].value;
    const traffic=raw.data.flatMap(row=>{
      const name=bounded(row?.dimensions?.[0]?.name,120);
      return name&&count(row?.metrics?.[0])?[[name,row.metrics[0]]]:[];
    });
    const fullTraffic=count(raw.total_rows)&&raw.total_rows===traffic.length&&traffic.reduce((sum,row)=>sum+row[1],0)===v[0];
    const metrics={traffic:v[0],visitors:v[1],...(v[0]>0?{bounceRate:v[2],visitDepth:v[3],visitDuration:v[4]}:{})};
    if(goal){metrics.targetVisits=v[5];metrics.goalReaches=v[6];if(v[0]>0)metrics.metrikaConversion=100*v[5]/v[0];}
    datasets.push(dataset('metrika',period,resource,metrics,{report:'landing-visits',attribution,zone,site:input.hostname,url:job.url,goal,
      sampled:raw.sampled,sampleShare:raw.sampled?raw.sample_share:1},now,
      {scope:job.productId,complete:!raw.sampled,details:{traffic:fullTraffic?traffic:[],trafficIncomplete:!fullTraffic,requestedGoalUnavailable:!!input.goal&&!goal,evaluationThrough:metrikaThrough(raw,now,zone)}}));
  }
  if(results[1].status==='fulfilled'){
    const {raw,totals:v}=results[1].value;
    datasets.push(dataset('metrika',period,resource,{pageviews:v[0],pageUsers:v[1]},
      {report:'page-hits',zone,site:input.hostname,url:job.url,sampled:raw.sampled,sampleShare:raw.sampled?raw.sample_share:1},now,
      {scope:job.productId,complete:!raw.sampled,details:{evaluationThrough:metrikaThrough(raw,now,zone)}}));
  }
  return {datasets,partial:results.some(item=>item.status==='rejected')};
}
async function metrika(input, read, now) {
  if (!input.counter) throw error('counter_required');
  const root = '/management/v1/counter/' + input.counter;
  const counter = (await read(METRIKA + root)).counter;
  if (id(counter?.id) !== input.counter) throw error('api_schema');
  if(!metrikaDomain(counter,input.hostname)||counter.status==='Deleted')throw error('resource_mismatch');
  const zone = bounded(counter.time_zone_name, 100);
  if (!zone) throw error('api_schema');
  const plan = measurementPeriods(now,zone,input.start);
  const period = input.range || (!input.anchor&&plan?.current) || window30(now, zone, input.anchor);
  const goals = input.goal||input.catalogV2&&input.products.some(row=>row.goal)
    ? (await read(METRIKA + root + '/goals')).goals : [];
  if (!Array.isArray(goals)) throw error('api_schema');
  const goal = goals.some(item => id(item.id) === input.goal && !['Deleted','Archived'].includes(item.status)) ? input.goal : '';
  const fields = ['ym:s:visits', 'ym:s:users',
    ...(goal ? ['ym:s:goal' + goal + 'visits', 'ym:s:goal' + goal + 'reaches'] : [])];
  const resource = { id: input.counter, account: bounded(counter.owner_login, 100), name: bounded(counter.name, 240), site: input.target };
  const attribution = 'lastsign';
  const base = { ids: input.counter, metrics: fields.join(','),
    attribution, accuracy: 'full', lang: 'ru' };
  const stat = async (extra,range=period) => {
    const raw = await read(METRIKA + '/stat/v1/data?' + new URLSearchParams({ ...base, date1:range.start,date2:range.end,...extra }));
    return { raw, values: metrikaValues(raw, fields, range, input.counter, attribution) };
  };
  const siteFilter = "ym:s:startURLDomain=='" + input.hostname + "'";
  const siteReport = input.assessmentOnly?null:await stat({ dimensions: 'ym:s:lastsignTrafficSource', filters: siteFilter, limit: '50' });
  if (siteReport&&siteReport.raw.query.filters !== siteFilter) throw error('api_schema');
  const result = [];
  function siteDataset({raw,values}, scope, url = '', range=period) {
    const metrics = { traffic: values[0], visitors: values[1] };
    if (goal) {
      metrics.targetVisits = values[2]; metrics.goalReaches = values[3];
      if (values[0] > 0) metrics.metrikaConversion = 100 * values[2] / values[0];
    }
    const traffic = !url && Array.isArray(raw.data) ? raw.data.slice(0, 50).flatMap(row => {
      const name = bounded(row?.dimensions?.[0]?.name, 120);
      return name && count(row?.metrics?.[0]) ? [[name, row.metrics[0]]] : [];
    }) : [];
    return dataset('metrika', range, resource, metrics,
      { report: 'visits', attribution, zone, site: input.hostname, url, goal, sampled: raw.sampled, sampleShare: raw.sampled ? raw.sample_share : 1 }, now,
      { scope, complete: !raw.sampled, details: { traffic, requestedGoalUnavailable: Boolean(input.goal && !goal),evaluationThrough:metrikaThrough(raw,now,zone) } });
  }
  const add=({raw,values},scope,url='')=>result.push(siteDataset({raw,values},scope,url));
  if(siteReport)add(siteReport, '');
  // One grouped request for the entire catalogue; group by exact entry URL,
  // not by pages viewed. Never sum unique visitors across multiple starts.
  let action='';
  if (input.catalogV2) {
    const comparisons=[], historical=[], assessment=[];
    let retryAfter=0;
    const assessmentErrors=Object.create(null);
    const collect=async(job,range)=>{
      const actual=goals.some(item=>id(item.id)===job.goal&&!['Deleted','Archived'].includes(item.status))?job.goal:'';
      try{return await metrikaProduct({...input,goal:job.goal},job,range,read,resource,zone,actual,now);}
      catch(e){
        if(['authorization_revoked','changed_connection'].includes(e.code))throw e;
        retryAfter=Math.max(retryAfter,e.retryAfter||0);
        return {datasets:[],partial:true};
      }
    };
    const assessed=async (scope,config,get,skipBaseline=false)=>{
      const ranges=evaluationRanges(config,now,zone);
      if(!ranges)return;
      const checkedRanges=new Map();
      const fetchRange=range=>{
        if(skipBaseline&&range.start===ranges.before.start&&range.end===ranges.before.end)return Promise.resolve([]);
        const key=range.start+'/'+range.end;
        if(!checkedRanges.has(key))checkedRanges.set(key,get(range).catch(e=>{
          if(['authorization_revoked','changed_connection'].includes(e.code))throw e;
          retryAfter=Math.max(retryAfter,e.retryAfter||0);assessmentErrors[scope]=e.code||'api_unavailable';return [];
        }));
        return checkedRanges.get(key);
      };
      const acceptable=row=>row.complete&&!row.method.sampled&&row.details?.evaluationThrough>=row.period.end;
      const store=(role,row)=>assessment.push({scope,config,role,row});
      const [after,full]=await Promise.all([fetchRange(ranges.current),fetchRange(ranges.before)]);
      for(const row of full.filter(acceptable))store('baseline',row);
      await Promise.all(after.map(async row=>{
        const cutoff=row.details?.evaluationThrough;
        if(!cutoff||cutoff<ranges.current.start)return;
        const pair=evaluationPair(ranges.before,ranges.current,cutoff<ranges.current.end?cutoff:ranges.current.end);
        if(!pair)return;
        const pick=rows=>rows.find(item=>item.method.report===row.method.report&&acceptable(item));
        const [before,post]=await Promise.all([fetchRange(pair.before),fetchRange(pair.current)]);
        const left=pick(before),right=pick(post);
        if(left)store('before',left);
        if(right)store('after',right);
      }));
    };
    if(!input.anchor&&!input.range) {
      if(input.evaluation){
        await assessed('',input.evaluation,async range=>{
          if(result[0]&&range.start===period.start&&range.end===period.end)return [result[0]];
          const report=await stat({dimensions:'ym:s:lastsignTrafficSource',filters:siteFilter,limit:'50'},range);
          if(report.raw.query.filters!==siteFilter)throw error('api_schema');
          return [siteDataset(report,'','',range)];
        },input.skipBaseline);
      }
      if(plan&&!input.assessmentOnly){
        const batches=await Promise.allSettled([metrika({...input,range:plan.comparison,products:[]},read,now),
          ...(plan.days<30&&input.history?[metrika({...input,range:plan.before,products:[]},read,now)]:[])]);
        for(const [index,batch] of batches.entries()){
          if(batch.status==='fulfilled')(index?historical:comparisons).push(...batch.value.datasets);
          else{
            if(['authorization_revoked','changed_connection'].includes(batch.reason?.code))throw batch.reason;
            retryAfter=Math.max(retryAfter,batch.reason?.retryAfter||0);action='partial_statistics';
          }
        }
      }
      const jobs=input.products.filter(row=>input.batch.includes(row.productId));
      // Two per group, at most six product jobs in a synchronization cycle.
      for(let index=0;index<jobs.length;index+=2){
        await Promise.all(jobs.slice(index,index+2).map(async job=>{
          const periods=measurementPeriods(now,zone,job.start);
          if(input.assessmentOnly){
            if(job.evaluation)await assessed(job.productId,job.evaluation,async range=>(await collect(job,range)).datasets,job.skipBaseline);
            return;
          }
          const [current,previous,complete]=await Promise.all([collect(job,periods?.current||window30(now,zone)),
            periods?collect(job,periods.comparison):null,
            periods?.days<30&&job.history?collect(job,periods.before):null]);
          result.push(...current.datasets);
          if(previous)comparisons.push(...previous.datasets);
          if(complete)historical.push(...complete.datasets);
          if(current.partial||previous?.partial||complete?.partial)action='product_slice_unavailable';
          if(job.evaluation)await assessed(job.productId,job.evaluation,async range=>{
            const known=[current,previous,complete].find(item=>item?.datasets.length&&item.datasets.every(row=>
              row.period.start===range.start&&row.period.end===range.end));
            return known&&!known.partial?known.datasets:(await collect(job,range)).datasets;
          },job.skipBaseline);
        }));
      }
    } else if(input.anchor) {
      for (const job of input.products.filter(row=>input.batch.includes(row.productId))) {
        const previous=await collect(job,period);
        result.push(...previous.datasets);
      }
    }
    return {resource,datasets:result,comparisons,historical,...(assessment.length?{assessment}:{}),...(Object.keys(assessmentErrors).length?{assessmentErrors}:{}),...(action?{action}:{}),...(retryAfter?{retryAfter}:{})};
  }
  if (input.products.length) {
    const paths = new Map(input.products.map(row => [new URL(row.url).pathname, row]));
    const filter = siteFilter + " AND ym:s:startURLProto=='https' AND ym:s:startURLPath=.(" +
      [...paths.keys()].map(path => "'" + path.replace(/['\\]/g,'\\$&') + "'").join(',') + ')';
    try {
      const {raw} = await stat({ dimensions: 'ym:s:startURLPath', filters: filter, limit: String(input.products.length + 1) });
      const known = paths, byUrl = new Map();
      if (!Array.isArray(raw.data) || raw.query.filters !== filter || raw.data.length > known.size) throw error('api_schema');
      for (const row of raw.data) {
        const url = row.dimensions?.[0]?.name;
        if (!known.has(url) || byUrl.has(url) || row.metrics?.length !== fields.length || !row.metrics.every(num)) throw error('api_schema');
        byUrl.set(url,row.metrics);
      }
      for (const [path,values] of byUrl) add({raw,values},known.get(path).productId,known.get(path).url);
    } catch (e) { if (['authorization_revoked','changed_connection'].includes(e.code)) throw e;action='product_slice_unavailable'; }
  }
  return { resource, datasets: result, ...(action?{action}:{}) };
}

const DIRECT = 'https://api.direct.yandex.com/json/v5/';
const CAMPAIGN_REPORT={type:'CAMPAIGN_PERFORMANCE_REPORT',fields:['CampaignId','Impressions','Clicks','Cost']};
const REPORTS = Object.freeze({
  perf: { type: 'AD_PERFORMANCE_REPORT', fields: ['CampaignId','CampaignName','AdGroupId','AdId','AdNetworkType','Impressions','Clicks','Cost','Conversions'] },
  queries: { type: 'SEARCH_QUERY_PERFORMANCE_REPORT', fields: ['CampaignId','CampaignName','AdGroupId','Query','Impressions','Clicks','Cost','Conversions'] },
});
function directId(value) { return Number.isSafeInteger(Number(value)) ? Number(value) : JSON.rawJSON(value); }
function directTsv(text, fields, ids, kind, expectedLogin='', exact=null) {
  const lines = text.replace(/^\uFEFF/,'').trimEnd().split(/\r?\n/);
  if(exact){
    const title=lines.shift(), expected=exact.name+' ('+exact.period.start+' - '+exact.period.end+')';
    if(![expected,'"'+expected+'"'].includes(title)||lines.pop()!=='Total rows: '+(lines.length-1))
      throw error('partial_statistics');
  }
  if (lines.shift() !== fields.join('\t') || lines.length > 12000) throw error('api_schema');
  return lines.map(line => {
    const cells = line.split('\t');
    if (cells.length !== fields.length) throw error('api_schema');
    const row = Object.fromEntries(fields.map((f,i)=>[f,cells[i]]));
    const metric = key => row[key] === '--' ? null : /^\d+(?:\.\d+)?$/.test(row[key]) && num(Number(row[key])) ? Number(row[key]) : NaN;
    if (expectedLogin&&login(row.ClientLogin)!==expectedLogin || !ids.has(row.CampaignId) || !id(row.CampaignId) ||
        (row.AdGroupId !== '--' && !id(row.AdGroupId)) ||
        (kind === 'perf' && (!['SEARCH','AD_NETWORK'].includes(row.AdNetworkType) || row.AdId !== '--' && !id(row.AdId))) ||
        (kind === 'queries' && (!row.Query || row.Query === '--' || row.Query.length > 512)) ||
        ['Impressions','Clicks','Cost','Conversions'].some(key => Number.isNaN(metric(key)))) throw error('api_schema');
    if(exact&&(!date(row.Date)||row.Date<exact.period.start||row.Date>exact.period.end))throw error('api_schema');
    return [row.CampaignId, bounded(row.CampaignName,256), id(row.AdGroupId), id(row.AdId),
      row.AdNetworkType || '', row.Query || '', ...['Impressions','Clicks','Cost','Conversions'].map(metric),...(exact?[row.Date]:[])];
  });
}
const directCall = (read,service,params,headers={},version=DIRECT)=>read(version+service,{method:'POST',headers,body:{method:'get',params},direct:true});
const CLIENT_FIELDS=['ClientId','Login','Currency','Type','Representatives'];
function advertiser(raw){
  const clientId=id(raw?.ClientId),account=login(raw?.Login),role=bounded(raw?.Type,32).toUpperCase();
  if(!clientId||!account||!['AGENCY','CLIENT','SUBCLIENT'].includes(role))throw error('api_schema');
  const currency=/^[A-Z]{3}$/.test(raw.Currency||'')?raw.Currency:'';
  const rep=Array.isArray(raw.Representatives)?raw.Representatives.find(r=>login(r.Login)===account):null;
  return {id:clientId,account,role,currency,representativeRole:bounded(rep?.Role,32)};
}
async function directPrincipal(read){
  const data=await directCall(read,'clients',{FieldNames:CLIENT_FIELDS});
  if(!Array.isArray(data?.result?.Clients)||data.result.Clients.length!==1)throw error('account_required');
  return advertiser(data.result.Clients[0]);
}
const DIRECT_EXTENDED=DIRECT.replace('/v5/','/v501/');
const DIRECT_HREF_TYPES=['TextAd','TextImageAd','TextAdBuilderAd','CpcVideoAdBuilderAd','CpmBannerAdBuilderAd','CpmVideoAdBuilderAd','ResponsiveAd'];
function directProjectHref(raw,target){
  const value=exactUrl(raw,target);
  if(value)return value;
  try {
    const url=new URL(raw);
    return url.origin===new URL(target).origin&&!url.username&&!url.password&&!url.hash&&url.pathname==='/'&&
      (!url.search||url.search.slice(1).split('&').every(part=>new RegExp('^'+TRACKING+'=','i').test(part)))?url.origin+'/':'';
  }catch{return '';}
}
async function directProjectAds(read,input,campaignIds,headers={}){
  const ads=new Map();
  for(let i=0;i<campaignIds.length;i+=10){
    const members=campaignIds.slice(i,i+10);
    let offset=0;
    for(let page=0;page<4;page++){
      const data=(await directCall(read,'ads',{
        SelectionCriteria:{CampaignIds:members.map(directId)},
        FieldNames:['Id','CampaignId','AdGroupId','Type'],
        ...Object.fromEntries(DIRECT_HREF_TYPES.map(key=>[key+'FieldNames',['Href']])),
        Page:{Limit:250,Offset:offset},
      },headers,DIRECT_EXTENDED))?.result;
      if(!Array.isArray(data?.Ads))throw error('api_schema');
      for(const row of data.Ads){
        const external=id(row.Id),campaign=id(row.CampaignId),group=id(row.AdGroupId);
        if(!external||!group||!members.includes(campaign)||ads.has(external))throw error('api_schema');
        const hrefs=[...new Set(DIRECT_HREF_TYPES.map(key=>row[key]?.Href).filter(href=>typeof href==='string'&&href))];
        const url=hrefs.length===1?directProjectHref(hrefs[0],input.target):'';
        let foreign=false;
        if(!url&&hrefs.length===1)try{
          const other=new URL(hrefs[0]);
          foreign=['https:','http:'].includes(other.protocol)&&!other.username&&!other.password&&
            other.hostname!==new URL(input.target).hostname;
        }catch{}
        ads.set(external,{id:external,campaign,group,url,foreign});
      }
      if(data.LimitedBy===undefined)break;
      if(!Number.isSafeInteger(data.LimitedBy)||data.LimitedBy<=offset||page===3)throw error('inventory_partial');
      offset=data.LimitedBy;
    }
  }
  return ads;
}
async function discoverDirectProject(input,read,mine){
  // A direct advertiser may only discover its own account. Agency projects
  // require explicit advertiser identity rather than scanning other clients.
  if(mine.role==='AGENCY'||input.account&&![mine.id,mine.account].includes(input.account))
    return {resource:null,mine,inventory:[],action:'confirm_direct_binding'};
  if(!mine.currency)throw error('api_schema');
  const data=(await directCall(read,'campaigns',{SelectionCriteria:{},FieldNames:['Id','Name','State','Status','Type'],
    Page:{Limit:500,Offset:0}}, {},DIRECT_EXTENDED))?.result;
  if(!Array.isArray(data?.Campaigns))throw error('api_schema');
  if(data.LimitedBy!==undefined)throw error('inventory_partial');
  const inventory=data.Campaigns.map(c=>({id:id(c.Id),name:bounded(c.Name,256),state:bounded(c.State,40),
    status:bounded(c.Status,40),type:bounded(c.Type,64)}));
  if(inventory.some(c=>!c.id)||new Set(inventory.map(c=>c.id)).size!==inventory.length)throw error('api_schema');
  if(!inventory.length)return {resource:null,mine,inventory:[],action:'direct_cabinet_empty'};
  if(inventory.length>50)throw error('inventory_partial');
  const all=await directProjectAds(read,input,inventory.map(c=>c.id));
  const ids=[...new Set([...all.values()].filter(ad=>ad.url).map(ad=>ad.campaign))].sort();
  if(!ids.length)return {resource:null,mine,inventory:[],action:'direct_project_campaigns_not_found'};
  if(ids.length>50)throw error('inventory_partial');
  const resource={...mine,site:input.target,projectCampaigns:ids};
  return {resource,mine,inventory:inventory.filter(c=>ids.includes(c.id)),headers:{},selected:new Set(ids)};
}
async function directDiscover(input,read,principal){
  const mine=await directPrincipal(read);
  if(principal?.id && principal.id!=='direct:'+mine.id+':'+mine.account)throw error('account_mismatch');
  if(!input.account||!input.campaignIds.length)
    return input.v7?discoverDirectProject(input,read,mine):{resource:null,mine,inventory:[],action:'confirm_direct_binding'};
  let resource=mine, managed=false;
  if(mine.role==='AGENCY'){
    const matches=[];
    let offset=0;
    for(let page=0;page<4;page++){
      const data=(await directCall(read,'agencyclients',{
        SelectionCriteria:{...(/^\d+$/.test(input.account)?{}:{Logins:[input.account]})},
        FieldNames:CLIENT_FIELDS,Page:{Limit:100,Offset:offset},
      })).result;
      if(!Array.isArray(data?.Clients))throw error('api_schema');
      for(const row of data.Clients){
        const r=advertiser(row);
        if(r.role==='SUBCLIENT'&&[r.id,r.account].includes(input.account)&&!matches.some(item=>item.id===r.id))matches.push(r);
      }
      if(data.LimitedBy===undefined)break;
      if(!Number.isSafeInteger(data.LimitedBy)||data.LimitedBy<=offset||page===3)throw error('inventory_partial');
      offset=data.LimitedBy;
    }
    resource=matches.length===1?matches[0]:null;
  }else if(input.v7&&mine.role==='CLIENT'&&mine.representativeRole==='CHIEF'&&
      ![mine.id,mine.account].includes(input.account)&&login(input.account)){
    // A management invitation is not an agency grant. Accept an external
    // advertiser only if Clients.get answers for that exact login with
    // a distinct ClientId, then validate every requested campaign.
    const result=(await directCall(read,'clients',{FieldNames:CLIENT_FIELDS},{'Client-Login':input.account},DIRECT_EXTENDED))?.result;
    if(!Array.isArray(result?.Clients)||result.Clients.length!==1)throw error('advertiser_not_delegated');
    const client=advertiser(result.Clients[0]);
    if(client.account!==input.account||client.id===mine.id||client.role==='AGENCY')throw error('advertiser_not_delegated');
    resource=client;
    managed=true;
  }
  if(!resource||![resource.id,resource.account].includes(input.account))
    return {resource:null,mine,inventory:[],action:mine.role==='AGENCY'?'advertiser_not_delegated':'advertiser_outside_account'};
  if(!resource.currency)throw error('api_schema');
  const headers=mine.role==='AGENCY'||managed?{'Client-Login':resource.account}:{};
  const campaigns=(await directCall(read,'campaigns',{SelectionCriteria:{Ids:input.campaignIds.map(directId)},
    FieldNames:['Id','Name','State','Status','Type']},headers,input.v7?DIRECT_EXTENDED:DIRECT))?.result?.Campaigns;
  if(!Array.isArray(campaigns))throw error('api_schema');
  const requested=new Set(input.campaignIds), selected=new Set();
  const inventory=campaigns.map(c=>{
    const external=id(c.Id);
    if(!requested.has(external)||selected.has(external))throw error('api_schema');
    selected.add(external);
    return {id:external,name:bounded(c.Name,256),state:bounded(c.State,40),status:bounded(c.Status,40),type:bounded(c.Type,64)};
  });
  if(selected.size!==requested.size)return {resource,mine,inventory,headers,selected,action:'campaign_access_missing'};
  if(managed){
    resource={...resource,site:input.target,managed:true,projectCampaigns:[...selected].sort()};
    if(input.reportContext&&input.confirmedResource?.managed!==true)throw error('binding_mismatch');
  }else if(input.reportContext&&input.confirmedResource?.managed===true)throw error('binding_mismatch');
  if(input.v7&&!input.reportContext){
    const ads=await directProjectAds(read,input,[...selected],headers);
    const proven=new Set([...ads.values()].filter(ad=>ad.url).map(ad=>ad.campaign));
    if([...selected].some(campaign=>!proven.has(campaign)))
      return {resource:null,mine,inventory:[],action:'direct_project_campaigns_not_found'};
  }
  return {resource,mine,inventory,headers,selected};
}
async function directHistoricalAds(read,ids,headers,start){
  const timestamp=new Date(Date.parse(start+'T00:00:00+03:00')).toISOString().replace('.000Z','Z');
  const data=(await read(DIRECT_EXTENDED+'changes',{method:'POST',headers,direct:true,
    body:{method:'check',params:{AdIds:ids.map(directId),FieldNames:['AdIds'],Timestamp:timestamp}}}))?.result;
  if(!data||typeof data.Timestamp!=='string'||!Number.isFinite(Date.parse(data.Timestamp))||Date.parse(data.Timestamp)<Date.parse(timestamp))
    throw error('api_schema');
  const allowed=new Set(ids), denied=new Set();
  for(const field of ['Modified','NotFound','Unprocessed']){
    if(data[field]===undefined)continue;
    if(!data[field]||typeof data[field]!=='object'||Array.isArray(data[field]))throw error('api_schema');
    const changed=data[field].AdIds;
    if(changed===undefined)continue;
    if(!Array.isArray(changed))throw error('api_schema');
    for(const entry of changed){
      const key=id(entry);
      if(!allowed.has(key))throw error('api_schema');
      denied.add(key);
    }
  }
  return denied;
}

function directCampaignTotals(text, spec, period, reportName, selected, reportingLogin, mature){
  const lines=String(text).replace(/^\uFEFF/,'').trimEnd().split(/\r?\n/);
  const title=lines.shift(), fields=lines.shift(), footer=lines.pop();
  if(fields!==spec.fields.join('\t'))throw error('api_schema');
  const expected=reportName+' ('+period.start+' - '+period.end+')';
  if(![expected,'"'+expected+'"'].includes(title)||footer!=='Total rows: '+lines.length)
    throw error('partial_statistics');
  const seen=new Set(), totals={impressions:0,clicks:0,cost:0};
  let cents=0;
  for(const line of lines){
    const row=line.split('\t');
    const [campaign,shows,clicks,cost,account]=row;
    if(row.length!==spec.fields.length||!selected.has(campaign)||seen.has(campaign)||
      reportingLogin&&login(account)!==reportingLogin)throw error('api_schema');
    seen.add(campaign);
    if([shows,clicks,cost].includes('--'))throw error('partial_statistics');
    const money=/^\d+(?:\.\d{1,2})?$/.test(cost)?Math.round(Number(cost)*100):NaN;
    if(!/^\d+$/.test(shows)||!/^\d+$/.test(clicks)||!count(Number(shows))||!count(Number(clicks))||!count(money))
      throw error('api_schema');
    totals.impressions+=Number(shows);totals.clicks+=Number(clicks);cents+=money;
  }
  if(![totals.impressions,totals.clicks,cents].every(count))throw error('api_schema');
  // Yandex's standard stabilization window includes the preceding three
  // closed Moscow days. An absent campaign row is not a zero during it.
  if(!mature&&(seen.size!==selected.size||(!totals.impressions&&!totals.clicks&&!cents)))
    throw error('direct_statistics_settling');
  totals.cost=cents/100;
  if(totals.impressions>0)totals.ctr=100*totals.clicks/totals.impressions;
  return totals;
}

async function directPassportReports(input,read,now,checked){
  const {resource,headers,selected}=checked;
  const jobs=new Map(), companyJobs=new Map(), assessment=[],datasets=[],assessmentErrors=Object.create(null), zone='Europe/Moscow';
  const restored=(input.directOwnership||[]).filter(row=>selected.has(row.campaign));
  const links=new Map();
  let retryAfter=0;
  function queue(scope,url,config,role,period){
    const key=period.start+'/'+period.end;
    const queue=scope?jobs:companyJobs;
    if(!queue.has(key))queue.set(key,{period,scopes:[]});
    queue.get(key).scopes.push({scope,url,config,role});
  }
  const products=input.assessmentOnly?input.products.filter(row=>input.batch?.includes(row.productId)):input.products;
  const shared=new Set(input.products.filter(row=>row.sharedLanding||!row.url).map(row=>row.productId));
  const landingOwners=new Map(input.products.filter(row=>row.url&&!row.sharedLanding).map(row=>[row.url,row.productId]));
  // Only a unique canonical landing can contradict identity evidence.
  // Shared and absent landings never allocate rows automatically.
  if(!input.assessmentOnly){
    const period=window30(now,zone);
    queue('','',null,'',period);
    for(const job of products)queue(job.productId,job.url,null,'',period);
  }else{
    for(const [scope,url,config,skipBaseline]of [['','',input.evaluation,input.skipBaseline],
      ...products.map(j=>[j.productId,j.url,j.evaluation,j.skipBaseline])]){
      const ranges=evaluationRanges(config,now,zone);
      if(!ranges)continue;
      const pair=evaluationPair(ranges.before,ranges.current);
      if(!pair)continue;
      if(!skipBaseline)queue(scope,url,config,'baseline',ranges.before);
      if(!GuruPassportPeriods.equal(pair.before,ranges.before))queue(scope,url,config,'before',pair.before);
      queue(scope,url,config,'after',pair.current);
    }
  }
  const campaignList=[...selected].sort(), reportingLogin=resource.managed?resource.account:'';
  const dateFilter=period=>({DateFrom:period.start,DateTo:period.end,
    Filter:[{Field:'CampaignId',Operator:'IN',Values:campaignList},
      ...(reportingLogin?[{Field:'ClientLogin',Operator:'EQUALS',Values:[reportingLogin]}]:[])]});
  const withClient=spec=>reportingLogin?{...spec,fields:[...spec.fields,'ClientLogin']}:spec;
  const campaigns=withClient(CAMPAIGN_REPORT);
  const today=dateInZone(now,zone);
  const oldest=(Number(today.slice(0,4))-3)+today.slice(4,7)+'-01';
  const settled=day(Date.parse(today)-4*DAY);
  function emit({scope,url,config,role},period,metrics,report,entities,usesLanding=false){
    const row=dataset('direct',period,resource,metrics,{report,zone,vat:'excluded',
      currency:resource.currency,campaigns:campaignList,passportTarget:input.target,url,...(entities?{entities,ownership:"dated-ad-delivery-v1",usesLanding}:{})},now,{scope});
    if(config)assessment.push({scope,config,role,row});else datasets.push(row);
  }
  const rethrowAccess=e=>{
    if(['authorization_revoked','changed_connection','advertiser_outside_account'].includes(e.code))throw e;
  };
  const errorPriority=code=>code==='rate_limit'?5:code==='report_pending'?4:
    ['api_schema','network_unavailable','api_unavailable','partial_statistics'].includes(code)?3:code==='direct_statistics_settling'?1:2;
  const note=(scope,code)=>{
    if(!assessmentErrors[scope]||errorPriority(code)>errorPriority(assessmentErrors[scope]))assessmentErrors[scope]=code;
  };
  for(const {period,scopes}of companyJobs.values()){
    const name='GURU_C_'+hash([resource.id,reportingLogin,period,campaignList]).slice(0,26);
    try{
      if(period.start<oldest)throw error('partial_statistics');
      const report=await read(DIRECT_EXTENDED+'reports',{method:'POST',tsv:true,direct:true,
        headers:{...headers,'Accept-Language':'en',processingMode:'auto',returnMoneyInMicros:'false'},
        body:{params:{SelectionCriteria:dateFilter(period),FieldNames:campaigns.fields,ReportName:name,
          ReportType:campaigns.type,DateRangeType:'CUSTOM_DATE',Format:'TSV',IncludeVAT:'NO'}}});
      const totals=directCampaignTotals(report,campaigns,period,name,selected,reportingLogin,period.end<=settled);
      for(const row of scopes)emit(row,period,totals,campaigns.type);
    }catch(e){
      rethrowAccess(e);
      note('',e.code||'api_unavailable');
      retryAfter=Math.max(retryAfter,e.retryAfter||0);
      if(e.code==='report_pending'||e.code==='rate_limit')break;
    }
  }

  let ads;
  if(jobs.size){
    const mark=code=>{for(const pending of jobs.values())for(const {scope}of pending.scopes)note(scope,code);};
    try{
      if(assessmentErrors['']==='rate_limit')throw error('rate_limit');
      ads=await directProjectAds(read,input,campaignList,headers);
      if(ads.size>1000)throw error('inventory_partial');
      if(![...ads.values()].some(ad=>ad.url)&&!restored.length)throw error('direct_project_campaigns_not_found');
    }catch(e){
      rethrowAccess(e);
      retryAfter=Math.max(retryAfter,e.retryAfter||0);
      if(!restored.length||e.code==='rate_limit'){
        mark(e.code||'api_unavailable');ads=null;
      }else ads=new Map(); // A current inventory failure cannot revoke dated ID evidence.
    }
  }
  const knownAdIds=ads?[...ads.keys()].sort():[], historyChecks=new Map();
  const scopedAds=new Map();
  for(const ad of ads?.values()||[])if(ad.url){
    if(!scopedAds.has(ad.url))scopedAds.set(ad.url,new Set());
    scopedAds.get(ad.url).add(ad.id);
  }
  const spec=withClient({...REPORTS.perf,fields:[...REPORTS.perf.fields,'Date']});
  // Jobs are bounded by the existing Passport scope batch. Identical windows
  // use the same report. Sequential creation stays below the provider queue limit.
  if(ads)for(const {period,scopes}of jobs.values()){
    const proofs=restored.filter(row=>row.start<=period.end&&row.end>=period.start);
    const indexes=new Map();
    for(const proof of proofs){
      const key=JSON.stringify([proof.campaign,proof.group,proof.ad]);
      if(!indexes.has(key))indexes.set(key,[]);
      indexes.get(key).push(proof);
    }
    const proofFor=(campaign,group,ad,day)=>{
      const exact=indexes.get(JSON.stringify([campaign,group,ad]))||[];
      const groupProof=ad?indexes.get(JSON.stringify([campaign,group,'']))||[]:[];
      const categoryProof=indexes.get(JSON.stringify([campaign,'','']))||[];
      const matches=[...exact,...groupProof,...categoryProof].filter(row=>row.start<=day&&row.end>=day);
      const owners=new Set(matches.map(row=>row.owner).filter(Boolean));
      const categories=new Set(matches.map(row=>row.category).filter(Boolean));
      const urls=new Set(matches.filter(row=>row.group&&row.owner).map(row=>row.url).filter(Boolean));
      if(owners.size>1||categories.size>1||urls.size>1)return false;
      return matches.length?{owner:[...owners][0],category:[...categories][0],historicalUrl:[...urls][0],proofs:matches}:null;
    };
    let denied;
    try{
      if(!historyChecks.has(period.start))historyChecks.set(period.start,
        knownAdIds.length?directHistoricalAds(read,knownAdIds,headers,period.start):new Set());
      denied=await historyChecks.get(period.start);
    }catch(e){
      rethrowAccess(e);
      if(e.code==='rate_limit'){
        retryAfter=Math.max(retryAfter,e.retryAfter||0);
        for(const pending of jobs.values())for(const {scope}of pending.scopes)note(scope,e.code);
        break;
      }
      denied=new Set(knownAdIds);
    }
    const verified=[];
    for(const row of scopes){
      const category=row.scope.startsWith('category:')?row.scope.slice(9):'';
      const supported=proofs.some(e=>category?e.category===category:e.owner===row.scope);
      const ids=shared.has(row.scope)?new Set():scopedAds.get(row.url)||new Set();
      if(!supported&&!ids.size){note(row.scope,'direct_scope_unconfirmed');continue;}
      // Generic changes cannot disprove a confirmed dated ID mapping. They
      // only prevent extrapolating today's URL into an unverified period.
      if(!supported&&[...ids].every(id=>denied.has(id))){note(row.scope,'direct_history_unconfirmed');continue;}
      verified.push({...row,category});
    }
    if(!verified.length)continue;
    const name='GURU_PD_'+hash([resource.id,reportingLogin,period,campaignList]).slice(0,24);
    const request={params:{SelectionCriteria:dateFilter(period),FieldNames:spec.fields,ReportName:name,
      ReportType:spec.type,DateRangeType:'CUSTOM_DATE',Format:'TSV',IncludeVAT:'NO'}};
    let rows;
    try{
      const data=await read(DIRECT_EXTENDED+'reports',{method:'POST',body:request,tsv:true,direct:true,
        headers:{...headers,'Accept-Language':'en',processingMode:'auto',returnMoneyInMicros:'false'}});
      const seen=new Map(), buckets=new Map();
      for(const row of directTsv(data,spec.fields,selected,'perf',reportingLogin,{name,period})){
        const key=JSON.stringify([row[0],row[2],row[3],row[4],row[10]]);
        const old=seen.get(key);
        if(old&&JSON.stringify(old)!==JSON.stringify(row))throw error('api_schema');
        if(old)continue;
        seen.set(key,row);
        const bucket=JSON.stringify([row[0],row[2],row[4],row[10]]);
        if(!buckets.has(bucket))buckets.set(bucket,[]);
        buckets.get(bucket).push(row);
      }
      rows=[];
      for(const bucket of buckets.values()){
        const detailed=bucket.filter(row=>row[3]), total=bucket.find(row=>!row[3]);
        // A missing AdId is not a documented subtotal in this report.
        // Mixing it with detail can neither be summed nor silently dropped.
        if(total&&detailed.length)throw error('partial_statistics');
        rows.push(...bucket);
      }
    }catch(e){
      rethrowAccess(e);
      retryAfter=Math.max(retryAfter,e.retryAfter||0);
      for(const {scope}of scopes)note(scope,e.code||'api_unavailable');
      if(e.code==='report_pending'||e.code==='rate_limit'){
        for(const pending of jobs.values())for(const {scope}of pending.scopes)note(scope,e.code);
        break;
      }
      continue;
    }
    const assignments=new Map();
    const ambiguous=rows.some(row=>{
      const ad=ads.get(row[3]);
      const proof=proofFor(row[0],row[2],row[3],row[10]);
      if(!row[2]||proof===false||ad&&(ad.campaign!==row[0]||ad.group!==row[2]))return true;
      if(proof){
        if(proof.owner&&shared.has(proof.owner)&&
          !proof.proofs.some(link=>link.owner===proof.owner&&link.source==='xlsx'&&!link.ownerByUrl))return true;
        if(proof.category&&shared.has('category:'+proof.category)&&
          !proof.proofs.some(link=>link.category===proof.category&&link.source==='xlsx'&&!link.categoryByUrl))return true;
        if(ad&&!denied.has(row[3])){
          const canonical=landingOwners.get(ad.url);
          if(ad.foreign||proof.historicalUrl&&ad.url&&proof.historicalUrl!==ad.url||
            canonical&&(canonical.startsWith('category:')?proof.category&&proof.category!==canonical.slice(9):
              proof.owner&&proof.owner!==canonical))return true;
        }
        assignments.set(row,proof);return false;
      }
      if(!ad||denied.has(row[3])||!ad.url&&!ad.foreign)return true;
      if(ad.url)assignments.set(row,{url:ad.url});
      return false;
    });
    if(ambiguous){
      for(const {scope}of verified)note(scope,'direct_history_unconfirmed');
      continue;
    }
    const totalsFor=lines=>{
      const metrics={};
      for(const [key,i]of [['impressions',6],['clicks',7],['cost',8]])
        if(lines.every(row=>num(row[i]))){
          const value=lines.reduce((sum,row)=>sum+(key==='cost'?Math.round(row[i]*100):row[i]),0);
          if(!count(value))throw error('api_schema');
          metrics[key]=key==='cost'?value/100:value;
        }
      if(metrics.impressions>0&&num(metrics.clicks))metrics.ctr=100*metrics.clicks/metrics.impressions;
      if(metrics.clicks>0&&num(metrics.cost))metrics.cpc=metrics.cost/metrics.clicks;
      if(metrics.impressions>0&&num(metrics.cost))metrics.cpm=1000*metrics.cost/metrics.impressions;
      return metrics;
    };
    for(const {scope,url,config,role,category}of verified){
      const matches=rows.filter(row=>{
        const at=assignments.get(row);
        if(!at)return false;
        if(category)return at.proofs?at.category===category:!shared.has(scope)&&at.url===url;
        return at.proofs?at.owner===scope:!shared.has(scope)&&at.url===url;
      });
      if(!matches.length){
        if(period.end>settled)note(scope,'direct_statistics_settling');
        else if(!config||config.after.end<=settled)note(scope,'direct_scope_no_statistics');
        continue;
      }
      if(rows.some(row=>{
        const at=assignments.get(row);
        return at?.proofs&&(category?!at.category:!at.owner);
      })){note(scope,'direct_history_unconfirmed');continue;}
      let metrics;
      try{
        metrics=totalsFor(matches);
        for(const [network,prefix]of [['SEARCH','search'],['AD_NETWORK','network']]){
          const lines=matches.filter(row=>row[4]===network);
          if(!lines.length)continue;
          for(const [key,value]of Object.entries(totalsFor(lines)))metrics[prefix+key[0].toUpperCase()+key.slice(1)]=value;
        }
      }catch(e){note(scope,e.code||'api_schema');continue;}
      if(!Object.keys(metrics).length){note(scope,'partial_statistics');continue;}
      for(const row of matches){
        const {proofs:confirmed}=assignments.get(row);
        const fact=confirmed||(!category?[{campaign:row[0],group:row[2],ad:row[3],owner:scope,url,
          start:row[10],end:row[10],source:'direct-url'}]:[]);
        for(const link of fact)links.set(JSON.stringify(link),link);
      }
      const usesLanding=matches.some(row=>{
        const at=assignments.get(row);
        return !at.proofs||!at.proofs.some(link=>link.source==='xlsx'&&(category?link.category===category&&!link.categoryByUrl:link.owner===scope&&!link.ownerByUrl));
      });
      emit({scope,url,config,role},period,metrics,spec.type,
        [hash([...new Set(matches.map(row=>JSON.stringify([row[0],row[2],row[3],row[4]])))].sort())],usesLanding);
    }
  }
  const failures=Object.values(assessmentErrors);
  const action=failures.includes('rate_limit')?'rate_limit':failures.includes('report_pending')?'report_pending':
    !assessment.length&&!datasets.length?assessmentErrors['']||failures[0]||'no_statistics':'';
  return {resource,datasets,assessment,assessmentErrors,...(links.size?{directOwnership:[...links.values()].slice(0,1500)}:{}),
    ...(action?{action}:{}),...(retryAfter?{retryAfter}:{})};
}

async function direct(input, read, now) {
  const checked=await directDiscover({...input,reportContext:true},read,input.principal);
  const {resource,inventory,headers,selected}=checked;
  if(checked.action)return {resource:resource||checked.mine,datasets:[],action:checked.action};
  if(input.confirmedResource && (resource.id!==input.confirmedResource.id || resource.account!==input.confirmedResource.account))
    throw error('resource_mismatch');
  if(input.v7)return directPassportReports(input,read,now,checked);
  const call=(service,params)=>directCall(read,service,params,headers);
  const listEntities=async(service,key,fields)=>{
    const rows=[];
    for (let cursor=0;cursor<input.campaignIds.length;cursor+=10) {
      const members=input.campaignIds.slice(cursor,cursor+10);
      let offset=0;
      for(let page=0;page<4;page++){
        const result=(await call(service,{SelectionCriteria:{CampaignIds:members.map(directId)},
          FieldNames:fields,Page:{Limit:250,Offset:offset}}))?.result;
        if(!Array.isArray(result?.[key]))throw error('api_schema');
        for(const row of result[key]){
          if(!id(row.Id)||!members.includes(id(row.CampaignId)))throw error('api_schema');
          rows.push({id:id(row.Id),campaignId:id(row.CampaignId),groupId:id(row.AdGroupId),
            name:bounded(row.Name,256),state:bounded(row.State,64),status:bounded(row.Status,64),type:bounded(row.Type,64)});
        }
        if(result.LimitedBy===undefined)break;
        if(!Number.isSafeInteger(result.LimitedBy)||result.LimitedBy<=offset||page===3)throw error('inventory_partial');
        offset=result.LimitedBy;
      }
    }
    return rows;
  };
  const enrich=await Promise.allSettled([
    listEntities('adgroups','AdGroups',['Id','CampaignId','Name','Status','Type']),
    listEntities('ads','Ads',['Id','CampaignId','AdGroupId','State','Status','Type']),
  ]);
  if(enrich.some(row=>row.reason?.code==='authorization_revoked'))throw error('authorization_revoked');
  const [groups,ads]=enrich.map(row=>row.status==='fulfilled'?row.value:null);
  const period = window30(now, 'Europe/Moscow', input.anchor);
  const settled = await Promise.allSettled(Object.entries(REPORTS).map(async ([kind, spec]) => {
    const body = { params: { SelectionCriteria: { DateFrom:period.start,DateTo:period.end,
      Filter:[{ Field:'CampaignId',Operator:'IN',Values:[...selected] }] },
      FieldNames:spec.fields, ReportName:'GURU_' + hash([resource.id,kind,period,[...selected].sort()]).slice(0,28),
      ReportType:spec.type, DateRangeType:'CUSTOM_DATE', Format:'TSV', IncludeVAT:'NO' } };
    const tsv = await read(DIRECT + 'reports', { method:'POST', body, tsv:true, direct:true, headers:{
      ...headers, processingMode:'auto', returnMoneyInMicros:'false', skipReportHeader:'true', skipReportSummary:'true' } });
    return directTsv(tsv,spec.fields,selected,kind);
  }));
  const [perf, queries] = settled.map(row => row.status === 'fulfilled' ? row.value : null);
  const failure = settled.find(row=>row.status==='rejected')?.reason;
  if (!perf && !queries) throw failure || error('api_unavailable');
  if (failure && ['authorization_revoked','changed_connection'].includes(failure.code)) throw failure;
  const metrics = {};
  if (perf?.length) for (const [key,index] of [['impressions',6],['clicks',7],['cost',8]]) {
    if (perf.every(row=>num(row[index]))) metrics[key]=perf.reduce((sum,row)=>sum+row[index],0);
  }
  if (metrics.impressions > 0 && num(metrics.clicks)) metrics.ctr = 100 * metrics.clicks / metrics.impressions;
  return { resource, datasets: perf?.length || queries?.length ? [dataset('direct',period,resource,metrics,
    { report:'AD_PERFORMANCE_REPORT', zone:'Europe/Moscow', vat:'excluded', currency:resource.currency,
      campaigns:[...selected].sort() },now,{ complete:!!perf, details:{ inventory, groups, ads, perf, queries } })] : [],
    ...(failure ? { action:failure.code, retryAfter:failure.retryAfter } : !groups||!ads?{action:'inventory_partial'}:{}) };
}

async function wordstat(input, config, read, now, debit) {
  if (!/^[a-z0-9-]{5,50}$/i.test(config?.folderId || '') || typeof config.apiKey !== 'string' || !config.apiKey)
    throw error('cloud_setup_required');
  if (!Number.isSafeInteger(config.remaining) || config.remaining < 1) throw error('budget_required');
  const phrase = bounded(input.phrase,400)?.trim(), region = id(input.region);
  if (!phrase || !date(input.from) || !date(input.to) || input.to > WORDSTAT_END ||
      input.from > input.to || Date.parse(input.to) - Date.parse(input.from) > 90*DAY) throw error('wordstat_historical_only');
  await debit(); // Reserve before the request, including requests that later fail or time out.
  const resource = { id: config.folderId };
  const body = { folderId:config.folderId, phrase, period:'PERIOD_DAILY', fromDate:input.from+'T00:00:00Z',
    toDate:input.to+'T23:59:59Z', regions:region?[region]:[] };
  const raw = await read('https://searchapi.api.cloud.yandex.net/v2/wordstat/dynamics',
    { method:'POST', headers:{ Authorization:'Api-Key '+config.apiKey }, body });
  if (!Array.isArray(raw.results) || raw.results.length > 91) throw error('api_schema');
  const seen = new Set();
  const days = raw.results.map(row => {
    const dt = date(String(row?.date).slice(0,10));
    const n = /^\d{1,16}$/.test(String(row?.count)) ? Number(row.count) : NaN;
    if (!dt || dt < input.from || dt > input.to || !count(n) || seen.has(dt)) throw error('api_schema');
    seen.add(dt);
    return [dt,n];
  }).sort((a,b)=>a[0].localeCompare(b[0]));
  const period = {start:input.from,end:input.to};
  return { resource, datasets: days.length ? [dataset('wordstat',period,resource,{}, { report:'historical-demand', phrase, region, cap: WORDSTAT_END },now,
    { observedThrough:days[days.length-1][0], complete:days.length === (Date.parse(period.end)-Date.parse(period.start))/DAY+1, details:{days} })] : [] };
}
module.exports = { OAUTH_SCOPE, SOURCES, WORDSTAT_END, error, hash, inputs, window30, measurementPeriods, evaluation, evaluationRanges, evaluationPair, evaluationPrefix, exactUrl, pageExpression, webmasterHistory, webmasterPages, webmasterPrefix, exportDays, parseWebmasterExport, metrika, metrikaDiscover, direct, directDiscover, directPrincipal, wordstat, wordstatKey };

// Operator-only provisioning. The key is typed into a local terminal without
// echo, never a command argument, browser input, environment file or log.
if (require.main === module) {
  (async () => {
    const [action,projectId,folderId,budgetText]=process.argv.slice(2);
    if(action!=='configure-wordstat'||process.argv.length!==6||!process.stdin.isTTY||
       !/^[\w-]{1,180}$/.test(projectId||'')||!/^[a-z0-9-]{5,50}$/i.test(folderId||'')||
       !/^(?:0|[1-9]\d{0,3})$/.test(budgetText||'')) {
      process.stderr.write('Usage: node yandex-passport.cjs configure-wordstat <project-id> <folder-id> <approved-request-count>\n');
      process.exitCode=2;return;
    }
    const {createKeychain}=require('./local-keychain.cjs');
    const {createInterface}=require('node:readline/promises');
    const {Writable}=require('node:stream');
    const muted=new Writable({write(_chunk,_encoding,done){done();}});
    const io=createInterface({input:process.stdin,output:muted,terminal:true,historySize:0});
    const controller=new AbortController();
    io.once('SIGINT',()=>controller.abort());
    let apiKey;
    try {
      process.stderr.write('Wordstat API key (hidden): ');
      apiKey=(await io.question('',{signal:controller.signal})).trim();
    } finally {io.close();process.stderr.write('\n');}
    if(!/^[a-z\d_.-]{20,512}$/i.test(apiKey))throw error('invalid_key');
    await createKeychain().set(wordstatKey(__dirname,projectId),{folderId,remaining:Number(budgetText),apiKey});
    process.stdout.write('Wordstat configuration saved to macOS Keychain. No provider request was made.\n');
  })().catch(()=>{
    process.stderr.write('Wordstat configuration not saved. Check the key format and macOS Keychain.\n');process.exitCode=1;
  });
}
