'use strict';
// 대회에는 시작 시각보다 마감 시각이 많아, 블록의 윗변으로 시각을 표시한다.
const scheduleScroll=$('#timeScroll');
const weekKinds=['마감','준비 목표','안내','후속 일정'];
let workdays=false,focusDate='',miniMonth='',boardKey='',lastStart='',viewFilters=false;
const scheduleDays=()=>Array.from({length:7},(_,i)=>addDay(weekStart,i))
 .filter(d=>!workdays||![0,6].includes(dateObj(d).getUTCDay()));
const timeNumber=t=>Number(t.slice(0,2))+Number(t.slice(-2))/60;
const labelDay=d=>['일','월','화','수','목','금','토'][dateObj(d).getUTCDay()];
const timeTitle=e=>esc(e.name+' · '+e.task+' · '+(e.time||'시각 미정'));
const bubble=(k,txt,cl,extra='')=>btn('peek',txt,k,cl,extra);
const monthLabel=m=>m.slice(0,4)+'년 '+Number(m.slice(5,7))+'월';
function setupSchedule(){
 for(const a of document.querySelectorAll('header nav a,.railEnd button')){
   const name=a.textContent.trim();
   a.title=name;a.setAttribute('aria-label',name)
 }
 document.body.classList.add('railCompact');
 $('#syncState').title='수집 상태';$('#syncState').setAttribute('aria-label','수집 상태');
 const quick=btn('quickFind',ic('search',15)+'<span>일정 검색</span><kbd>Ctrl K</kbd>','','quickFind','aria-label="일정 검색"');
 $('.toolsTop').insertAdjacentHTML('afterbegin',quick);
 window.addEventListener('keydown',e=>{
   if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'&&!$('#dialog').open){e.preventDefault();quickFind()}
 });
 window.addEventListener('resize',()=>{if($('#dialog.timePop[open]'))closeDialog()});
 new ResizeObserver(()=>{
   if(page()==='schedule'&&scheduleScroll.clientHeight){resizeHours();revealSelected()}
 }).observe(scheduleScroll);
}
let quickScope='all',quickSel='';
function quickFind(){
 openDialog('일정 검색','<div class="cmdTop"><div class="cmdScopes">'+[['all','전체'],['event','내 일정'],['rec','공고'],['record','지원 기록']].map(([k,v])=>btn('qScope',v,k,quickScope===k?'active':'')).join('')+'</div></div><label class="search">'+ic('search')+'<input id="quickQ" type="search" placeholder="대회명, 할 일, 출처 검색" aria-label="일정 검색" autofocus></label><div class="cmdGrid"><div id="quickHits"></div><div id="quickPreview"></div></div>');
 function renderCmdPreview(item){
  const pv=$('#quickPreview');if(!pv)return;
  if(!item){pv.innerHTML='<p class="hint">항목을 고르면 날짜와 바로 가기가 표시됩니다.</p>';return}
  pv.innerHTML='<small>'+esc(item.sub)+'</small><h4>'+esc(item.title)+'</h4><p>'+esc(item.when)+'</p>'+(item.note?'<p class="hint">'+esc(item.note)+'</p>':'')+'<div class="cmdAct">'+item.actions+'</div>';
 }
 function hits(){
  const q=$('#quickQ').value.trim().toLowerCase();
  const rows=[];
  if(quickScope==='all'||quickScope==='event'){
   for(const e of allEvents()){
    if(!(q||live(e)))continue;
    if([e.name,e.tag,e.task,e.date].join(' ').toLowerCase().includes(q)){
     rows.push({kind:'event',key:e.id,tone:tone(e),title:e.tag+' · '+e.task,sub:e.name,date:e.date,when:fmt(e.date)+(e.time?' · '+e.time:''),note:e.note,actions:btn('locate','시간표로 이동',e.id,'primary')});
    }
   }
  }
  if(quickScope==='all'||quickScope==='rec'){
   for(const r of recommendations({sort:'fit',query:q,filter:'',includeCollected:true}).slice(0,12)){
    rows.push({kind:'rec',key:r.link,tone:'k1',title:r.short||r.title,sub:r.src+' · '+dd(r.date),date:r.date||'9999',when:fmt(r.date)+(r.time?' · '+r.time:''),note:r.basis,actions:btn('qOpenRec','공고 보기',r.link,'primary')});
   }
  }
  if(quickScope==='all'||quickScope==='record'){
   for(const r of journal){
    if([r.title,r.stage,r.outcome,r.lesson].join(' ').toLowerCase().includes(q)){
     rows.push({kind:'record',key:r.id,tone:'k3',title:r.title,sub:r.stage,date:r.deadline||'9999',when:'마감 '+fmt(r.deadline),note:r.lesson||r.outcome,actions:btn('openRecord','기록 열기',r.id,'primary')});
    }
   }
  }
  const sliced=rows.slice(0,24);
  if(!sliced.some(x=>x.key===quickSel))quickSel=sliced[0]?.key||'';
  $('#quickHits').innerHTML=sliced.map(it=>btn(it.kind==='event'?'locate':it.kind==='rec'?'qOpenRec':'openRecord','<i></i><span>'+esc(it.title)+'</span><small>'+esc(it.date&&it.date!=='9999'?md(it.date):it.sub)+'</small>',it.key,'quickHit '+it.tone,'data-qpick="'+esc(it.key)+'"')).join('')||'<p class="hint">일치하는 일정이 없어요.</p>';
  renderCmdPreview(sliced.find(x=>x.key===quickSel)||sliced[0]);
  for(const el of document.querySelectorAll('#quickHits .quickHit')){
   el.addEventListener('mouseenter',()=>{const it=sliced.find(x=>x.key===el.dataset.qpick);if(it){quickSel=it.key;renderCmdPreview(it)}});
  }
 }
 $('#quickQ').oninput=hits;hits();
}
function scheduleJump(d,select=false){
 if(!validDate(d)||d>'2199-12-25')return;
 weekStart=d;focusDate=select?d:'';miniMonth='';
 if(workdays&&[0,6].includes(dateObj(d).getUTCDay())&&select)workdays=false;
 if(page()!=='schedule')location.hash='schedule';else renderSchedule();
}
function scheduleHeading(days,events){
 const a=days[0],b=days.at(-1);
 const nav=(dir,label)=>iconBtn('shiftWeek',dir<0?'left':'right',label,String(dir));
 const actions='<div class="jumpGroup">'+nav(-1,'이전 주')+btn('scheduleToday','오늘')+nav(1,'다음 주')+'</div>';
 const toggle=(key,title,isOn)=>btn('spanMode',title,key,isOn?'on':'','aria-pressed="'+isOn+'"');
 const end=a.slice(0,7)===b.slice(0,7)?Number(b.slice(8))+'일':md(b);
 const range=md(a)+' – '+(a.slice(0,4)===b.slice(0,4)?'':b.slice(0,4)+'년 ')+end;
 const urgent=state.remind!==false&&typeof dueEvents==='function'?dueEvents():[];
 const dueBadge=urgent.length?btn('openDueList','임박 마감 '+urgent.length+'건','','duePill','title="3일 이내 마감 확인"'):'';
 $('#timeActions').innerHTML='<div class="schedTitle"><h1>'+range+'</h1><p>'+a.slice(0,4)+'년 <em>·</em> '+(workdays?'평일':'주간')+' 일정 '+events.length+'개 <em>·</em> 마감 '+events.filter(e=>e.kind==='마감').length+'개 '+dueBadge+'<a class="periodLink" href="#timeline">기간 보기 '+ic('right',11)+'</a></p></div>'+
 '<div class="schedControls">'+actions+'<div class="modeGroup">'+toggle('full','주간',!workdays)+toggle('work','평일',workdays)+'</div>'+
 '<a class="switchVertical" href="#week">'+ic('week',15)+'세로</a>'+btn('sideToggle',ic('sideRight',16),'','sideBtn','title="오른쪽 패널" aria-label="오른쪽 패널" aria-expanded="'+!document.body.classList.contains('asideClosed')+'"')+'</div>';
}
function timeChip(e,cl='',position=''){
 const idx=typeof contestIndex==='function'?contestIndex():null;
 const g=idx?idx.byEvent.get(e.id):null;
 const cMeta=(typeof CAT_META!=='undefined'&&CAT_META[g?.category||inferCategory(e)])||{cls:'cat-contest',css:'--moa-contest'};
 const onsite=typeof inferAttendance==='function'&&inferAttendance(e).mode==='onsite'?' · 현장':'';
 const short=esc(e.tag);
 return bubble(e.id,'<b><i class="catDot '+cMeta.cls+'"></i>'+short+'</b><span>'+esc(e.task+onsite)+'</span>'+(hasClock(e.time)?'<small>'+e.time+'</small>':''),'timeChip catCard '+cMeta.cls+' '+tone(e)+' '+cl+(e.done?' checked':''),'data-gid="'+esc(g?.gid||'')+'" aria-label="'+timeTitle(e)+'" title="'+timeTitle(e)+(g?.stageSeq?esc('\n'+g.stageSeq):'')+'" '+position)
}
function scheduleSpanHtml(days){
 if(typeof contestIndex!=='function')return '';
 const a=days[0],b=days.at(-1),spans=[];
 for(const g of contestIndex().groups.values()){
  if(!g.events.length)continue;
  const s=g.events.find(e=>validDate(e.startDate))?.startDate||g.events[0].date;
  const e=g.events.at(-1).date;
  if(!validDate(s)||!validDate(e)||e<a||s>b)continue;
  let c1=1,c2=days.length+1;
  for(let i=0;i<days.length;i++){if(days[i]<=s)c1=i+1;if(days[i]<=e)c2=i+2}
  if(s<=days[0])c1=1;
  if(e>=days.at(-1))c2=days.length+1;
  if(c2<=c1)c2=Math.min(days.length+1,c1+1);
  const m=CAT_META[g.category]||CAT_META.contest;
  spans.push({g,m,c1,c2,leftClip:s<a,rightClip:e>b});
 }
 if(!spans.length)return '';
 const topSpans=spans.slice(0,4).map(({g,m,c1,c2,leftClip,rightClip})=>{
  const onsite=g.attendance==='onsite'?' 현장':'';
  return '<button type="button" class="spanBar '+m.cls+(leftClip?' extL':'')+(rightClip?' extR':'')+'" style="grid-column:'+c1+' / '+c2+'" data-a="jumpTimelineGid" data-key="'+esc(g.gid)+'" data-gid="'+esc(g.gid)+'" title="'+esc(g.name+' · '+g.stageSeq)+'"><i class="catDot '+m.cls+'"></i><b>'+esc(g.tag)+'</b><span>'+esc((g.stageSeq||g.phases.length+'단계')+onsite)+'</span></button>';
 }).join('');
 return '<div class="contestSpanRow"><div class="spanLabel">대회 흐름</div><div class="spanGrid" style="--cols:'+days.length+'">'+topSpans+'</div></div>';
}
function dayColumn(d,rows){
 const timed=rows.filter(e=>e.date===d&&hasClock(e.time));
 const groups=[];
 for(const e of timed){
   const pos=timeNumber(e.time),last=groups.at(-1);
   if(last&&pos-last.pos<1.42)last.events.push(e);
   else groups.push({pos,events:[e]})
 }
 const blocks=groups.map(({pos,events})=>{
   const place='style="--at:'+pos+'"';
   if(events.length===1)return timeChip(events[0],'timed',place);
   return btn('day','<b>'+esc(events[0].tag)+' 외 '+(events.length-1)+'건</b><span>'+events[0].time+' – '+events.at(-1).time+'</span>',d,'timeChip timed stacked '+tone(events[0]),place+' aria-label="'+esc(fmt(d)+' 인접 일정 '+events.length+'개')+'"');
 }).join('');
 const cursor=d===today()?'<div class="timeNow" style="--at:'+timeNumber(now().slice(11,16))+'"><i></i></div>':'';
 return '<div class="hourDay'+(d===today()?' currentDay':'')+(d===focusDate?' focusDay':'')+'" data-day="'+d+'">'+blocks+cursor+'</div>'
}
function renderSchedule(){
 if(page()!=='schedule')return;
 const days=scheduleDays();
 if(!days.includes(focusDate))focusDate='';
 if(lastStart&&lastStart!==weekStart)miniMonth='';
 const rows=weekRows().filter(e=>days.includes(e.date));
 scheduleHeading(days,rows);
 const relStamp=typeof contestIndex==='function'?(contestIndex()?.stamp||''):'';
 const key=[days,focusDate,rows.map(e=>[e.id,e.date,e.time,e.kind,e.tag,e.task,e.done]),journalVersion,relStamp];
 const stamp=JSON.stringify(key);
 if(stamp!==boardKey||!scheduleScroll.children.length){
  const slideDir=lastStart&&weekStart!==lastStart?(weekStart>lastStart?1:-1):0;
  const oldY=scheduleScroll.scrollTop,oldX=scheduleScroll.scrollLeft;
  const head=days.map(d=>btn('focusDay','<span>'+labelDay(d)+'</span><b>'+Number(d.slice(8))+'</b>',d,'dateCap'+(d===today()?' isNow':'')+(focusDate===d?' marked':''),'aria-label="'+esc(fmt(d))+' 일정" aria-pressed="'+(focusDate===d)+'"')).join('');
  const upper=days.map(d=>{
   const loose=rows.filter(e=>e.date===d&&!hasClock(e.time));
   return '<div class="loose">'+(loose.length>1?btn('day',esc(loose[0].tag)+' +'+(loose.length-1),d,'stackLoose '+tone(loose[0])):loose.length?timeChip(loose[0],'undated'):btn('add',ic('plus',13),d,'looseAdd','aria-label="'+esc(fmt(d))+' 일정 추가"'))+'</div>'
  }).join('');
  const spans=scheduleSpanHtml(days);
  const ticks=Array.from({length:24},(_,i)=>'<span>'+pad(i)+':00</span>').join('');
  scheduleScroll.innerHTML='<div class="timeMatrix" style="--cols:'+days.length+'"><div class="timeHead"><div class="dateCaps"><div class="timeZone">KST</div>'+head+'</div><div class="looseRow"><div class="noTime">시간 미정</div>'+upper+'</div>'+spans+'</div><div class="timeBody"><div class="hours">'+ticks+'</div>'+days.map(d=>dayColumn(d,rows)).join('')+'</div></div>';
  boardKey=stamp;
  resizeHours();
  if(lastStart!==weekStart||slideDir||oldY===0&&!lastStart)revealSelected();
  else{scheduleScroll.scrollTop=oldY;scheduleScroll.scrollLeft=oldX}
  if(slideDir)weekEnter(slideDir);
  lastStart=weekStart;
 }else{
  const tn=scheduleScroll.querySelector('.timeNow');
  if(tn)tn.style.setProperty('--at',timeNumber(now().slice(11,16)));
 }
 renderTimeAside();queueOutsideTimes();
}
let hourPx=44;
function resizeHours(){
 const inner=$('#timeScroll .timeMatrix');if(!inner)return;
 const headH=$('.timeHead')?.offsetHeight||0;
 if(headH)$('#timeFrame')?.style.setProperty('--head-h',headH+'px');
 const h=scheduleScroll.clientHeight-headH;
 const times=Array.from(inner.querySelectorAll('.timed'),el=>Number(el.style.getPropertyValue('--at')));
 const span=times.length>1?Math.max(...times)-Math.min(...times)+3:10;
 hourPx=Math.max(34,Math.min(62,h/Math.max(10,Math.min(15,span))));
 inner.style.setProperty('--hour',hourPx+'px')
}
function revealSelected(){
 const el=focusDate?scheduleScroll.querySelector('[data-day="'+focusDate+'"]'):scheduleScroll;
 const earliest=[...scheduleScroll.querySelectorAll('.timed')].sort((a,b)=>a.offsetTop-b.offsetTop)[0];
 const first=(focusDate&&el?.querySelector('.timed'))||earliest;
 scheduleScroll.scrollTop=first?Math.max(0,first.offsetTop-hourPx*1.32):8*hourPx;
 const target=focusDate?el:first?.closest('.hourDay')||scheduleScroll.querySelector('.undated')?.closest('.loose');
 if(scheduleScroll.scrollWidth>scheduleScroll.clientWidth&&target){
   const left=target.getBoundingClientRect().left-scheduleScroll.getBoundingClientRect().left+scheduleScroll.scrollLeft;
   scheduleScroll.scrollLeft=Math.max(0,left-(scheduleScroll.clientWidth-target.offsetWidth-48)/2)
 }else if(!target)scheduleScroll.scrollLeft=0;
 queueOutsideTimes()
}
let outsideFrame=0;
function queueOutsideTimes(){
 if(outsideFrame||page()!=='schedule')return;
 outsideFrame=requestAnimationFrame(()=>{
  outsideFrame=0;if(page()!=='schedule')return;
  const headEl=$('.timeHead');if(!headEl)return;
  const rect=scheduleScroll.getBoundingClientRect(),start=headEl.getBoundingClientRect().bottom;
  const before=[],after=[];
  for(const el of scheduleScroll.querySelectorAll('.timed')){
   const box=el.getBoundingClientRect();
   if(box.top+10<start)before.push(el);
   else if(box.top+12>rect.bottom)after.push(el)
  }
  for(const [dir,group,sign] of [['earlierBlock',before,-1],['laterBlock',after,1]]){
   const b=$('#timeFrame [data-a="'+dir+'"]');
   b.hidden=!group.length;if(b.hidden){b.onclick=null;continue}
   const near=group.sort((a,b)=>sign*(a.offsetTop-b.offsetTop))[0];
   const t=near.querySelector('small')?.textContent||near.querySelector('span')?.textContent||'';
   const label=(sign<0?'↑ ':'↓ ')+t+' · '+group.length+'건';
   if(b.textContent!==label)b.textContent=label;
   b.setAttribute('aria-label',(sign<0?'위에':'아래에')+' 있는 일정 '+group.length+'건, '+t+'로 이동');
   b.onclick=()=>{near.scrollIntoView({behavior:motionMedia.matches?'instant':'smooth',block:'center',inline:'nearest'});near.focus({preventScroll:true})}
  }
 })
}
scheduleScroll.addEventListener('scroll',queueOutsideTimes,{passive:true});
function miniTime(){
 const m=miniMonth||weekStart.slice(0,7),first=m+'-01',firstWeek=addDay(first,-((dateObj(first).getUTCDay()+6)%7));
 const events=weekRows(),days=scheduleDays();
 const size=addDay(firstWeek,35).startsWith(m)?42:35;
 const cells=Array.from({length:size},(_,n)=>{
  const d=addDay(firstWeek,n),inWeek=days.includes(d),dots=[...new Set(events.filter(e=>e.date===d).map(tone))].slice(0,3);
  return btn('miniDate','<b>'+Number(d.slice(8))+'</b><em>'+dots.map(t=>'<i class="'+t+'"></i>').join('')+'</em>',d,(d.startsWith(m)?'':'other ')+(d===today()?'nowDay ':'')+(inWeek?'inRange ':'')+(focusDate===d?'focused':''),'aria-label="'+fmt(d)+' 시간표"')
 }).join('');
 return '<div class="miniBar"><b>'+monthLabel(m)+'</b><div>'+iconBtn('turnMini','left','이전 달','-1')+iconBtn('turnMini','right','다음 달','1')+'</div></div><div class="miniGrid">'+[...'월화수목금토일'].map(k=>'<span>'+k+'</span>').join('')+cells+'</div>';
}
function renderTimeAside(){
 const days=scheduleDays(),daySet=new Set(days),all=allEvents().filter(e=>daySet.has(e.date)&&(state.showDone||!e.done)).sort(byDate);
 const rows=all.filter(e=>!weekMask.has(e.kind)&&(!focusDate||focusDate===e.date));
 const todayPip=(!focusDate||focusDate===today())?'<span class="asideToday">오늘</span>':'';
 const heading=focusDate?fmt(focusDate)+' 일정':'주간 일정';
 const timed=rows.filter(e=>hasClock(e.time));
 const trackSpans=timed.map(e=>{
  const at=timeNumber(e.time);
  return '<i class="'+tone(e)+'" style="left:'+(at/24*100)+'%;width:max(5px,calc(1.2/24*100%))" title="'+timeTitle(e)+'"></i>';
 }).join('');
 const track=trackSpans?trackSpans+'<div class="segAxis"><span>00</span><span>6a</span><span>12p</span><span>6p</span><span>24</span></div>':'<span class="segEmpty">시각 지정 일정 없음</span>';
 const listParts=[];
 let prevMin=null;
 const idx=typeof contestIndex==='function'?contestIndex():null;
 for(const e of rows){
  if(focusDate&&hasClock(e.time)){
   const curMin=Number(e.time.slice(0,2))*60+Number(e.time.slice(3,5));
   if(prevMin!==null&&curMin-prevMin>=90){
    const gap=curMin-prevMin,gh=Math.floor(gap/60),gm=gap%60;
    listParts.push('<div class="agendaGap"><span>여유 '+(gh?gh+'시간 ':'')+(gm?gm+'분':'')+'</span></div>');
   }
   prevMin=curMin;
  }
  const g=idx?idx.byEvent.get(e.id):null,cMeta=CAT_META[g?.category||inferCategory(e)]||CAT_META.contest;
  listParts.push(bubble(e.id,'<span class="dayAside">'+(focusDate?esc(e.time||'미정'):Number(e.date.slice(5,7))+'.'+e.date.slice(8))+'</span><i></i><span><b><i class="catDot '+cMeta.cls+'"></i>'+esc(e.tag)+'</b><small>'+esc(e.task)+(hasClock(e.time)&&!focusDate?' · '+e.time:'')+'</small></span>','agendaRow '+tone(e)+(e.done?' checked':''),'data-gid="'+esc(g?.gid||'')+'" title="'+timeTitle(e)+'"'));
 }
 const list=listParts.join('');
 const toggles=weekKinds.map((k,i)=>btn('mask','<i></i>'+k+'<small>'+all.filter(e=>e.kind===kinds[i]).length+'</small><span></span>',kinds[i],'kindSwitch k'+i,'role="switch" aria-checked="'+!weekMask.has(kinds[i])+'"')).join('');
 const urgent=state.remind!==false&&dueDismissedDay!==today()&&typeof dueEvents==='function'?dueEvents():[];
 const dueCard=urgent.length?'<div class="dueStrip" role="region" aria-label="3일 이내 마감 알림"><div class="dueStripHead"><b>3일 내 마감 '+urgent.length+'건</b>'+btn('dismissDue','×','','dueClose','aria-label="오늘 알림 숨기기"')+'</div><div class="dueStripRows">'+urgent.slice(0,3).map(e=>btn('locate','<b>'+esc(dd(e.date))+'</b><span>'+esc(e.tag)+'</span>',e.id,'dueChip')).join('')+'</div></div>':'';
 $('#timeAside').innerHTML='<div class="asideMini">'+miniTime()+'</div><div class="asideStat"><span>'+rows.length+'건 · 마감 '+rows.filter(e=>e.kind==='마감').length+'건</span>'+todayPip+'</div>'+dueCard+'<div class="agendaModes">'+btn('sideTab',heading,'tasks',viewFilters?'':'active')+btn('sideTab','일정 구분','types',viewFilters?'active':'')+'</div>'+
 (viewFilters?'<div class="kindSwitches">'+toggles+'</div>':'<div class="segmentTrack">'+track+'</div><div class="agendaRows">'+(list||'<p>표시할 일정이 없어요.</p>')+'</div>')+
 (focusDate?btn('clearFocus','주간 일정 모두 보기','','agendaBack'):'')+btn('add',ic('plus',14)+(focusDate?md(focusDate)+' 일정 추가':'일정 추가'),focusDate||weekStart,'agendaAdd');
}
function peekSchedule(id,b){
 const e=entry(id);if(!e)return;
 const box=b.getBoundingClientRect(),dialog=$('#dialog');
 const origTone=tone(e);
 b.classList.add('picked');
 dialog.addEventListener('close',()=>{b.classList.remove('picked','k0','k1','k2','k3');b.classList.add(origTone)},{once:true});
 const meta='<div class="peekWhen">'+ic('hours',15)+fmt(e.date)+' · '+esc(e.time?e.time+' 한국 시간':'시간 미정')+'</div>';
 const edit=e.recordId?'recordFor':'edit';
 const kindPills=e.recordId?'':'<div class="peekKinds" role="group" aria-label="구분 빠르게 바꾸기">'+kinds.map((k,i)=>'<button type="button" class="k'+i+(e.kind===k?' isOn':'')+'" data-a="peekKind" data-key="'+esc(id+'|'+k)+'" data-tone="k'+i+'"><i></i>'+esc(k)+'</button>').join('')+'</div>';
 openDialog(e.tag,'<div class="peekInfo '+origTone+'"><h3><i></i>'+esc(e.task)+'</h3>'+meta+kindPills+periodCaption(e)+deadlineLabel(e)+(e.name!==e.tag?'<p>'+esc(e.name)+'</p>':'')+(e.note?'<p class="peekNote">'+esc(e.note)+'</p>':'')+'<div class="peekLinks">'+outLink(e.link)+btn('recordFor','지원 기록',id)+'</div>'+
 '<div class="peekBottom">'+btn(edit,ic('pen',14)+'수정',id)+btn('done',ic('check',14)+(e.done?'취소':'완료'),id)+(e.recordId?'':btn('remove','삭제',id))+btn('applyEvent','신청하기',id,'primary')+'</div></div>');
 dialog.classList.add('timePop');
 if(!e.recordId){
  for(const pill of dialog.querySelectorAll('.peekKinds button')){
   pill.addEventListener('mouseenter',()=>{b.classList.remove('k0','k1','k2','k3');b.classList.add(pill.dataset.tone)});
   pill.addEventListener('mouseleave',()=>{b.classList.remove('k0','k1','k2','k3');b.classList.add(origTone)});
  }
 }
 const space=12,w=dialog.offsetWidth,h=dialog.offsetHeight;
 const maxRight=($('#timeAside')?.offsetParent?$('#timeAside').getBoundingClientRect().left-space:innerWidth-space);
 const x=box.right+w+space<=maxRight?box.right+space:Math.max(space,box.left-w-space);
 dialog.style.transformOrigin=(x>box.left?'left':'right')+' 32px';
 dialog.addEventListener('close',()=>{dialog.style.transformOrigin=''},{once:true});
 dialog.style.setProperty('--pop-x',Math.max(space,Math.min(innerWidth-w-space,x))+'px');
 dialog.style.setProperty('--pop-y',Math.max(space,Math.min(innerHeight-h-space,box.top-8))+'px')
}
function chooseDate(d){
 if(!scheduleDays().includes(d))scheduleJump(d,true);
 else{focusDate=focusDate===d?'':d;viewFilters=false;renderSchedule();revealSelected()}
 if(focusDate&&(innerWidth<=975||document.body.classList.contains('asideClosed')))dayView(d);
}
document.addEventListener('click',e=>{
 const b=e.target.closest('[data-a]');if(!b)return;
 const key=b.dataset.key;
 switch(b.dataset.a){
 case 'rail':document.body.classList.toggle('railCompact');break;
 case 'quickFind':quickFind();break;
 case 'qScope':quickScope=key;quickFind();break;
 case 'qOpenRec':{const r=recommendations({filter:'',query:'',sort:'fit',includeCollected:true}).find(x=>x.link===key);if(r){closeDialog();recDetail(r)}break}
 case 'peekKind':{const [id,newKind]=key.split('|');if(id&&kinds.includes(newKind))updateOne(id,ev=>{if(ev)ev.kind=newKind});break}
 case 'locate':{const found=entry(key);if(found){closeDialog();scheduleJump(found.date,true)}break}
 case 'scheduleToday':scheduleJump(today());revealSelected();break;
 case 'shiftWeek':scheduleJump(addDay(weekStart,Number(key)*7));break;
 case 'spanMode':{const prev=$('.modeGroup .on')?.getBoundingClientRect();workdays=key==='work';lastStart='';renderSchedule();moveIndicator(prev,'.modeGroup .on');liftIn($('.timeBody'),3,180);break}
 case 'sideToggle':document.body.classList.toggle('asideClosed');scheduleHeading(scheduleDays(),weekRows().filter(r=>scheduleDays().includes(r.date)));break;
 case 'sideTab':{const prev=$('.agendaModes .active')?.getBoundingClientRect();viewFilters=key==='types';renderTimeAside();moveIndicator(prev,'.agendaModes .active');liftIn($('.agendaRows')||$('.kindSwitches'),4,190);break}
 case 'miniDate':case 'focusDay':chooseDate(key);break;
 case 'clearFocus':focusDate='';renderSchedule();break;
 case 'turnMini':{const m=miniMonth||weekStart.slice(0,7);const d=dateObj(m+'-01');d.setUTCMonth(d.getUTCMonth()+Number(key));miniMonth=iso(d).slice(0,7);renderTimeAside();break}
 case 'peek':peekSchedule(key,b);break;
 }
});
scheduleScroll.addEventListener('keydown',ev=>{
 if(ev.key==='PageUp'||ev.key==='PageDown'){ev.preventDefault();scheduleJump(addDay(weekStart,ev.key==='PageUp'?-7:7))}
 if(ev.key==='Home'){ev.preventDefault();scheduleJump(today());revealSelected()}
});
let timeDrag=null;
scheduleScroll.addEventListener('pointerdown',e=>{
 timeDrag=null;
 if(e.pointerType==='touch'||e.button!==0||!e.target.matches('.hourDay'))return;
 timeDrag={id:e.pointerId,x:e.clientX,y:e.clientY,top:scheduleScroll.scrollTop,left:scheduleScroll.scrollLeft,day:e.target.dataset.day,moved:false};
});
scheduleScroll.addEventListener('pointermove',e=>{
 const d=timeDrag;if(!d||e.pointerId!==d.id||!e.buttons)return;
 const dx=e.clientX-d.x,dy=e.clientY-d.y;
 if(!d.moved&&Math.hypot(dx,dy)<6)return;
 if(!d.moved){scheduleScroll.setPointerCapture(e.pointerId);d.moved=true}
 scheduleScroll.scrollTop=d.top-dy;scheduleScroll.scrollLeft=d.left-dx;
});
window.addEventListener('pointerup',e=>{
 const d=timeDrag;if(!d||e.pointerId!==d.id)return;timeDrag=null;
 if(d.moved||!e.target.matches('.hourDay')||Math.hypot(e.clientX-d.x,e.clientY-d.y)>6)return;
 const n=Math.floor(Math.max(0,Math.min(47,(e.clientY-e.target.getBoundingClientRect().top)*2/hourPx)));
 editor({date:d.day,time:pad(Math.floor(n/2))+':'+(n%2?'30':'00'),kind:'준비',task:'준비 일정'})
});
window.addEventListener('pointercancel',()=>{timeDrag=null});
