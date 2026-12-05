import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import vm from 'node:vm';
const source=readFileSync(process.env.GURU_UNIT_SOURCE||new URL('../app.js',import.meta.url),'utf8');
const fn=(name,optional=false)=>{const start=source.indexOf(`function ${name}(`);if(optional&&start<0)return '';assert(start>=0,name);return source.slice(start,source.indexOf('\n}',start)+2)};
const products=[{id:'goat',name:'Символ 2027 года «Коза»',categoryIds:['cat-a'],source:{kind:'gate1',cardId:'card-24',rowId:'missing',rowIndex:0}},{id:'other',name:'Символ 2027 года «Коза»',categoryIds:['cat-b']}];
const categories=[{id:'cat-a',name:'Подарки'},{id:'cat-b',name:'Другие'}];
const cards=[{id:'card-24',pageRows:[]}];
const state={project:{catalogItemsV189:products},gates:[{cards}]};
const ctx=vm.createContext({guruRenderReadCacheV470:null,localStorage:{getItem:()=>null},GuruBrownCalculator:{storageKey:key=>key,valid:()=>false},g5DirectBusinessGoal:()=>null,g5DirectGoalSnapshot:()=>null,state,guruV185Text:v=>String(v??'').trim(),pv130ProductsFromGate0:()=>categories.map(x=>x.name),g1pcGroupableCards:()=>cards,g1pcCardKind:()=> 'product',guruV194Products:()=>products,guruV194Product:id=>products.find(x=>x.id===id),megaPlatformProductCategoryIds:p=>p.categoryIds||[],guruV185ProductById:id=>categories.find(x=>x.id===id),gate1LandingPreferredKindV235:()=> 'product',uv130MigrateLegacyRoute(){}});
const cstart=source.indexOf('const UNIT_V130_BLANK_ITEM ='),cend=source.indexOf('\nfunction uv130BlankItem',cstart);
vm.runInContext(source.slice(cstart,cend)+'\n'+source.slice(source.indexOf('const uv130BrownSource = '),source.indexOf('function uv130EconomicsSourceView('))+'\n'+['uv130BlankItem','uv130ItemHasData','uv130Catalog','uv130CatalogItem','ensureUnitV130','uv130ActiveEntries','uv130GoalPlan','uv130CalculatorKey','gate1FilterUv130Entries','gate8ExactEconomicsV230'].map(n=>fn(n,n==='uv130CatalogItem')).join('\n'),ctx);
let checks=0;const check=(label,run)=>{run();checks++;console.log('PASS',label)};
check('catalog products exist without Gate 1 rows; same names keep distinct IDs',()=>{
 const units=ctx.ensureUnitV130().items.filter(x=>['goat','other'].includes(x.product_id));assert.equal(units.length,2);assert.equal(cards[0].pageRows.length,0);
 assert.equal(ctx.uv130ActiveEntries().filter(x=>x.item.product_id==='goat').length,1);
});
check('repeat/rename/category change preserves one calculation and its values',()=>{
 const unit=state.unitV130.items.find(x=>x.product_id==='goat');unit.steps={revenue:{avgCheck:'4900'},margin:{marginPct:'40'}};const key=unit.productKey;products[0].name='Новое имя';products[0].categoryIds=['cat-b'];
 for(let i=0;i<3;i++)ctx.ensureUnitV130();assert.equal(state.unitV130.items.filter(x=>x.product_id==='goat').length,1);assert.equal(unit.productKey,key);assert.equal(unit.steps.revenue.avgCheck,'4900');assert.equal(unit.directionKey,'Другие');
});
check('exact legacy page ID reuses saved object and calculator key',()=>{
 const legacy={catalogKind:'product',type:'product',product_id:'cat-a',sourceItemId:'missing',productKey:'item:old-category:missing',name:'Старое имя',steps:{revenue:{avgCheck:'8800'},adLimits:{allowedCpa:'700'}}};state.unitV130={items:[legacy]};ctx.ensureUnitV130();assert.equal(state.unitV130.items.find(x=>x.product_id==='goat'),legacy);assert.equal(legacy.productKey,'item:old-category:missing');assert.equal(legacy.steps.adLimits.allowedCpa,'700');assert.equal(ctx.gate8ExactEconomicsV230('goat').aov,'8800');
});
check('another product owner and stale rowIndex never supply data',()=>{
 const foreign={catalogKind:'product',product_id:'other',sourceItemId:'missing',productKey:'foreign-key',steps:{revenue:{avgCheck:'999'}}};state.unitV130={items:[foreign]};cards[0].pageRows=[{id:'missing',catalogItemIdV189:'other',direction:'Подарки',name:'Чужой товар'}];ctx.ensureUnitV130();const unit=state.unitV130.items.find(x=>x.product_id==='goat');assert.notEqual(unit,foreign);assert.deepEqual(Object.keys(unit.steps),[]);assert.equal(foreign.steps.revenue.avgCheck,'999');
});
check('legacy calculation can use any exact owned page without a new duplicate',()=>{
 cards[0].pageRows=[{id:'first-page',catalogItemIdV189:'goat'},{id:'saved-page',catalogItemIdV189:'goat'}];
 const saved={catalogKind:'product',sourceItemId:'saved-page',productKey:'saved-calculator-key',product_id:'cat-b',steps:{revenue:{avgCheck:'3210'}}};state.unitV130={items:[saved]};ctx.ensureUnitV130();assert.equal(state.unitV130.items.find(x=>x.product_id==='goat'),saved);assert.equal(saved.sourceItemId,'saved-page');assert.equal(saved.productKey,'saved-calculator-key');assert.equal(state.unitV130.items.filter(x=>x.product_id==='goat').length,1);
});
check('a conflicting productKey never overrides another live product ID',()=>{
 const foreign={catalogKind:'product',product_id:'other',productKey:'goat',steps:{revenue:{avgCheck:'111'}}};state.unitV130={items:[foreign]};ctx.ensureUnitV130();assert.equal(foreign.product_id,'other');assert.equal(foreign.steps.revenue.avgCheck,'111');const own=state.unitV130.items.find(x=>x.product_id==='goat');assert.notEqual(own,foreign);assert.notEqual(own.productKey,foreign.productKey,'Different product IDs must never share calculator storage');own.steps.revenue={avgCheck:'222'};products.reverse();assert.equal(ctx.gate8ExactEconomicsV230('goat').aov,'222');products.reverse();
});
check('an existing exact-ID unit with no key also gets an unoccupied key',()=>{
 const own={catalogKind:'product',product_id:'goat',productKey:'',name:'Коза',steps:{revenue:{avgCheck:'333'}}},foreign={catalogKind:'product',product_id:'other',productKey:'goat',name:'Другой',steps:{revenue:{avgCheck:'111'}}};state.unitV130={items:[own,foreign]};ctx.ensureUnitV130();assert.equal(state.unitV130.items.find(x=>x.product_id==='goat'),own);assert.notEqual(own.productKey,foreign.productKey);assert.equal(own.steps.revenue.avgCheck,'333');const key=own.productKey;ctx.ensureUnitV130();assert.equal(own.productKey,key);assert.equal(state.unitV130.items.filter(x=>x.product_id==='goat').length,1);
});
check('selected product filter uses product ID independent of category/page hints',()=>{
 const entries=ctx.uv130ActiveEntries();const filtered=ctx.gate1FilterUv130Entries(entries,{active:true,categoryId:'unknown',productId:'goat',sourceRowId:'stale'});const productEntries=filtered.filter(x=>x.item.catalogKind!=='direction');assert.equal(productEntries.length,1);assert.equal(productEntries[0].item.product_id,'goat');assert.equal(productEntries[0].item.open,true);
});
check('catalog/source product objects are not copied or modified',()=>{
 const before=JSON.stringify(products);ctx.ensureUnitV130();ctx.uv130ActiveEntries();assert.equal(JSON.stringify(products),before);assert.equal(products.length,2);assert.equal(cards[0].pageRows.length,2);
});
console.log(`${checks} PASS, 0 FAIL`);
