'use strict';
const periodView={first:addDay(today(),-3),days:28,public:false,selected:'',selectedGid:'',rows:[]};
const distanceDays=(a,b)=>Math.round((dateObj(b)-dateObj(a))/86400000);
const shortDay=d=>Number(d.slice(5,7))+'.'+d.slice(8);
function validPeriodForm(start,clock,end,due){
 if(clock&&!start){notify('시작 시각을 입력하려면 시작일을 선택하세요.');return false}
 if(start&&end&&(start>end||start===end&&clock&&due&&clock>due)){notify('시작일과 마감일의 순서를 확인하세요.');return false}
 return true
}
function periodStart(item){
 if(!item||!validDate(item.date))return '';
 let start=item.startDate;
 if(!start&&item.sourceKey==='bizinfo'){
  const range=(item.info||'').match(/(\d{4}-\d{2}-\d{2})\s*~\s*(\d{4}-\d{2}-\d{2})$/);
  if(range&&range[2]===item.date)start=range[1]
 }
 return validDate(start)&&start<=item.date?start:''
}
function pairStart(e,events){
 const start=periodStart(e);
 if(start)return {date:start,time:e.startTime||'',task:'시작'};
 if(!e||!validDate(e.date))return null;
 const type=e.task==='개발 종료'?/^개발 시작$/:/작품 제출|제작 마감/.test(e.task)?/^(제작|개발) 시작$/:/신청|지원|제안서|접수/.test(e.task)?/^(접수|참가 신청|지원) 시작$/:null;
 if(!type)return null;
 const same=events.filter(i=>i.name===e.name&&i.date<=e.date);
 const candidates=same.filter(i=>type.test(i.task)&&!same.some(j=>j.id!==e.id&&j.kind==='마감'&&i.date<j.date&&j.date<e.date));
 return candidates.length===1?candidates[0]:null
}
function periodCaption(e){
 if(e.kind!=='마감'&&e.task!=='개발 종료')return '';
 const start=pairStart(e,allEvents());
 return start?rangeCaption(start.date,e.date,start.time,e.time):''
}
function listingPeriod(r){
 const start=periodStart(r);
 return start?rangeCaption(start,r.date,r.startTime,r.time):''
}
function rangeCaption(start,end,startTime,time){
 const total=distanceDays(start,end)+1;
 const elapsed=Math.max(0,Math.min(total,distanceDays(start,today())+1));
 const label=today()<start?'시작 '+dd(start):today()>end?'종료':total+'일 중 '+elapsed+'일째';
 return '<div class="rangeCaption"><div><b>시작 '+esc(md(start)+' '+(startTime||''))+'</b><span>'+esc(label)+'</span></div><i><em style="width:'+100*elapsed/total+'%"></em></i><div><span>'+durationLabel(start,end,startTime,time)+'</span><b>종료 '+esc(md(end)+' '+(time||''))+'</b></div></div>'
}
function durationLabel(start,end,from,to){
 if(!from||!to||!validTime(from)||!validTime(to))return (distanceDays(start,end)+1)+'일간';
 const minutes=Math.round((Date.parse(end+'T'+to+':00+09:00')-Date.parse(start+'T'+from+':00+09:00'))/60000);
 const days=Math.floor(minutes/1440),hours=Math.floor(minutes%1440/60),rest=minutes%60;
 return [days?days+'일':'',hours?hours+'시간':'',rest?rest+'분':''].filter(Boolean).join(' ')||'같은 시각'
}
function myPeriods(){
 if(typeof ensureFeedDrifts==='function')ensureFeedDrifts();
 const events=allEvents().sort(byDate),idx=typeof contestIndex==='function'?contestIndex():null;
 const annByGroup=new Map();
 for(const v of events){
  const isAnn=typeof isAnnouncementTask==='function'?isAnnouncementTask(v):/결과\s*발표|심사\s*발표|선정\s*발표|본선\s*발표|결선\s*발표|수상자\s*발표/.test(v.task);
  if(isAnn&&validDate(v.date)){
   const key=idx?.byEvent.get(v.id)?.gid||('n:'+compact(v.name));
   let arr=annByGroup.get(key);if(!arr){arr=[];annByGroup.set(key,arr)}
   arr.push(v);
  }
 }
 return events.filter(e=>(e.kind==='마감'||e.task==='개발 종료'||e.startDate)&&validDate(e.date)&&(!e.done||state.showDone)).map(e=>{
   const open=pairStart(e,events);
   const g=idx?idx.byEvent.get(e.id):null;
   const annKey=g?.gid||('n:'+compact(e.name));
   const ann=e.announcement||annByGroup.get(annKey)?.find(v=>v.date>=e.date)?.date;
   const d=(e.link&&typeof feedDrifts!=='undefined'?feedDrifts.get(e.link):null)||null;
   const drift=d&&d.source==='event'&&d.targetId===e.id?d:null;
   const att=typeof inferAttendance==='function'?inferAttendance(e):{mode:'unknown',place:''};
   return {key:e.id,gid:g?.gid||'',name:e.name,label:e.tag,task:e.task,start:open?.date||'',startTime:open?.time||'',end:e.date,time:hasClock(e.time)?e.time:'',ann:validDate(ann)?ann:'',link:e.link,event:e,drift,prevEnd:e.prevDate||'',category:g?.category||inferCategory(e),isGlobal:g?.isGlobal||isGlobalItem(e),attendance:att.mode!=='unknown'?att.mode:(g?.attendance||'unknown'),place:att.place||g?.place||'',eligibility:g?.eligibility||'',phases:g?.phases||[],stageSeq:g?.stageSeq||''}
 })
}
function openPeriods(){
 return recommendations({filter:'',query:'',sort:'date',includeCollected:true}).filter(r=>validDate(r.date)).map(r=>({
   key:r.link,gid:'open:'+r.id,name:r.title,label:r.short||r.title,task:r.src,start:periodStart(r),startTime:r.startTime||'',end:r.date,time:hasClock(r.time)?r.time:'',
   ann:validDate(r.announcement)?r.announcement:'',link:r.link,listing:r,provisional:r.stale||r.deadlineKind==='listing',drift:r.drift||null,prevEnd:r.drift?.oldDate||'',
   category:r.category||inferCategory(r),isGlobal:!!r.isGlobal,attendance:r.attendance||'unknown',place:r.place||'',eligibility:r.eligibility||'',phases:[],stageSeq:''
 }))
}
function periodRows(){
 const p=periodView,end=addDay(p.first,p.days-1);
 const rows=p.public?openPeriods():myPeriods();
 return rows.filter(r=>{
  if(r.end>=p.first&&(r.start||r.end)<=end)return true;
  const gd=r.listing?r.prevEnd:(r.drift?.newDate||r.prevEnd);
  return !!(gd&&validDate(gd)&&gd>=p.first&&gd<=end);
 }).sort((a,b)=>a.end.localeCompare(b.end)||a.time.localeCompare(b.time))
}
function markerLabel(r){
 if(r.start>today())return '시작 '+dd(r.start);
 return isPast({date:r.end,time:r.time})?'종료':dd(r.end)
}
function lane(r,i){
 const {first,days,selected}=periodView;
 const a=distanceDays(first,r.start||r.end),b=distanceDays(first,r.end);
 const left=Math.max(0,a),right=Math.min(days,b+1);
 const active=selected===r.key;
 const drifted=!!(r.drift||(r.prevEnd&&r.prevEnd!==r.end));
 const cMeta=(typeof CAT_META!=='undefined'&&CAT_META[r.category])||{label:'공모전',cls:'cat-contest',css:'--moa-contest'};
 const color=(r.end<today()?'past':r.start>today()?'future':diff(r.end)<=4?'soon':'open')+(drifted?' drifted':'')+' '+cMeta.cls;
 const dates=r.start?shortDay(r.start)+' – '+shortDay(r.end):'시작 미확인 · '+shortDay(r.end);
 const subLine=r.stageSeq&&r.phases?.length>1?r.stageSeq:dates;
 const fill=Math.max(0,Math.min(100,(distanceDays(first,today())+.5-left)*100/(Math.max(.5,right-left))));
 const span=r.start?'<i class="periodBar '+(a<0?'extendLeft ':'')+(b>=days?'extendRight':'')+'" style="left:'+left/days*100+'%;width:'+(right-left)/days*100+'%;--elapsed:'+fill+'%">'+
    ((right-left)/days>.25?'<span>'+esc(dates)+'</span>':'')+'</i>':
    '<i class="periodPin" style="left:'+((b+.5)/days*100)+'%"></i><em class="pinDate" style="left:'+((b+.5)/days*100)+'%">'+shortDay(r.end)+'</em>';
 let cascade='';
 const targetGhost=r.listing?(r.prevEnd&&validDate(r.prevEnd)&&r.prevEnd!==r.end?r.prevEnd:''):(r.drift&&validDate(r.drift.newDate)&&r.drift.newDate!==r.end?r.drift.newDate:(r.prevEnd&&validDate(r.prevEnd)&&r.prevEnd!==r.end?r.prevEnd:''));
 if(targetGhost){
  const isPastGhost=!!(r.listing||!r.drift);
  const gb=distanceDays(first,targetGhost);
  const lo=Math.min(b,gb)+.5,hi=Math.max(b,gb)+.5;
  if(hi>=0&&lo<=days)cascade+='<em class="periodSlip" style="left:'+Math.max(0,lo)/days*100+'%;width:'+Math.max(1,(Math.min(days,hi)-Math.max(0,lo))/days*100)+'%"></em>';
  if(gb>=0&&gb<days)cascade+='<em class="periodGhost'+(isPastGhost?' past':'')+'" style="left:'+(gb+.5)/days*100+'%" title="'+(isPastGhost?'기존 마감 ':'새 마감 ')+targetGhost+'"></em>';
 }
 let annDot='';
 if(r.ann){const ab=distanceDays(first,r.ann);if(ab>=0&&ab<days)annDot='<em class="periodAnn" style="left:'+(ab+.5)/days*100+'%" title="발표 예정 '+r.ann+'"></em>';}
 let connSvg='';
 const visPhases=(r.phases||[]).map(ph=>({...ph,pos:distanceDays(first,ph.date)})).filter(ph=>ph.pos>=-2&&ph.pos<=days+2);
 if(visPhases.length>=2){
  const lines=[],nodes=[];
  const xs=visPhases.map(ph=>((ph.pos+.5)/days*100));
  for(let k=0;k<xs.length-1;k++){
   const x1=xs[k],x2=xs[k+1],cond=visPhases[k+1].conditional;
   if(Math.abs(x2-x1)>0.2)lines.push('<path d="M '+x1.toFixed(2)+' 50 L '+x2.toFixed(2)+' 50" vector-effect="non-scaling-stroke" stroke="var('+cMeta.css+')" stroke-width="1.6"'+(cond?' stroke-dasharray="4 3"':'')+'/>');
  }
  for(let k=0;k<visPhases.length;k++){
   const ph=visPhases[k],x=xs[k];
   if(x<0||x>100||ph.id===r.key)continue;
   const nCls=ph.role==='ann'?'phaseNode ann':ph.role==='prep'?'phaseNode prep':ph.role==='start'?'phaseNode start':ph.role==='submission'?'phaseNode sub':'phaseNode follow';
   nodes.push('<em class="'+nCls+(ph.conditional?' cond':'')+'" style="left:'+x.toFixed(2)+'%" title="'+esc(shortDay(ph.date)+' '+ph.task)+'"></em>');
  }
  if(lines.length)connSvg='<svg class="periodRowSvg" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">'+lines.join('')+'</svg>'+nodes.join('');
 }
 const badges='<span class="periodBadges"><span class="typeBadge '+cMeta.cls+'"><i class="catDot '+cMeta.cls+'"></i>'+cMeta.label+'</span>'+(r.isGlobal&&r.category!=='global'?'<span class="typeBadge globalBadge">해외</span>':'')+(r.attendance==='onsite'?'<span class="modeBadge onsite">현장</span>':r.attendance==='remote'?'<span class="modeBadge remote">원격</span>':r.attendance==='hybrid'?'<span class="modeBadge hybrid">병행</span>':'')+'</span>';
 const deadline=r.provisional?'목록 일정':'마감';
 const label=r.name+' · '+cMeta.label+' · '+r.task+' · '+(r.start?'시작 '+r.start+' '+r.startTime:'시작일 미확인')+' · '+deadline+' '+r.end+' '+r.time;
 return btn('rangePick','<span class="periodName"><span class="periodTopLine"><b>'+esc(r.label)+'</b>'+badges+'</span><small>'+esc(subLine)+(r.drift?' · 변동':'')+'</small></span><span class="periodRail"><span class="panLayer">'+connSvg+cascade+span+annDot+'</span></span><span class="periodLeft">'+esc(markerLabel(r))+'</span>',String(i),'periodRow catCard '+color,'data-gid="'+esc(r.gid||'')+'" aria-label="'+esc(label)+'" aria-pressed="'+active+'" title="'+esc(label)+'"')
}
function paintInspector(){
 const p=periodView,r=p.rows.find(x=>x.key===p.selected);
 if(!r){$('#periodInfo').innerHTML='';return}
 const stamp=(d,t)=>validDate(d)?d.slice(0,4)+'. '+shortDay(d)+(hasClock(t)?' · '+t:''):'공고에서 확인';
 const pair=(k,v)=>'<div><dt>'+k+'</dt><dd>'+esc(v)+'</dd></div>';
 const line=r.start?'<span>'+durationLabel(r.start,r.end,r.startTime,r.time)+'</span>':'<span>시작일 미확인</span>';
 const note=r.listing?.stale?'저장된 목록입니다. 최신 공고를 확인하세요.':r.provisional?(r.isGlobal?'해외 일정입니다. 한국 시간 및 현지 시차를 확인하세요.':'목록 기준입니다. 마감 시각은 원문을 확인하세요.'):'';
 const totalSeg=r.start?Math.max(1,distanceDays(r.start,r.end)+1):1;
 const elapSeg=r.start?Math.max(0,Math.min(totalSeg,distanceDays(r.start,today())+1)):0;
 const trackPctText=r.start?(Math.round(elapSeg*100/totalSeg)+'%'):'산정 불가';
 const driftBox=r.drift?'<div class="periodDrift"><b>공고 마감 변동 감지</b><p>기존 <s>'+esc(r.drift.oldDate)+'</s> → 새 마감 '+esc(r.drift.newDate)+(r.drift.newTime?' '+esc(r.drift.newTime):'')+'</p>'+btn('applyDrift','새 마감 반영',r.link,'quiet')+'</div>':'';
 const checklist='<ul class="periodChecks"><li class="'+(r.start?'on':'')+'">시작·마감 날짜 확보</li><li class="'+(r.link?'on':'')+'">공고 원문 링크 보유</li><li class="'+(r.ann?'on':'')+'">발표 예정일 데이터 있음</li></ul>';
 const flowList=r.phases?.length>1?'<ul class="periodFlow">'+r.phases.map(ph=>'<li class="'+(ph.id===r.key?'cur':'')+(ph.conditional?' cond':'')+'"><span>'+shortDay(ph.date)+'</span><b>'+esc(ph.task)+'</b><em>'+esc(ph.time||ph.kind)+'</em></li>').join('')+'</ul>':'';
 $('#periodInfo').innerHTML='<div class="periodMeta"><b>'+esc(markerLabel(r))+'</b>'+line+'</div><div class="recMetaRow">'+(typeof metaBadgesHtml==='function'?metaBadgesHtml(r):'')+'</div><h2>'+esc(r.name)+'</h2><p>'+esc(r.task)+'</p>'+
  '<div class="periodKpis"><div><span>남은 기간</span><b>'+esc(dd(r.end))+'</b></div><div><span>진행률</span><b>'+esc(trackPctText)+'</b></div><div><span>발표</span><b>'+(r.ann?shortDay(r.ann):'미정')+'</b></div></div>'+
  driftBox+flowList+
  '<dl>'+pair('시작',stamp(r.start,r.startTime))+pair(r.provisional?'목록 종료일':'마감',stamp(r.end,r.time))+(r.ann?pair('발표 예정',stamp(r.ann,'')):'')+'</dl>'+
  checklist+
  (note?'<p class="periodNote">'+esc(note)+'</p>':'')+'<div class="periodActions">'+btn('rangeDetail',r.listing?'공고 보기':'일정 상세','','quiet')+(r.event?btn('rangeGo','마감일로 이동','','primary'):outLink(r.link,'공고 원문'))+'</div>';
 liftIn($('#periodInfo'),3,180)
}
function renderPeriods(move=0){
 const p=periodView,host=$('#timeline');if(!host||host.hidden)return;
 const oldTop=$('#periodRows')?.scrollTop||0;
 const last=addDay(p.first,p.days-1),todayPos=distanceDays(p.first,today());
 p.rows=periodRows();
 if(p.selectedGid){const hit=p.rows.find(r=>r.gid===p.selectedGid);if(hit)p.selected=hit.key;p.selectedGid='';}
 if(!p.rows.some(r=>r.key===p.selected))p.selected=(p.rows.find(r=>r.start&&r.end>=today())||p.rows[0])?.key||'';
 const choose=(a,name,k,on)=>btn(a,name,k,on?'isOn':'','aria-pressed="'+on+'"');
 const points=[];
 for(let i=0;i<p.days;i+=7){
   const day=addDay(p.first,i);
   points.push('<span>'+esc(shortDay(day))+'</span>')
 }
 const todayMark=todayPos>=0&&todayPos<p.days?'<i class="periodNow" style="left:'+(todayPos+.5)/p.days*100+'%"></i>':'';
 const focus=document.activeElement?.dataset;
 const summary=p.first.slice(0,4)+'년 '+md(p.first)+' – '+(last.slice(0,4)===p.first.slice(0,4)?'':last.slice(0,4)+'년 ')+md(last);
 const soonN=p.rows.filter(r=>diff(r.end)>=0&&diff(r.end)<=4).length,driftN=p.rows.filter(r=>r.drift||(r.prevEnd&&r.prevEnd!==r.end)).length;
 const meterSegments=p.rows.length?Array.from({length:Math.min(10,p.rows.length)},(_,idx)=>{
  const cls=idx<driftN?'drift':idx<driftN+soonN?'soon':'ok';
  return '<i class="'+cls+'"></i>';
 }).join(''):'';
 cancelPeriodDrag();
 host.innerHTML='<div class="periodHeader"><div><h1>기간 보기</h1><p>'+esc(summary)+'</p></div><div class="periodMeter"><div class="meterSegs" aria-hidden="true">'+meterSegments+'</div><span>'+(driftN?'변동 '+driftN+'건 · ':soonN?'임박 '+soonN+'건 · ':'')+(p.rows.length+'개')+'</span></div><div class="periodGroup">'+choose('rangeSource','내 일정','mine',!p.public)+choose('rangeSource','모집 공고','public',p.public)+'</div></div>'+
 '<div class="periodControls"><div class="periodMove">'+iconBtn('rangeMove','left','이전 기간','-1')+btn('rangeToday','오늘')+iconBtn('rangeMove','right','다음 기간','1')+'</div><div class="periodScale">'+[14,28,56].map(n=>choose('rangeScale',(n/7)+'주',String(n),n===p.days)).join('')+'</div></div>'+
 '<div class="periodLayout"><div class="periodChart" style="--week-width:'+700/p.days+'%"><div class="periodAxis"><strong>'+p.rows.length+'개 일정</strong><div class="axisClip"><div class="panLayer">'+points.join('')+todayMark+'</div></div><span>남은 날</span></div>'+
 '<div id="periodRows" tabindex="0" aria-label="기간별 일정. 좌우 방향키로 기간 이동">'+
 (p.rows.length?p.rows.map(lane).join(''):'<div class="periodEmpty"><strong>이 기간에는 표시할 일정이 없어요.</strong>'+btn('rangeToday','오늘로 돌아가기','','quiet')+'</div>')+
 '</div><div class="periodKey"><span>시작 – 마감</span><span>종료일만 확인</span><span>오늘</span><span class="keyCond">단계 연결선 (점선 조건부)</span></div></div><aside id="periodInfo" aria-live="polite"></aside></div>';
 const chart=host.querySelector('.periodChart');
 if(todayMark){
   chart.style.setProperty('--today-x',(todayPos+.5)*100/p.days+'%');
   chart.style.setProperty('--today-visible','""')
 }
 if(!move)$('#periodRows').scrollTop=oldTop;
 if(move&&!motionMedia.matches)play($('#periodRows'),[{opacity:.6,transform:'translateX('+(move*9)+'px)'},{opacity:1,transform:'none'}],160);
 if(focus?.a?.startsWith('range')&&focus.a!=='rangePick')Array.from(host.querySelectorAll('[data-a]')).find(n=>n.dataset.a===focus.a&&n.dataset.key===focus.key)?.focus({preventScroll:true});
 paintInspector()
}
function shiftPeriod(days){
 const p=periodView,d=addDay(p.first,days);
 if(validDate(d)&&validDate(addDay(d,p.days-1))){p.first=d;renderPeriods(Math.sign(days))}
}
$('#timeline').addEventListener('click',ev=>{
 const b=ev.target.closest('[data-a]');if(!b)return;
 const a=b.dataset.a,k=b.dataset.key,p=periodView,r=p.rows.find(v=>v.key===p.selected);
 if(a==='rangePick'){
   const v=p.rows[+k];if(!v)return;
   p.selected=v.key;
   for(const n of document.querySelectorAll('.periodRow'))n.setAttribute('aria-pressed',String(n===b));
   paintInspector()
 }else if(a==='rangeMove')shiftPeriod(+k*(p.days/2));
 else if(a==='rangeSource'){p.public=k==='public';p.selected='';renderPeriods(1)}
 else if(a==='rangeToday'){p.first=addDay(today(),-3);renderPeriods(1)}
 else if(a==='rangeScale'){p.days=+k;renderPeriods(1)}
 else if(a==='rangeDetail'&&r){if(r.listing)recDetail(r.listing);else detail(r.key)}
 else if(a==='rangeGo'&&r)scheduleJump(r.end,true)
});
$('#timeline').addEventListener('keydown',ev=>{
 if(!['ArrowLeft','ArrowRight'].includes(ev.key)||ev.altKey||ev.ctrlKey)return;
 ev.preventDefault();shiftPeriod(ev.key==='ArrowLeft'?-7:7);$('#periodRows')?.focus({preventScroll:true})
});
let periodDrag=null,_panRaf=0,_panTarget=0,_settleT=0;
function cancelPeriodDrag(){
 periodDrag=null;cancelAnimationFrame(_panRaf);_panRaf=0;clearTimeout(_settleT);_settleT=0;
 const host=$('#timeline');
 if(host){host.classList.remove('isDragging','isSettling');host.style.removeProperty('--pan')}
}
$('#timeline').addEventListener('pointerdown',e=>{
 const rail=e.target.closest('.periodRail');if(!rail||e.button!==0||!e.isPrimary)return;
 clearTimeout(_settleT);cancelAnimationFrame(_panRaf);_panRaf=0;
 $('#timeline').classList.remove('isSettling');
 periodDrag={id:e.pointerId,x:e.clientX,y:e.clientY,width:rail.clientWidth,rail,dx:0}
});
$('#timeline').addEventListener('pointermove',e=>{
 const d=periodDrag;if(!d||d.id!==e.pointerId)return;
 if(!e.buttons){endPeriodDrag(e);return}
 const delta=e.clientX-d.x;
 if(!d.live&&Math.abs(delta)>7&&Math.abs(delta)>Math.abs(e.clientY-d.y)){
   d.live=true;
   $('#timeline').classList.add('isDragging');
   $('#timeline').setPointerCapture(e.pointerId);
 }
 if(d.live){
  const maxPan=Math.max(80,Math.round(d.width*0.75));
  _panTarget=Math.max(-maxPan,Math.min(maxPan,delta));
  d.dx=_panTarget;
  if(!_panRaf){
   _panRaf=requestAnimationFrame(()=>{
    _panRaf=0;
    $('#timeline')?.style.setProperty('--pan',_panTarget.toFixed(1)+'px');
   });
  }
 }
});
function endPeriodDrag(e){
 const d=periodDrag;if(!d||d.id!==e.pointerId)return;
 periodDrag=null;cancelAnimationFrame(_panRaf);_panRaf=0;
 const host=$('#timeline');
 host.classList.remove('isDragging');
 try{if(host.hasPointerCapture(e.pointerId))host.releasePointerCapture(e.pointerId)}catch{}
 const maxPan=Math.max(80,Math.round((d.width||0)*0.75));
 const finalDx=d.live?Math.max(-maxPan,Math.min(maxPan,e.clientX-d.x)):0;
 const moveDays=e.type==='pointerup'&&d.live&&d.width>0?Math.round(-finalDx*periodView.days/d.width):0;
 if(moveDays){
  host.style.removeProperty('--pan');
  shiftPeriod(moveDays);
 }else if(d.live&&!motionMedia.matches){
  host.classList.add('isSettling');
  host.style.setProperty('--pan','0px');
  _settleT=setTimeout(()=>{host.classList.remove('isSettling');host.style.removeProperty('--pan')},115);
 }else{
  host.style.removeProperty('--pan');
 }
}
for(const type of ['pointerup','pointercancel','lostpointercapture'])window.addEventListener(type,endPeriodDrag);
window.addEventListener('blur',cancelPeriodDrag);
