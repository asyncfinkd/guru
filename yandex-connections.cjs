'use strict';
// Credentials are kept once per service/account. A project stores a public
// resource proof, not another copy of a grant. Only this registry opens a scope.
const { createHash } = require('node:crypto');
const hash = value => createHash('sha256').update(JSON.stringify(value)).digest('hex');
const error = code => Object.assign(new Error(code),{code});
const managed = new Set(['webmaster','metrika','direct']);
const area = (input,resource) => {
  if(input.source==='webmaster')return {target:input.target,host:resource.id};
  if(input.source==='metrika')return {target:input.target,counter:resource.id,goal:input.goal,products:hash(input.products)};
  if(Array.isArray(resource.projectCampaigns))
    return {target:input.target,account:resource.account,clientId:resource.id,campaignIds:resource.projectCampaigns,projectMode:resource.managed===true?'managed':'domain'};
  return {target:input.target,account:input.account,clientId:resource.id,campaignIds:input.campaignIds};
};
const settings = s => hash(s.source==='webmaster'?[s.target]:
  s.source==='metrika'?[s.target,s.counter,s.goal,s.products]:[s.target,s.account,s.campaignIds]);
function createConnections({vault,prefix,locked,now,random}) {
  const proofs=new Map();
  const accountKey=source=>prefix+'account:v2:'+source;
  const bindingKey=(source,projectId)=>prefix+'binding:v2:'+source+':'+hash(projectId);
  const claimsKey=prefix+'binding-ownership:v2';
  const binding=(s)=>vault.get(bindingKey(s.source,s.projectId));
  const owned=(s,r)=>s.source==='direct'?area(s,r).campaignIds.map(id=>[r.id,id]):[[r.id]];
  const claimKey=(source,claim)=>prefix+'resource-owner:v2:'+source+':'+hash(claim);

  async function account(source){
    if(!managed.has(source))throw error('invalid_source');
    const approval=await vault.get(accountKey(source));
    if(!approval)return null;
    const key=approval.credentialKey || accountKey(source);
    const credential=approval.credentialKey?await vault.get(key):approval;
    if(approval.credentialKey && credential?.connectionId!==approval.connectionId)
      return {...approval,key,record:null};
    return {...approval,key,record:credential||null};
  }
  async function putAccount(source,record){
    return locked(accountKey(source),async()=>{
      const initial=await account(source);
      if(initial?.principal?.id && initial.principal.id!==record.principal.id)
        throw error('account_mismatch');
      await vault.set(accountKey(source),record);
      return record;
    });
  }
  async function adopt(s,legacy,key,principal){
    return locked(accountKey(s.source),async()=>{
      const old=await account(s.source);
      if(old)return old;
      if(!legacy?.tokens||!legacy.connectionId||!principal?.id)throw error('authorization_required');
      const current=await vault.get(key);
      if(current?.connectionId!==legacy.connectionId||!current.tokens)throw error('changed_connection');
      await vault.set(accountKey(s.source),{source:s.source,credentialKey:key,clientId:legacy.clientId,
        connectionId:legacy.connectionId,principal});
      return account(s.source);
    });
  }
  function publicAccount(a){
    return a?.principal ? {id:a.principal.id,login:a.principal.login||'',role:a.principal.role||''} : null;
  }
  function status(account,b){
    const connected=!!account?.record?.tokens;
    return {account:publicAccount(account),authorizationStatus:connected?'authorized':account?'reauthorize':'required',
      binding:b ? {id:b.id,resource:b.resource,access:b.access,checkedAt:b.checkedAt,
        ...(b.area.counter?{counter:b.area.counter,goal:b.area.goal}:{}),
        ...(b.area.projectMode?{projectMode:b.area.projectMode,campaignIds:b.area.campaignIds}:{})} : null,
      status:connected ? b?.access==='available'?'connected':'checking' : account?'reauthorize':'disconnected',
      connectionId:b?.id || '', accountVersion:account?.connectionId || ''};
  }
  async function issue(s,a,candidates,reason,fromBinding=null){
    if(!a?.record?.tokens)throw error('authorization_required');
    for(const [key,p]of proofs)if(p.expire<=now())proofs.delete(key);
    const options=[];
    for(const resource of candidates.slice(0,20)){
      const coverage=area(s,resource);
      const same=fromBinding?.principal===a.principal.id&&hash(fromBinding.area)===hash(coverage);
      if(same) {
        const updated=await locked(claimsKey,async()=>{
          const current=await binding(s),author=await account(s.source);
          if(current?.id!==fromBinding.id||author?.connectionId!==a.connectionId||!author.record?.tokens)throw error('changed_connection');
          const next={...current,access:'available',checkedAt:new Date(now()).toISOString()};
          await vault.set(bindingKey(s.source,s.projectId),next); return next;
        });
        return {source:s.source,projectId:s.projectId,target:s.target,...status(a,updated),options:[]};
      }
      const token=random(32);
      proofs.set(hash(token),{s:{projectId:s.projectId,target:s.target,source:s.source},resource,area:coverage,
        claims:owned(s,resource),expire:now()+120000,principal:a.principal.id,accountVersion:a.connectionId,
        previous:fromBinding?.id||'',settings:settings(s)});
      options.push({token,resource});
    }
    while(proofs.size>120)proofs.delete(proofs.keys().next().value);
    return {source:s.source,projectId:s.projectId,target:s.target,...status(a,fromBinding),
      options,action:reason || (options.length>1?'binding_ambiguous':options.length===1?'binding_confirm':'binding_required')};
  }
  async function bind(s,ticket){
    const key=hash(ticket||''),p=proofs.get(key);
    if(!p||p.expire<=now()||p.s.projectId!==s.projectId||p.s.target!==s.target||p.s.source!==s.source||p.settings!==settings(s))
      throw error('binding_proof_invalid');
    proofs.delete(key);
    return locked(claimsKey,async()=>{
      const author=await account(s.source),current=await binding(s);
      if(!author?.record?.tokens||author.principal.id!==p.principal||author.connectionId!==p.accountVersion||
         (current?.id||'')!==p.previous)throw error('changed_connection');
      const reserved=[];
      const tx=random(16), fullKey=bindingKey(s.source,s.projectId);
      try {
        for(const claim of p.claims){
          const k=claimKey(s.source,claim), old=await vault.get(k);
          if(old && old.projectId!==s.projectId){
            // A crash before publishing a binding may leave an inactive claim.
            const active=await vault.get(bindingKey(s.source,old.projectId));
            if(old.expires>now() || active?.claims?.some(value=>hash(value)===hash(claim)))throw error('resource_in_other_project');
          }
          if(old?.projectId===s.projectId)continue;
          await vault.set(k,{projectId:s.projectId,tx,expires:now()+120000});
          reserved.push({k,old});
        }
        const still=await account(s.source);
        if(still?.connectionId!==p.accountVersion||!still.record?.tokens)throw error('changed_connection');
        const b={id:random(18),principal:p.principal,resource:p.resource,area:p.area,claims:p.claims,
          access:'available',checkedAt:new Date(now()).toISOString()};
        await vault.set(fullKey,b);
        return {source:s.source,projectId:s.projectId,target:s.target,...status(still,b)};
      } catch(e) {
        // Keychain may report a failed read-back after writing. Release only
        // reservations which are not referenced by the published binding.
        const active=await vault.get(fullKey).catch(()=>undefined);
        if(active!==undefined) for(const {k,old}of reserved.reverse()){
          const stored=await vault.get(k).catch(()=>null);
          if(stored?.tx===tx&&!active?.claims?.some(claim=>claimKey(s.source,claim)===k)){
            if(old)await vault.set(k,old).catch(()=>{});
            else await vault.remove(k).catch(()=>{});
          }
        }
        throw e;
      }
    });
  }
  function matchesScope(s,b){
    if(s.source==='direct'&&b?.area.projectMode){
      if(!s.v7||s.target!==b.area.target)return false;
      if(s.account&&![b.resource.id,b.resource.account].includes(s.account))return false;
      return !s.campaignIds.length||hash(s.campaignIds)===hash(b.area.campaignIds);
    }
    if(s.source==='metrika'&&s.catalogV2){
      // A landing report narrows the already verified counter. The catalogue
      // can evolve without re-authorizing or changing the resource binding.
      return !!b&&b.area.target===s.target&&(!s.counter||s.counter===b.area.counter)&&s.goal===b.area.goal;
    }
    return !!b&&!(s.source==='metrika'&&s.counter&&s.counter!==b.area.counter)&&hash(b.area)===hash(area(s,b.resource));
  }
  async function verify(s){
    const b=await binding(s);
    if(!b)return null;
    if(!s.bindingId||s.bindingId!==b.id||b.area.target!==s.target||b.access!=='available')throw error('binding_mismatch');
    const a=await account(s.source);
    if(!a?.record?.tokens)throw error('authorization_revoked');
    if(a.principal.id!==b.principal)throw error('account_mismatch');
    if(!matchesScope(s,b))throw error('binding_mismatch');
    return {a,b};
  }
  async function noteAccess(s,expected,access){
    await locked(claimsKey,async()=>{
      const actual=await binding(s);
      if(actual?.id!==expected.id)throw error('changed_connection');
      if(actual.access===access&&now()-Date.parse(actual.checkedAt)<300000)return;
      await vault.set(bindingKey(s.source,s.projectId),{...actual,access,checkedAt:new Date(now()).toISOString()});
    });
  }
  return {accountKey,account,putAccount,adopt,binding,status,issue,bind,verify,matchesScope,noteAccess};
}
module.exports={createConnections,managed};
