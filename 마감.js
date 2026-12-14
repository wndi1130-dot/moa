'use strict';
// 애니메이션은 상태 변경을 막지 않는다. 같은 요소에서 방향이 바뀌면 이전 동작을 취소한다.
const motionMedia=matchMedia('(prefers-reduced-motion: reduce)');
const movements=new Map();
function play(el,frames,duration=210,easing='cubic-bezier(.22,.8,.22,1)',extra={}){
 if(!el||!el.isConnected||motionMedia.matches||document.hidden||!el.animate)return;
 movements.get(el)?.cancel();
 const anim=el.animate(frames,{duration,easing,...extra});
 movements.set(el,anim);
 const clear=()=>{if(movements.get(el)===anim)movements.delete(el)};
 anim.oncancel=clear;anim.onfinish=clear;
}
function stopDecorations(){
 for(const anim of movements.values())anim.cancel();
 movements.clear()
}
motionMedia.addEventListener('change',()=>{if(motionMedia.matches){stopDecorations();stopMotion();alignWeek()}});
document.addEventListener('visibilitychange',()=>{if(document.hidden)stopDecorations()});
const liftIn=(el,dy=6,ms=225)=>play(el,[{opacity:.2,transform:'translateY('+dy+'px)'},{opacity:1,transform:'translateY(0)'}],ms);
function sectionEnter(){
 const target={timeline:'#timeline',schedule:'#timeMain',week:'.weekInner',list:'#diary',month:'#diary',results:'#results',find:'#find'}[page()];
 liftIn($(target),7,245);
 const anchor=$('nav [aria-current]');
 if(anchor)play(anchor,[{scale:'.92',opacity:.75},{scale:'1',opacity:1}],250,'cubic-bezier(.2,.9,.28,1.24)');
}
function sheetEnter(replace){
 const dialog=$('#dialog');
 if(replace){liftIn($('#content'),4,160);return}
 play(dialog,[{scale:'.965',opacity:0,translate:'0 7px'},{scale:'1',opacity:1,translate:'0 0'}],210,'cubic-bezier(.17,.8,.24,1.08)')
}
function weekEnter(dir){
 play($('.timeMatrix'),[{opacity:.38,translate:dir*28+'px 0'},{opacity:1,translate:'0 0'}],250);
 liftIn($('.schedTitle'),3,180);
}
function moveIndicator(first,selector){
 if(!first||motionMedia.matches)return;
 const el=$(selector);if(!el)return;
 const to=el.getBoundingClientRect(),dx=first.left-to.left;
 if(Math.abs(dx)<1||Math.abs(first.top-to.top)>8)return;
 play(el,[{translate:dx+'px 0',opacity:.48},{translate:'0 0',opacity:1}],190);
}
function deadlineHint(d,clock,foreign=false){
 if(!validDate(d))return '기한은 공고에서 확인하세요';
 if(!clock)return foreign?'현지 날짜 · 마감 시각 확인 필요':'마감 시각은 공고에서 확인하세요';
 if(!validTime(clock))return '마감 시각 확인 필요';
 const minutes=Math.ceil((Date.parse(d+'T'+clock+':00+09:00')-Date.now())/60000);
 if(minutes<0)return '마감 시각이 지났습니다';
 if(!minutes)return '지금 마감';
 const days=Math.floor(minutes/1440),hours=Math.floor(minutes%1440/60),mins=minutes%60;
 return '마감까지 '+(days?days+'일 ':'')+(hours?hours+'시간 ':'')+(!days&&mins?mins+'분':'').trim()
}
function deadlineLabel(e){
 if(!e||e.kind!=='마감')return '';
 return '<div class="deadlineNote" data-due="'+esc(e.date)+'" data-clock="'+esc(e.time||'')+'">'+esc(deadlineHint(e.date,e.time))+'</div>'
}
function listingTiming(r){
 const reliable=['registration','official'].includes(r.deadlineKind);
 const title=r.deadlineKind==='registration'?'접수 마감':r.deadlineKind==='official'?'작품 제출 마감':'목록에 표시된 일정';
 const note=r.stale?'저장본 · 원문에서 날짜를 다시 확인하세요':reliable?deadlineHint(r.date,r.time):deadlineHint(r.date,'',r.src==='Devpost');
 const date=r.date?fmt(r.date)+(r.time?' '+r.time+(reliable?' KST':''):''):'상세 공고 확인';
 return '<div class="listingTiming"><div><small>'+title+'</small><strong>'+esc(date)+'</strong></div><span '+(!r.stale&&reliable?'data-due="'+esc(r.date)+'" data-clock="'+esc(r.time)+'"':'')+'>'+esc(note)+'</span></div>'
}
function refreshDue(){
 document.querySelectorAll('#dialog[open] [data-due]').forEach(v=>{v.textContent=deadlineHint(v.dataset.due,v.dataset.clock)})
}
let scanProgress=null;
function beginProgress(keys){
 scanProgress={total:keys.length,done:new Set()};showProgress()
}
function finishSource(key){
 if(!scanProgress||scanProgress.done.has(key))return;
 scanProgress.done.add(key);showProgress()
}
function showProgress(){
 if(!scanBusy||!scanProgress)return;
 const el=$('#scanReport'),n=scanProgress.done.size,total=scanProgress.total;
 const stepTxt=n===0?'01 수집처 '+total+'곳 스캔 시작':n<total?'01 목록 스캔 · 02 일정·자격 파싱':'03 추천 점수·변동 정렬';
 if(!el.querySelector('progress')){
   el.hidden=false;el.classList.remove('trouble');
   el.innerHTML='<div class="scanLine"><span></span><b></b></div><progress aria-label="확인한 모집 목록"></progress>';
 }
 el.setAttribute('aria-busy','true');
 el.querySelector('.scanLine span').textContent=stepTxt;
 el.querySelector('b').textContent=n+' / '+total;
 const bar=el.querySelector('progress');bar.max=total;bar.value=n
}
function showScanSummary(el,text,failed){
 el.removeAttribute('aria-busy');el.textContent='';
 const label=document.createElement('span');label.textContent=text;
 el.append(label);
 if(!scanBusy||!scanProgress||scanProgress.done.size!==scanProgress.total)return;
 el.insertAdjacentHTML('beforeend',btn('sources',failed?'상태 확인':'수집 내역','','scanDetail'));
 liftIn(el,4,180)
}
function burstResults(){
 liftIn($('#feature'),5,200);
 if(motionMedia.matches)return;
 [...document.querySelectorAll('#recs .record')].slice(0,5).forEach((row,i)=>{
   play(row,[{opacity:.4,translate:'0 5px'},{opacity:1,translate:'0 0'}],200,undefined,{delay:i*22,fill:'backwards'})
 })
}
document.addEventListener('pointerdown',e=>{
 const b=e.target.closest('button:not(:disabled),a.switchVertical,nav a');
 if(!b||e.button!==0||b.closest('#tape')||b.matches('.looseAdd'))return;
 play(b,[{scale:'1'},{scale:'.972'},{scale:'1'}],210,'cubic-bezier(.3,.7,.3,1)')
},{passive:true});
