'use strict';
const { probe, diagnose, target, pageUrl, failure } = require('./site-check.cjs');
// Module is reloaded by the existing local API router. Keep a process-wide budget.
const budgetKey = Symbol.for('guru.siteCheck.budget');
const budget = globalThis[budgetKey] ||= { busy:false, last:0 };
module.exports = async (req,res) => {
  res.setHeader('Cache-Control','no-store');
  const host = req.headers.host;
  if (req.method!=='POST' || req.headers['x-guru-site-check']!=='1' ||
      !/^localhost:\d+$|^127\.0\.0\.1:\d+$/.test(host || '') ||
      req.headers.origin!==`http://${host}` ||
      (req.headers['sec-fetch-site'] && req.headers['sec-fetch-site']!=='same-origin'))
    return res.status(403).json({error:'same_origin_required'});
  const body=req.body;
  // The browser sends only its canonical company URL and current project identity.
  if (!body || typeof body.projectId!=='string' || !body.projectId || body.projectId.length>200 || Object.keys(body).some(k=>!['projectId','url','kind','urls','sitemaps','pages','discover','excludeUrls','pageOnly','sitemapOnly','operationId','legalTerms','cookieSignals'].includes(k)))
    return res.status(400).json({error:'invalid_request'});
  try { target(body.url); if(body.kind!==undefined&&body.kind!=='pages')throw Error('invalid_request'); if(body.kind==='pages'){if(!Array.isArray(body.urls)||!body.urls.length||body.urls.length>(body.sitemapOnly?320:40)||!Array.isArray(body.sitemaps)||body.sitemaps.length>8)throw Error('invalid_request');for(const u of [...body.urls,...body.sitemaps])pageUrl(u,body.url);
    if(body.cookieSignals!==undefined&&(typeof body.cookieSignals!=='boolean'||body.pageOnly!==true||body.urls.length>6||body.sitemaps.length))throw Error('invalid_request');
    if(body.legalTerms!==undefined&&(typeof body.legalTerms!=='boolean'||body.pageOnly!==true))throw Error('invalid_request');
    if(body.excludeUrls!==undefined&&(!Array.isArray(body.excludeUrls)||body.excludeUrls.length>10000))throw Error('invalid_request');
    for(const u of body.excludeUrls||[])pageUrl(u,body.url);
    if(body.discover!==undefined&&typeof body.discover!=='boolean'||body.pageOnly!==undefined&&typeof body.pageOnly!=='boolean'||body.sitemapOnly!==undefined&&typeof body.sitemapOnly!=='boolean'||body.discover&&(body.pageOnly||body.sitemapOnly)||body.pageOnly&&body.sitemapOnly)throw Error('invalid_request');
    if(body.pages!==undefined&&(!Array.isArray(body.pages)||body.pages.length>320||body.pages.some(p=>!p||typeof p.url!=='string'||p.url.length>2048||typeof p.name!=='string'||p.name.length>300||p.id&&String(p.id).length>200||p.confirmed!==undefined&&typeof p.confirmed!=='boolean'||p.indexable!==undefined&&typeof p.indexable!=='boolean'||p.sources&&(!Array.isArray(p.sources)||p.sources.length>320))))throw Error('invalid_request');}else if(body.urls||body.sitemaps||body.legalTerms!==undefined||body.cookieSignals!==undefined)throw Error('invalid_request'); } catch { return res.status(400).json({error:'invalid_domain',...failure('invalid_domain')}); }
  if(body.operationId!==undefined&&(typeof body.operationId!=='string'||!/^[a-f0-9-]{36}$/.test(body.operationId)))return res.status(400).json({error:'invalid_request'});
  const canonical=target(body.url).url;
  if(body.operationId&&(!budget.operation||budget.operation.id!==body.operationId||budget.operation.projectId!==body.projectId||budget.operation.target!==canonical||budget.operation.until<Date.now()))return res.status(409).json({error:'expired_operation',message:'Время этого запуска истекло. Повторите проверку.'});
  if(budget.busy || Date.now()-budget.last<1500) return res.status(429).json({error:'busy',message:'Проверка уже выполняется. Подождите и повторите.'});
  budget.busy=true;budget.last=Date.now();
  if(body.kind==='pages'&&!body.operationId)budget.operation={id:require('node:crypto').randomUUID(),projectId:body.projectId,target:canonical,until:Date.now()+60000,robots:new Map()};
  try { res.json({projectId:body.projectId,...(body.kind==='pages'?{operationId:budget.operation.id}:{}),...await (body.kind==='pages'?diagnose(body.url,body.urls,body.sitemaps,{discover:body.discover===true,excludedUrls:body.excludeUrls||[],pageOnly:body.pageOnly===true,sitemapOnly:body.sitemapOnly===true,robotsCache:budget.operation?.robots,descriptors:body.pages||[],legalTerms:body.legalTerms===true,cookieSignals:body.cookieSignals===true}):probe(body.url))}); }
  catch { res.status(503).json({error:'network',...failure('network')}); }
  finally { budget.busy=false; }
};
