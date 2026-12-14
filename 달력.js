'use strict';
const $=s=>document.querySelector(s);
if((navigator.hardwareConcurrency||4)>4&&!matchMedia('(prefers-reduced-transparency: reduce)').matches)document.documentElement.classList.add('enhanced');
try{if(localStorage.getItem('moa.theme')==='light')document.documentElement.dataset.theme='light'}catch{}
const icons={
 period:"M3 5h10v3H3zM8 11h12v3H8zM13 17h8v3h-8z",
 clockGrid:"M5 5h14q2 0 2 2v12c0 1-1 2-2 2H5q-2 0-2-2V7q0-2 2-2zM7 3v4m10-4v4M4 10h16M9 10v10m6-10v10",
 sideRight:"M4 4h16v16H4zM15 4v16", hours:"M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0ZM12 7v5l3 2",
 week:"M4 4h16v16H4zM4 9h16M4 14h16M9 4v16",month:"M5 5h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V7q0-2 2-2M7 3v4m10-4v4M4 10h16M8 14h.1M12 14h.1M16 14h.1M8 17h.1M12 17h.1",list:"M8 6h13M8 12h13M8 18h13M3 6h.4M3 12h.4M3 18h.4",up:"m6 15 6-6 6 6",down:"m6 9 6 6 6-6",drag:"M8 9l4-4 4 4m-8 6 4 4 4-4",pane:"M4 4h16v16H4zM9 4v16",archive:"M3 4h18v5H3zM5 9v11h14V9M10 13h4",compass:"M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0Zm-5-4-2.7 5.3L8 16l2.7-5.3Z",copy:"M8 8h12v13H8zM4 16V3h12",
 plus:"M5 12h14M12 5v14", redo:"M20 10a8 8 0 1 0-2 8M20 4v6h-6", search:"M16 16l5 5M18 10.5A7.5 7.5 0 1 1 3 10.5a7.5 7.5 0 0 1 15 0",
 left:"m14 6-6 6 6 6",right:"m10 6 6 6-6 6",close:"m6 6 12 12M18 6 6 18",
 arrow:"M5 12h14m-6-6 6 6-6 6",external:"M10 6H5a1 1 0 0 0-1 1v12a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-5M13 4h7v7M20 4 9 15",
 tune:"M3 7h4m4 0h10M3 17h10m4 0h4M11 7a2 2 0 1 0-4 0 2 2 0 0 0 4 0M17 17a2 2 0 1 0-4 0 2 2 0 0 0 4 0",
 check:"m4 12 5 5L20 6",calendar:"M7 3v4m10-4v4M4 10h16M5 5h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V7q0-2 2-2M12 13v5m-2.5-2.5h5",
 download:"M12 3v12m-5-5 5 5 5-5M4 16v4h16v-4",
 radio:"M9 9a4 4 0 0 0 0 6m6-6a4 4 0 0 1 0 6M6 5a9 9 0 0 0 0 14m12-14a9 9 0 0 1 0 14M12 11v2",
 spark:"M10 3q0 8 8 9-8 1-8 9-1-8-8-9 7-1 8-9ZM19 2v6m-3-3h6",box:"m3 7 9-5 9 5v10l-9 5-9-5Zm0 0 9 5 9-5m-9 5v10",
 chart:"M4 20V10m8 10V4m8 16v-7",pen:"m4 16 12-12 4 4-12 12-5 1Zm10-10 4 4",
 code:"m8 7-5 5 5 5m8-10 5 5-5 5M14 4l-4 16",clip:"M5 4h14v16H5zM8 9h8M8 13h5",back:"m9 5-6 6 6 6M3 11h12a6 6 0 0 1 6 6v2"
};
const ic=(k,w=18)=>'<svg width="'+w+'" height="'+w+'" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="'+icons[k]+'"/></svg>';
document.querySelectorAll('[data-ico]').forEach(el=>el.insertAdjacentHTML('afterbegin',ic(el.dataset.ico)));
if(document.documentElement.dataset.theme==='light'){const t=$('#themeBtn');if(t)t.innerHTML=ic('spark')+'다크 유리';}
const esc=s=>String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const _safeHostCache=new Map();
function safeHost(s){
 if(typeof s!=='string'||!s||s.length>=1000||!s.startsWith('https://'))return '';
 const c=_safeHostCache.get(s);if(c!==undefined)return c;
 let h='';
 try{const u=new URL(s);if(u.protocol==='https:'&&!u.username&&!u.password)h=u.hostname;}catch{}
 if(_safeHostCache.size>=4096)_safeHostCache.clear();
 _safeHostCache.set(s,h);
 return h;
}
function safe(s){return !!safeHost(s)}
const pad=v=>String(v).padStart(2,'0'), iso=d=>d.toISOString().slice(0,10);
const now=()=>new Date(Date.now()+32400000).toISOString(),today=()=>now().slice(0,10);
const dateObj=d=>new Date(d+'T00:00:00Z'),addDay=(d,n)=>iso(new Date(+dateObj(d)+n*864e5));
const diff=d=>d?Math.round((dateObj(d)-dateObj(today()))/864e5):9999;
const wk='일월화수목금토',md=d=>d?Number(d.slice(5,7))+'월 '+Number(d.slice(8))+'일':'일정 미확인';
const fmt=d=>d?md(d)+' ('+wk[dateObj(d).getUTCDay()]+')':'공고 확인 필요';
const isPast=d=>!!d.date&&(d.date<today()||d.date===today()&&d.time&&d.time<now().slice(11,16));
const dd=d=>!d?'확인 필요':diff(d)===0?'오늘':diff(d)<0?'지남':'D-'+diff(d);
const byDate=(a,b)=>(a.date||'9999').localeCompare(b.date||'9999')||(a.time||'24').localeCompare(b.time||'24')||a.id.localeCompare(b.id);
const kinds=['마감','준비','안내','후속'];
const terms={
 'AI·에이전트':/agent|에이전트|llm|생성형|인공지능|머신러닝|딥러닝|(?:^|[^a-z])ai(?:[^a-z]|$)|machine learning/i,
 '개발·해커톤':/sw개발|hack|developer|software|game|해커톤|개발|게임|소프트웨어|코딩|웹서비스|앱 |vibe|code|build/i,
 '데이터':/데이터|분석|data|예측|통계|analytics/i,
 '기획·경영':/기획|정책|지원\s*사업|지원금|공공|창업|금융|혁신|마케팅|경영|아이디어|스타트업|productivity|fintech|business|enterprise/i,
 '하드웨어':/반도체|하드웨어|robot|로봇|피지컬|임베디드|hardware|iot|qnx|npu|deepx/i,
 '디자인·콘텐츠':/디자인|콘텐츠|미디어|영상|ui\/ux|디지털아트|design|숏폼|아트|크리에이티브/i
};
const blocked=/kaggle|캐글|langchain|랭체인|bdai|superb\s*ai|human.in.the.loop|데이답|국가시범도시|전북\s*청년\s*ai|금융\s*ai\s*challenge|서울\s*야간경제|DB\s*보험금융|사랑의열매|AI\s*기본사회|국부펀드\s*KIC|saaskr|항만\s*문제해결|제주\s*ai.*빅데이터|하나증권|전세사기\s*zero|슈만\s*챌린지|비\s*마이\s*에이전트|대회서비스개선|KPR\s*대학생|접수\s*마감|조기\s*종료|중고등학생\s*전용|SSU\s*데이터톤\s*2026|BAGELJAM.*서울대|교정의\s*신|공모전\s*준비\s*중이라면|공모전\s*광고|FLIP\s*48.*충주|서울대학교\s*재학생|예원예술대\s*인권|해양안전\s*마일리지앱|공모전\s*일정\s*알림|AI교정서비스/i;
const feeds={hackable:'해커블 · AI 해커톤',hackableContest:'해커블 · AI 공모전',contestkoreaIT:'콘테스트코리아 · IT·학술',contestkoreaIdea:'콘테스트코리아 · 창업',devevent:'Dev-Event · 대회',aifactory:'AI팩토리',daker:'데이커 · 데이콘',wevity:'위비티 · SW·게임',wevityTech:'위비티 · 공학·논문',devpost:'Devpost · 글로벌',devpost2:'Devpost · 글로벌 2쪽',devfolio:'Devfolio · 글로벌',evalai:'EvalAI · 학술',hackclub:'Hack Club · 학생',linkareer:'링커리어 · 공모전',campuspick:'캠퍼스픽 · 대학생',thinkgood:'씽굿 · 공모전',allcon:'올콘 · 공모전'};
const GLOBAL_SOURCES=new Set(['devpost','devpost2','devfolio','evalai','hackclub']);
const CAT_META={
 contest:{label:'공모전',cls:'cat-contest',css:'--moa-contest'},
 hackathon:{label:'해커톤',cls:'cat-hackathon',css:'--moa-hackathon'},
 submission:{label:'작품 제출',cls:'cat-submission',css:'--moa-submission'},
 paper:{label:'논문·학술',cls:'cat-paper',css:'--moa-paper'},
 global:{label:'해외',cls:'cat-global',css:'--moa-global'}
};
const DEFAULT_PROFILE={role:'any',region:'any',team:'any',hideMismatch:false};
const base={version:1,events:INITIAL,hidden:[],interests:Object.keys(terms).slice(0,5),except:'',showDone:false,profile:{...DEFAULT_PROFILE},remind:true};
const userProfile=()=>({...DEFAULT_PROFILE,...(state.profile||{})});
let dueDismissedDay='';
function dueEvents(){
 return allEvents().filter(e=>live(e)&&e.kind==='마감'&&diff(e.date)>=0&&diff(e.date)<=3).sort(byDate);
}
function profileWarnings(item,prof=userProfile()){
 if(!item)return [];
 const text=[item.title,item.name,item.info,item.eligibility,item.place,item.note,item._det?.eligibility].filter(Boolean).join(' ');
 const w=[];
 if(prof.role==='student'){
  const onlyPro=/(?:직장인|재직자|기창업자|중소기업|소상공인|사업자\s*등록|고등학생|초등학생|중고생)\s*(?:전용|대상|한정)/.test(text)&&!/(?:대학생|대학\(원\)생|누구나|제한\s*없음|제한없음)/.test(text);
  const youthOnly=/(?:청소년|고등학생|중학생|초등학생)/.test(text)&&!/(?:대학생|대학\(원\)생|일반인|누구나|제한\s*없음|제한없음)/.test(text);
  if(onlyPro||youthOnly)w.push('대학생 비대상 가능');
 }else if(prof.role==='general'){
  const eligText=String(item.eligibility||'');
  const openGeneral=/(?:일반인|직장인|누구나|제한\s*없음|제한없음|(?:^|[\s·,/])일반(?:$|[\s·,/]))/.test(eligText);
  const openText=/(?:일반인|직장인|누구나|제한\s*없음|제한없음|(?:^|[\s·,/])일반(?:$|[\s·,/]))/.test(text);
  const studentElig=/대학생|대학원생|대학\(원\)생|재학생|학생|청소년|중학생|고등학생/.test(eligText)&&!openGeneral;
  const studentTitle=/(?:대학생|대학\(원\)생|재학생|초·중·고|청소년|고등학생|중학생)\s*(?:전용|대상|한정|공모전|해커톤|경진대회)|high\s*school\s*only|students?\s*only/i.test(text);
  const cpOnly=(item.sourceKey==='campuspick')&&!openText;
  if((studentElig||studentTitle||cpOnly)&&!openText)w.push('학생·청년 대상');
 }
 if(prof.region==='wide'){
  const strictLocal=/(?:서울시?|부산시?|대구시?|인천시?|광주시?|대전시?|울산시?|세종시?|경기도?|강원도?|충북|충남|전북|전남|경북|경남|제주|창원|춘천|천안|수원|성남)\s*(?:거주|소재|시민|도민|재학생|학생|지역)|거주자?\s*(?:만|한정|전용)|소재\s*대학|도민\s*(?:대상|전용)|시민\s*(?:대상|전용)|교내\s*(?:전용|한정)|재학생\s*한정/.test(text);
  const mentionLocal=/(?:서울시?|부산시?|대구시?|인천시?|광주시?|대전시?|울산시?|세종시?|경기도?|강원도?|충북|충남|전북|전남|경북|경남|제주|창원|춘천|천안|수원|성남|도민|시민|거주|소재\s*대학|교내)/.test(text);
  const wideOk=item.isGlobal||/(?:전국민|전국\s*누구나|전국\s*대학생|제한\s*없음|제한없음)/.test(text);
  const onlineOk=/(?:원격|온라인|online)/i.test(text);
  if(strictLocal&&!wideOk)w.push('지역·교내 제한');
  else if(mentionLocal&&!wideOk&&!onlineOk)w.push('지역·교내 제한');
 }
 if(prof.team==='solo'){
  const needTeam=/\b[2-9]\s*[~–-]\s*\d+\s*명|팀\s*(?:필수|단위|으로만)|team\s*required/i.test(text)&&!/(?:개인\s*(?:또는|및|가능)|1인|단독|solo)/i.test(text);
  if(needTeam)w.push('팀 참가 필수');
 }
 return w;
}
const storageKey='moa.contest.v1',feedKey='moa.feeds.v1';
const validDate=s=>/^(19|20|21)\d\d-\d\d-\d\d$/.test(s)&&!isNaN(dateObj(s))&&iso(dateObj(s))===s;
const validTime=s=>s===''||/^([01]\d|2[0-3]):[0-5]\d$/.test(s);
const hasClock=s=>typeof s==='string'&&s!==''&&validTime(s);
const isGlobalItem=item=>!item?false:!!(item.global||item.isGlobal||GLOBAL_SOURCES.has(item.sourceKey||item.autoSource||'')||/(devpost\.com|devfolio\.co|eval\.ai|hackclub\.com)/.test(item.link||item.url||'')||/글로벌|해외|global|worldwide/i.test(item.title||item.name||''));
function inferCategory(item){
 if(!item)return 'contest';
 if(item.category&&CAT_META[item.category])return item.category;
 const t=(item.title||item.name||'').toLowerCase(),sk=item.sourceKey||item.autoSource||'';
 if(sk==='evalai'||/논문|학술|연구계획서|심포지엄|콜로키움|paper|cvpr|iccv|neurips|icml/.test(t))return 'paper';
 if(['daker','devfolio','hackclub','devpost','devpost2'].includes(sk)||/해커톤|hackathon|데이터톤|datathon|아이디어톤|ideathon|게임잼|game\s*jam|buildathon/.test(t))return 'hackathon';
 if(/영상|숏폼|필름|포스터|디자인|릴스|노래|시제품|작품\s*제출|기획서\s*제출|제안서\s*제출|실무\s*과제/.test(t))return 'submission';
 if(isGlobalItem(item))return 'global';
 return 'contest';
}
function inferAttendance(item){
 if(!item)return {mode:'unknown',place:''};
 const place=String(item.place||'');
 if(item.attendance&&['remote','onsite','hybrid'].includes(item.attendance))return {mode:item.attendance,place};
 const text=[item.title,item.name,item.task,item.info,item.note,item.link].filter(Boolean).join(' ').toLowerCase();
 const hasOn=/온라인|원격|디스코드|online|virtual|eval\.ai|aifactory\.space|daker\.ai/.test(text);
 const hasOff=/오프라인|현장|장소를\s*안내|실물\s*시연|in-person|offline/.test(text);
 if(hasOn&&hasOff)return {mode:'hybrid',place};
 if(hasOff)return {mode:'onsite',place};
 if(hasOn)return {mode:'remote',place};
 return {mode:'unknown',place};
}
function modeBadgeHtml(att){
 if(!att||att.mode==='unknown')return '';
 if(att.mode==='onsite')return '<span class="modeBadge onsite">'+(att.place?'오프라인 · '+esc(att.place):'오프라인 · 현장')+'</span>';
 if(att.mode==='hybrid')return '<span class="modeBadge hybrid">'+(att.place?'온·오프라인 ('+esc(att.place)+')':'온·오프라인')+'</span>';
 return '<span class="modeBadge remote">원격 가능</span>';
}
function metaBadgesHtml(item,{showGlobal=true,showElig=true}={}){
 const cat=inferCategory(item),meta=CAT_META[cat]||CAT_META.contest,att=inferAttendance(item);
 const gTag=showGlobal&&isGlobalItem(item)&&cat!=='global'?'<span class="typeBadge globalBadge">해외</span>':'';
 const eTag=showElig&&item.eligibility?'<span class="eligBadge">'+esc(item.eligibility)+'</span>':'';
 const warns=(item.profileWarn?.length?item.profileWarn:profileWarnings(item));
 const wTag=warns.length?'<span class="eligWarnBadge">⚠ '+esc(warns[0])+'</span>':'';
 return '<span class="typeBadge '+meta.cls+'"><i class="catDot '+meta.cls+'"></i>'+meta.label+'</span>'+gTag+modeBadgeHtml(att)+eTag+wTag;
}
function validState(a){
 if(a?.version!==1||(a.trackedDone!==undefined&&(!Array.isArray(a.trackedDone)||!a.trackedDone.every(k=>typeof k==='string')))||(a.remind!==undefined&&typeof a.remind!=='boolean')||(a.profile!==undefined&&(!a.profile||typeof a.profile!=='object'||!['any','student','general'].includes(a.profile.role)||!['any','wide'].includes(a.profile.region)||!['any','solo'].includes(a.profile.team)||typeof a.profile.hideMismatch!=='boolean'))||!Array.isArray(a.events)||a.events.length>5000||typeof a.showDone!=='boolean'||typeof a.except!=='string'||a.except.length>500||
 !Array.isArray(a.hidden)||!a.hidden.every(s=>typeof s==='string')||!Array.isArray(a.interests)||!a.interests.every(x=>Object.hasOwn(terms,x)))return false;
 const ids=new Set();
 return a.events.every(e=>{
 if(!e||!['name','id','tag','date','time','kind','link','task','note'].every(k=>typeof e[k]==='string'&&e[k].length<=3000)||!e.name.trim()||!e.tag.trim()||!e.task.trim()||!/^[a-z0-9-]{1,50}$/i.test(e.id)||ids.has(e.id)||!validDate(e.date)||!validTime(e.time)||!kinds.includes(e.kind)||e.link&&!safe(e.link))return false;
 if(e.startDate&&(!validDate(e.startDate)||e.startDate>e.date)||e.startTime&&(!e.startDate||!validTime(e.startTime)||e.date===e.startDate&&e.time&&e.startTime>e.time))return false;
 ids.add(e.id);return true});
}
const warn=msg=>{let v=$('#warning');v.hidden=!msg;v.textContent=msg};
let state=structuredClone(base), cache=structuredClone(FIRST),locked=false;
try{
 const data=localStorage.getItem(storageKey);
 if(data){const value=JSON.parse(data);if(!validState(value))throw Error();state=value}
}catch{locked=true;warn('저장된 일정을 읽지 못했습니다. 원본은 그대로 두었습니다. 설정에서 정상 백업을 불러오세요.')}
try{let saved=JSON.parse(localStorage.getItem(feedKey)||'{}');for(const key of Object.keys(feeds))if(Array.isArray(saved[key]?.items))cache[key]=saved[key]}catch{}
let stateRev=0,lastSaved=JSON.stringify(state);
function save(next,restore=false){
 if(!validState(next)){notify('일정 형식을 확인하세요. 현재 기록은 유지했습니다.');return false}
 try{
 if(locked&&!restore)throw Error();
 const former=localStorage.getItem(storageKey);
 if(!restore&&former&&JSON.stringify(JSON.parse(former))!==lastSaved){notify('다른 창에서 수정했습니다. 새로고침 후 다시 시도하세요.');return false}
 if(restore&&former)localStorage.setItem('moa.previous',former);
 const data=JSON.stringify(next);localStorage.setItem(storageKey,data);lastSaved=data;state=next;stateRev++;listingLookup.invalidate();locked=false;warn('');return true;
 }catch{notify('저장하지 못했습니다. 저장 공간과 브라우저 권한을 확인하세요.');return false}
}
function change(f){const next=structuredClone(state);f(next);return save(next)}
let timer;
function notify(s){const e=$('#toast');e.textContent=s;e.hidden=false;if(e.parentElement!==($('#dialog').open?$('#dialog'):document.body))($('#dialog').open?$('#dialog'):document.body).append(e);play(e,[{opacity:0,translate:'0 10px',scale:'.97'},{opacity:1,translate:'0 0',scale:'1'}],240);clearTimeout(timer);timer=setTimeout(()=>e.hidden=true,3300)}
let month=today().slice(0,7),chosen='',kind='',filter='',limit=10,found=[],busy=false,errors={},draft=null,focusBefore;
const page=()=>['schedule','timeline','week','month','list','find','results'].includes(location.hash.slice(1))?location.hash.slice(1):'schedule';
function btn(a,txt,key='',cl='',extra=''){return '<button type="button" class="'+cl+'" data-a="'+a+'" data-key="'+esc(key)+'" '+extra+'>'+txt+'</button>'}
const iconBtn=(a,icon,title,key='')=>btn(a,ic(icon),key,'icon','aria-label="'+esc(title)+'" title="'+esc(title)+'"');
const outLink=(url,title='공고 원문')=>safe(url)?'<a class="outlink" href="'+esc(url)+'" target="_blank" rel="noreferrer noopener">'+title+ic('external',15)+'</a>':'';
function openDialog(title,body){
 const dialog=$('#dialog');
 const replacing=dialog.open;dialog.classList.remove('timePop');
 if(!dialog.open){focusBefore=document.activeElement;if(!$('#toast').hidden)$('#toast').hidden=true}
 $('#content').innerHTML='<div class="dlgTitle"><h2 id="dialogHeading">'+esc(title)+'</h2>'+iconBtn('close','close','닫기')+'</div>'+body;
 if(!dialog.open)dialog.showModal();
 dialog.scrollTop=0;sheetEnter(replacing);
 const el=dialog.querySelector('[autofocus]')||dialog.querySelector('button');el?.focus({preventScroll:true})
}
function closeDialog(){ $('#dialog').close() }
$('#dialog').addEventListener('close',()=>{if(focusBefore?.isConnected)focusBefore.focus({preventScroll:true})});
$('#dialog').addEventListener('click',e=>{if(e.target===$('#dialog')){const r=e.target.getBoundingClientRect();if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)closeDialog()}});
const _compactCache=new Map();
const compact=s=>{
 const raw=String(s??'');
 let v=_compactCache.get(raw);
 if(v!==undefined)return v;
 v=raw.normalize('NFKC').toLowerCase().replace(/[^a-z0-9가-힣]/g,'');
 if(_compactCache.size>4096)_compactCache.clear();
 _compactCache.set(raw,v);
 return v;
};
function canon(s){return compact(s.replace(/\b20[2-9]\d\b|제\s*\d+\s*회|공모전|경진대회|참가자\s*모집/gi,''))}
const match=(a,b)=>a.length>=6&&b.length>=6&&(a.includes(b)||b.includes(a));
const live=e=>!e.done&&!isPast(e);
// 주최 측 규정 확인일 2026-12-12. 원문 주소와 목록 날짜가 모두 일치할 때만 한국 시각으로 보정한다.
// 발표는 주최 측의 예정일이며 각 규정의 "on or around"를 확정 결과로 취급하지 않는다.
const officialSchedule={
 'cloud9.devpost.com':{listed:'2027-01-12',due:'2027-01-12T11:00:00-08:00',announcement:'2027-02-08T12:00:00-08:00',short:'Cloud9 × JetBrains',summary:'JetBrains 도구로 경기 데이터를 분석해 코치가 쓸 선수 분석·드래프트 도구를 만듭니다.'},
 'genhacks-open.devpost.com':{listed:'2026-12-26',due:'2026-12-26T17:00:00-05:00',short:'GenHacks',summary:'학생 개인 참가 가능. 행사 시작 후 새로 개발하고 사용한 AI 도구를 기록하세요.'},
 'arbiter-hacks-v1.devpost.com':{listed:'2026-12-21',due:'2026-12-20T21:00:00-08:00',short:'Arbiter Hacks V1',summary:'학생 대상입니다. 자유 주제와 폐기물 감축 분야 중에서 선택할 수 있어요.'},
 'codegeist2026.devpost.com':{listed:'2026-12-22',due:'2026-12-22T12:00:00-08:00',announcement:'2027-02-15T09:00:00-08:00',short:'Codegeist 2026',summary:'팀의 반복 업무를 줄이는 앱을 만들어 보세요. Jira 등 Atlassian 제품과 연동합니다.'}
};
const koreaTime=stamp=>new Date(Date.parse(stamp)+9*3600000).toISOString();
const listingLookup=createLookup(buildCandidates);
function recommendations({filter:scope=filter,query=$('#search').value.trim().toLowerCase(),sort=$('#sort').value,includeCollected=false}={}){
 return listingLookup.query(includeCollected,scope,query,sort)
}
const feedDrifts=new Map();
let _driftStamp='';
function ensureFeedDrifts(){
 const stamp=(typeof eventEpoch!=='undefined'?eventEpoch:0)+'|'+Object.values(cache).map(v=>v?.checked||'').join(',');
 if(stamp!==_driftStamp){buildCandidates(true);_driftStamp=stamp}
}
function buildCandidates(includeCollected){
 feedDrifts.clear();
 const curNow=now(),todayStr=curNow.slice(0,10),nowTime=curNow.slice(11,16),todayMs=+dateObj(todayStr);
 const diffDays=new Map([['',9999]]);
 const getDays=d=>{let v=diffDays.get(d);if(v===undefined){v=Math.round((dateObj(d)-todayMs)/864e5);diffDays.set(d,v)}return v};
 const pastFast=(d)=>!!d.date&&(d.date<todayStr||(d.date===todayStr&&d.time&&d.time<nowTime));
 const exclusions=state.except.split(/[,\n]/).map(compact).filter(Boolean);
 const existing=[];
 const exLinks=new Set(),exSlugs=new Set();
 for(const e of state.events){
  if(!includeCollected||!e.autoSource||e.done){
   const n=canon(e.name);
   existing.push([n,e.link]);
   if(e.link)exLinks.add(e.link);
   if(n)exSlugs.add(n);
  }
 }
 for(const r of journal){
  const n=canon(r.title);
  existing.push([n,r.url]);
  if(r.url)exLinks.add(r.url);
  if(n)exSlugs.add(n);
 }
 const savedByLink=new Map();
 for(const e of state.events)if(e.link&&!e.done&&(e.kind==='마감'||e.task==='개발 종료')&&validDate(e.date))savedByLink.set(e.link,{date:e.date,time:e.time||'',name:e.name,source:'event',id:e.id});
 for(const r of journal)if(r.url&&!closedStage(r.stage)&&validDate(r.deadline))savedByLink.set(r.url,{date:r.deadline,time:r.time||'',name:r.title,source:'journal',id:r.id});
 const longEx=existing.map(([n])=>n).filter(n=>n.length>=6);
 const priorAutoMap=new Map();
 if(includeCollected)for(const e of state.events)if(e.autoSource&&e.link)priorAutoMap.set(e.link,e);
 const pool=[],byLink=new Map(),bySlug=new Map(),byDateIdx=new Map();
 const termList=Object.entries(terms);
 const interestSet=new Set(state.interests);
 const hiddenSet=new Set(state.hidden);
 const hasInterest=(t)=>interestSet.has(t);
 for(const [key,v] of Object.entries(cache)){
  if(!Object.hasOwn(feeds,key)||!Array.isArray(v.items))continue;
  const fresh=new Date(v.checked).getTime();
  const staleFeed=v.snapshot||!!errors[key]||!Number.isFinite(fresh)||Date.now()-fresh>864e5;
  const src=feeds[key].split(' ·')[0].replace(/ 2쪽$/,'');
  const isWev=key.startsWith('wevity');
  for(const record of v.items){
   if(!record)continue;
   const host=safeHost(record.link);if(!host)continue;
   if((host==='pico-space-program.devpost.com'&&record.date==='2027-02-01')||(host==='ugreenhackathon.devpost.com'&&record.date==='2026-12-16'))continue;
   let data=record;
   const known=officialSchedule[host];
   let deadlineKind=['aifactory','linkareer','thinkgood'].includes(key)&&record.deadlineKind==='registration'?'registration':'listing';
   if((key==='devpost'||key==='devpost2')&&known&&known.listed===record.date&&record.link==='https://'+host+'/'){
    const due=koreaTime(known.due);
    data={...record,date:due.slice(0,10),time:due.slice(11,16),short:known.short,summary:known.summary,
     announcement:known.announcement?koreaTime(known.announcement).slice(0,10):'',
     basis:'공식 규정 · 한국 시간',info:record.info+' · '+known.summary};
    deadlineKind='official';
   }
   if(/HETIC 2026/i.test(record?.title)&&record.date==='2026-12-18')data={...record,date:'2026-12-19',time:'01:00',info:'대학생 2~4명 팀 필수 · 공식 규정과 상단 마감이 달라 더 이른 규정 시각을 표시',basis:'규정 기준 · 마감 재확인'};
   if(typeof data?.title!=='string'||typeof data.info!=='string'||data.date&&!validDate(data.date)||!validTime(data.time))continue;
   const link=data.link,saved=savedByLink.get(link);
   if(saved&&data.date&&(saved.date!==data.date||(data.time&&saved.time&&data.time!==saved.time&&saved.date===data.date))){
    feedDrifts.set(link,{link,title:data.title,source:saved.source,targetId:saved.id,expectedDate:saved.date,expectedTime:saved.time,oldDate:saved.date,oldTime:saved.time,newDate:data.date,newTime:data.time||'',sourceKey:key,basis:data.basis||''});
   }
   if(pastFast(data))continue;
   const title=data.title,d=data.date,full=title+' '+data.info,slug=canon(title);
   if(isWev&&!/공모|경진|대회|해커톤|아이디어톤|데이터톤|챌린지|게임잼|challenge|hack|contest|competition|어워드|올림피아드|모집|공개전|오디션|프로그램|캠프|펠로우십|쇼케이스|창업|장학/i.test(title))continue;
   if(/(?:소상공인\s*경영안정|제조기반기업|기업바우처|방송\s*참여기업\s*모집)/i.test(title)||(/(?:kt알파|참여기업\s*모집|지원사업\s*공고)/i.test(title)&&!/공모전|해커톤|경진대회|아이디어톤|데이터톤|챌린지|hackathon|datathon|challenge/i.test(title)))continue;
   const cTitle=compact(title),titleYears=[...title.matchAll(/\b(20[2-9]\d)\b/g)].map(m=>m[1]).join(',');
   if(!slug||blocked.test(title+' '+link)||blocked.test(cTitle)||exclusions.some(x=>cTitle.includes(x))||hiddenSet.has(slug))continue;
   if(/co.scientist challenge korea 2027|ai 연구동료 경진대회|twilio voice ai|qnx global|open agentic web challenge|forgeha[ck]+s december|zenprep|딥엑스.*피지컬|deepx npu physical|AI 직무 실무 과제/i.test(title))continue;
   if(exSlugs.has(slug)||exLinks.has(link)||(slug.length>=6&&longEx.some(n=>match(n,slug))))continue;
   const tags=[];
   for(const [tk,rx] of termList)if(rx.test(isWev?title:full))tags.push(tk);
   const hits=tags.filter(hasInterest),days=getDays(d);
   if(!hits.length&&key!=='daker'&&!GLOBAL_SOURCES.has(key))continue;
   if(/청소년|초등|중학생|고등학생|올림피아드|중고생|WONDERCHILD/.test(title)&&!/대학생|대학\(원\)생|일반인|누구나|전국민/.test(title))continue;
   if(/중학생\s*,\s*고등학생/.test(data.eligibility||'')&&!/대학생|일반인/.test(data.eligibility||''))continue;
   if(/서포터즈|수강생|체험단|홍보단|교정 서비스|입시상담|채용설명회|특강|유료 강의|수기 모집|교육생 모집|부트캠프 참가|청소년 문학상/.test(title))continue;
   const conditional=key==='bizinfo'||/한정|전용|교내|HETIC|K-MOOC|초등학생|재학생 대상|고등학생|중학생|초등|중등|youth|high school|campus|시민 대상|선착순|지역 제한|마감 임박/i.test(title);
   const practical=/솔루션|해커톤|서비스|분석|agent|challenge|hack|소프트웨어|디지털|프로토타입|머신러닝|개발|시스템|사업화|앱 |게임잼|개선|build|codegeist|AI\s*활용/i.test(title);
   const accuracy=(data.time?4:0)+(data.summary?14:0)+(data.startDate?3:0)+(data.announcement?2:0);
   let score=hits.length*14+(practical?18:0)+accuracy+(key==='daker'?24:0)+(d?(days>=7&&days<=40?10:days<3?-24:4):0)-(conditional?22:0);
   if(/영상|숏폼|포스터|그림|상표|로고|네이밍|수기|미술|일러스트|명칭|AI뮤직비디오/.test(title)&&!hasInterest('디자인·콘텐츠'))score-=25;
   const prior=priorAutoMap.get(link);
   if(prior&&(prior.autoSource!==key||canon(prior.name)!==slug))continue;
   const isGlobal=isGlobalItem({...data,sourceKey:key});
   const att=inferAttendance({...data,sourceKey:key});
   const cat=data.category&&CAT_META[data.category]?data.category:inferCategory({...data,sourceKey:key,global:isGlobal});
   const prof=userProfile();
   const profileWarn=profileWarnings({...data,title,isGlobal,sourceKey:key},prof);
   if(profileWarn.length&&prof.hideMismatch)continue;
   if(profileWarn.length)score-=18;
   const item={...data,category:cat,isGlobal,attendance:att.mode,place:att.place,eligibility:data.eligibility||'',profileWarn,calendarId:prior?.id,id:slug,src,sourceKey:key,deadlineKind,tags,hits,score,conditional,practical,days,first:v.first?.[link]||fresh,stale:staleFeed,drift:feedDrifts.get(link)||null,_years:titleYears};
   let prevIdx=byLink.get(link);
   if(prevIdx===undefined){
    const sIdx=bySlug.get(slug);
    if(sIdx!==undefined){
     const pItem=pool[sIdx];
     const yearConflict=titleYears&&pItem._years&&titleYears!==pItem._years;
     const farDates=d&&pItem.date&&Math.abs(days-pItem.days)>45;
     if(!yearConflict&&!farDates)prevIdx=sIdx;
    }
   }
   if(prevIdx===undefined&&d){
    const bucket=byDateIdx.get(d);
    if(bucket)for(const idx of bucket)if(pool[idx].date===d&&match(pool[idx].id,slug)){prevIdx=idx;break}
   }
   if(prevIdx===undefined){
    const idx=pool.length;pool.push(item);
    byLink.set(link,idx);if(!bySlug.has(slug))bySlug.set(slug,idx);
    if(d){let b=byDateIdx.get(d);if(!b){b=[];byDateIdx.set(d,b)}b.push(idx)}
   }else{
    const prev=pool[prevIdx];
    const mergeMeta=(win,lose)=>{
     const attConflict=win.attendance!=='unknown'&&lose.attendance!=='unknown'&&win.attendance!==lose.attendance;
     const mode=attConflict?'hybrid':(win.attendance!=='unknown'?win.attendance:lose.attendance);
     const place=[win.place,lose.place].filter(Boolean).filter((x,i,a)=>a.indexOf(x)===i).join(' · ');
     return {...win,startDate:win.startDate||lose.startDate,announcement:win.announcement||lose.announcement,eligibility:win.eligibility||lose.eligibility,place,attendance:mode,attendanceConflict:!!(win.attendanceConflict||lose.attendanceConflict||attConflict)};
    };
    const rich=x=>(x.time?8:0)+(!x.stale?4:0)+(x.startDate?3:0)+(x.announcement?2:0)+(x.eligibility?2:0)+(x.attendance&&x.attendance!=='unknown'?1:0);
    if(rich(item)>rich(prev)){
     const merged=mergeMeta(item,prev);
     pool[prevIdx]=merged;byLink.set(link,prevIdx);bySlug.set(slug,prevIdx);
     if(prev.date&&prev.date!==merged.date){
      const oldB=byDateIdx.get(prev.date);if(oldB){const k=oldB.indexOf(prevIdx);if(k>=0)oldB.splice(k,1)}
      if(merged.date){let nb=byDateIdx.get(merged.date);if(!nb){nb=[];byDateIdx.set(merged.date,nb)}nb.push(prevIdx)}
     }
    }else{
     pool[prevIdx]=mergeMeta(prev,item);
    }
   }
  }
 }
 return pool;
}
const reason=r=>r.summary|| (r.hits.length?r.hits.slice(0,2).join(' · ')+(r.practical?'  /  프로젝트로 발전시키기 좋아요':r.days>=7&&r.date?'  /  준비 기간이 일주일 이상 남았어요':''):'데이커에 새로 올라온 해커톤입니다');
function art(){return '<span class="art" aria-hidden="true"><i></i><i></i><i></i><i></i></span>'}
function renderFind(){
 found=listForView();
 $('#count').textContent=found.length||'';
 const top=found[0], isReady=Object.keys(cache).length>0, prof=userProfile();
 const profBits=[prof.role==='student'?'대학생·대학원생':prof.role==='general'?'일반인·직장인':'',prof.region==='wide'?'원격·전국만':'',prof.team==='solo'?'개인만':'',prof.hideMismatch?'불일치 숨김':''].filter(Boolean);
 $('#filters').innerHTML=['','국내','해외','원격','오프라인','새 공고',...state.interests].map(t=>btn('filter',esc(t||'전체'),t,filter===t?'active':'','aria-pressed="'+(t===filter)+'"')).join('')+(profBits.length?btn('prefs',ic('tune',13)+' 내 조건: '+esc(profBits.join(' · ')),'','profPill'):'');
 $('#feature').innerHTML=top?'<button class="feature" data-a="view" data-key="0">'+art()+'<span class="flag">'+ic('spark',16)+' '+(top.stale?'저장본 · ':'')+($('#sort').value==='fit'?'우선 추천':$('#sort').value==='new'?'최근에 찾은 공고':'가장 가까운 마감')+'</span><strong>'+esc(top.short||top.title)+'</strong><div class="recMetaRow">'+metaBadgesHtml(top)+'</div><span class="reason">'+esc(reason(top))+'</span><span class="heroDate">'+esc(top.src)+'<i></i>'+md(top.date)+' '+(top.time||(top.isGlobal?'현지':''))+' <em>'+dd(top.date)+'</em>'+ic('arrow')+'</span></button>':'';
 $('#recs').innerHTML=top?'<div class="records">'+found.slice(1,limit).map((r,j)=>{
 let icon=r.hits[0],code=Object.keys(terms).indexOf(icon);
 const cMeta=CAT_META[inferCategory(r)]||CAT_META.contest;
 return '<article class="record"><button class="rowmain" data-a="view" data-key="'+(j+1)+'"><span class="tile bg'+code+' '+cMeta.cls+'">'+ic(['spark','code','chart','clip','box','pen'][code]||'calendar',22)+'</span><span class="copy"><span class="minor">'+esc(r.src)+' <b>·</b> '+esc(r.hits.slice(0,2).join(' · ')||(r.isGlobal?'글로벌':'신규'))+(r.stale?' · 저장본':r.conditional?' · 자격 확인':'')+'</span><strong>'+esc(r.short||r.title)+'</strong><span class="recMetaRow">'+metaBadgesHtml(r)+'</span></span><span class="rightdate"><b class="'+(r.days<=4?'hot':'')+'">'+dd(r.date)+'</b><small>'+md(r.date)+(r.isGlobal&&!r.time?' 현지':'')+'</small></span></button>'+iconBtn('saveRec','calendar',r.title+' 달력에 담기',String(j+1))+'</article>'}).join('')+'</div>'+(found.length>limit?btn('more','더 보기 · '+(found.length-limit)+'건','','more'):''):'<div class="blank"><b>'+(busy&&!isReady?'공개 모집 목록을 읽고 있어요':!isReady?'공고를 가져오지 못했습니다':'조건에 맞는 공고가 없어요')+'</b><p>'+(busy?'저장한 일정은 바로 열 수 있습니다.':!isReady?'인터넷 연결과 수집 상태를 확인하세요.':'검색어나 관심 분야를 조정해 보세요.')+'</p>'+btn(!isReady?'sources':'resetSearch',!isReady?'수집 상태 확인':'검색 조건 초기화','','quiet')+'</div>';
 renderStatus();
}
function renderStatus(){
 const stamps=Object.values(cache).map(v=>v.checked).filter(Boolean).sort();
 const s=stamps.at(-1),errorsN=Object.keys(errors).length;
 $('#status').innerHTML='<i class="led '+(errorsN?'error':'')+'"></i>'+(busy?'새 공고 확인 중':s?'최근 확인 '+new Date(s).toLocaleString('ko-KR',{timeZone:'Asia/Seoul',month:'numeric',day:'numeric',hour:'2-digit',minute:'2-digit',hourCycle:'h23'}):'수집처 확인 필요')+(errorsN?' · '+errorsN+'곳 확인 필요':'')+ic('right',14);
 $('#refresh').disabled=busy;updateSync();
}
function navHTML(mini){
 return '<div class="monthTitle">'+iconBtn('prev','left','이전 달')+'<button class="dateTitle" data-a="jump">'+month.slice(0,4)+'년 '+Number(month.slice(-2))+'월</button>'+iconBtn('next','right','다음 달')+(mini?'':btn('today','오늘','','quiet'))+'</div>'
}
const tone=e=>'k'+kinds.indexOf(e.kind);
const visible=()=>allEvents().filter(e=>(!kind||kind===e.kind)&&(state.showDone||!e.done)).sort(byDate);
const tag=e=>'<span class="tag '+tone(e)+'">'+esc(e.kind)+'</span>';
function grid(mini){
 const first=month+'-01',start=addDay(first,-dateObj(first).getUTCDay()),end=new Date(Date.UTC(+month.slice(0,4),+month.slice(5),0)),size=Math.ceil((end.getUTCDate()+dateObj(first).getUTCDay())/7)*7;
 let html='<div class="grid '+(mini?'mini':'big')+'">'+[...wk].map(w=>'<div class="dow">'+w+'</div>').join('');
 const rows=mini?allEvents().filter(e=>!e.done).sort(byDate):visible();
 const idx=typeof contestIndex==='function'?contestIndex():null;
 for(let i=0;i<size;i++){
 let d=addDay(start,i),mine=d.startsWith(month), events=rows.filter(e=>e.date===d);
 const num='<span class="number">'+Number(d.slice(8))+'</span>';
 const dots='<span class="dots">'+[...new Set(events.map(tone))].map(c=>'<i class="'+c+'"></i>').join('')+'</span>';
 let title=fmt(d)+(events.length?' · '+events.map(e=>e.tag+' '+e.task).join(', '):'');
 const cl='cell '+(mine?'':'mute ')+(today()===d?'current ':'')+(chosen===d?'chosen ':'');
 if(mini)html+=btn('day',num+dots,d,cl,'aria-label="'+esc(title)+'"');
 else html+='<div class="'+cl+'" data-cell-idx="'+i+'" data-cell-date="'+d+'">'+btn('day',num+dots,d,'dateBtn','aria-label="'+esc(title)+'"')+events.slice(0,3).map(e=>{
  const g=idx?idx.byEvent.get(e.id):null;
  const cMeta=CAT_META[g?.category||inferCategory(e)]||CAT_META.contest;
  const onsite=inferAttendance(e).mode==='onsite'?' 현장':'';
  const seqHint=g?.stageSeq?'\n연결 일정: '+g.stageSeq:'';
  const baseTitle=e.name+' '+e.task+(e.time?' '+e.time:'');
  return btn('event','<span><i class="catDot '+cMeta.cls+'"></i>'+esc(e.tag)+'</span><small>'+esc((hasClock(e.time)?e.time:e.kind)+onsite)+'</small><span class="task">'+esc(e.task)+'</span>',e.id,'strip catCard '+cMeta.cls+' '+tone(e)+(e.done?' checked':''),'data-gid="'+esc(g?.gid||'')+'" title="'+esc(baseTitle+seqHint)+'"');
 }).join('')+(events.length>3?btn('day','+'+(events.length-3)+'건',d,'extra'):'')+'</div>';
 }
 html+='</div>';
 return mini?html:'<div class="monthPlane" id="monthPlane">'+html+'<svg class="monthSvg" aria-hidden="true"></svg></div>';
}
function lines(events){
 const idx=typeof contestIndex==='function'?contestIndex():null;
 return events.map(e=>{
  const g=idx?idx.byEvent.get(e.id):null,cMeta=CAT_META[g?.category||inferCategory(e)]||CAT_META.contest,att=inferAttendance(e);
  const subParts=[fmt(e.date)+(hasClock(e.time)?' '+e.time:''),cMeta.label,e.kind,att.mode==='onsite'?'오프라인 · 현장':att.mode==='remote'?'원격':''].filter(Boolean);
  return '<div class="eventrow '+(e.done?'checked':'')+'" data-gid="'+esc(g?.gid||'')+'">'+btn('done',e.done?ic('check',13):'',e.id,'tick '+tone(e),'aria-label="'+esc(e.tag+' '+e.task+(e.done?' 완료 취소':' 완료'))+'" aria-pressed="'+!!e.done+'"')+btn('event','<span><strong><i class="catDot '+cMeta.cls+'"></i>'+esc(e.tag+' · '+e.task)+'</strong><small>'+esc(subParts.join(' · '))+'</small></span><span class="delta '+(e.kind==='마감'&&diff(e.date)<=4?'hot':'')+'">'+(e.done?'완료':dd(e.date))+'</span>',e.id,'eventText')+'</div>';
 }).join('');
}
function eventsOn(d){return allEvents().filter(e=>e.date===d).sort(byDate)}
function renderSide(){
 $('#mini').innerHTML=navHTML(true)+grid(true);
 const ev=chosen?eventsOn(chosen):allEvents().filter(e=>live(e)&&['마감','준비'].includes(e.kind)).sort(byDate).slice(0,5);
 $('#soon').innerHTML='<div class="sidehead"><h2>'+(chosen?fmt(chosen):'다가오는 일정')+'</h2>'+(chosen?iconBtn('upcoming','back','다가오는 일정 보기'):btn('all','모두 보기 '+ic('right',14)))+'</div>'+(lines(ev)||'<div class="noevent">등록한 일정이 없어요.</div>')+(chosen?btn('add',ic('plus',16)+' 이 날짜에 추가',chosen,'more'):'');
}
function renderDiary(){
 let isList=page()==='list';
 $('#diaryTitle').textContent=isList?'일정 목록':'내 달력';
 $('#diaryCaption').textContent='한국 시간 · 대회별 시작–준비–제출–발표 흐름과 구분 색을 함께 표시합니다.';
 $('#monthNav').innerHTML=navHTML(false);
 $('#kinds').innerHTML=['',...kinds].map((t,i)=>btn('kind',(i?'<i class="k'+(i-1)+'"></i>':'')+(t||'전체'),t,kind===t?'active':'','aria-pressed="'+(kind===t)+'"')).join('')+btn('showDone',ic('check',15)+'완료 포함','',state.showDone?'active':'','aria-pressed="'+state.showDone+'"');
 const rows=visible().filter(e=>e.date.startsWith(month));
 let relBar='';
 if(!isList&&typeof contestIndex==='function'){
  const idx=contestIndex();
  const activeGids=[...new Set(rows.map(e=>idx.byEvent.get(e.id)?.gid).filter(Boolean))];
  const chains=activeGids.map(gid=>idx.groups.get(gid)).filter(g=>g&&g.phases.length>=2).slice(0,6);
  if(chains.length){
   relBar='<div class="monthRelBar" aria-label="이번 달 연결된 대회 일정">'+chains.map(g=>{
    const m=CAT_META[g.category]||CAT_META.contest;
    return '<button type="button" class="monthRelChip '+m.cls+'" data-a="jumpTimelineGid" data-key="'+esc(g.gid)+'" data-gid="'+esc(g.gid)+'"><i class="catDot '+m.cls+'"></i><b>'+esc(g.tag)+'</b><span>'+esc(g.stageSeq)+'</span></button>';
   }).join('')+'</div>';
  }
 }
 $('#calendar').innerHTML=(isList?'':'<div class="panel full">'+relBar+grid(false)+'</div>')+'<div class="panel listing '+(isList?'':'mobileOnly')+'"><div class="sidehead"><h2>'+Number(month.slice(-2))+'월 일정 '+rows.length+'건</h2></div>'+(lines(rows)||'<p class="noevent">표시할 일정이 없습니다.</p>')+'</div>';
 if(!isList&&typeof queueMonthRelations==='function')queueMonthRelations();
}
function render(){
 const tab=page(),home=tab==='find';
 document.body.dataset.view=tab;$('#timeline').hidden=tab!=='timeline';$('#schedule').hidden=tab!=='schedule';
 $('#find').hidden=!home;$('#diary').hidden=!['month','list'].includes(tab);
 $('#week').hidden=tab!=='week';$('#results').hidden=tab!=='results';setTop();
 document.querySelectorAll('nav a').forEach(a=>a.hash==='#'+page()?a.setAttribute('aria-current','page'):a.removeAttribute('aria-current'));
 if(tab==='schedule')renderSchedule();else if(tab==='timeline')renderPeriods();else if(home){renderFind();renderSide()}else if(tab==='week')drawWeek();else if(tab==='results')renderRecords();else renderDiary();
}
function dayView(date){
 openDialog(fmt(date),'<div class="daylist">'+(lines(eventsOn(date))||'<p class="noevent">등록한 일정이 없습니다.</p>')+'</div><div class="bottom">'+btn('add',ic('plus')+'일정 추가',date,'primary')+'</div>');
}
const entry=id=>allEvents().find(e=>e.id===id);
function detail(id){
 const e=entry(id);if(!e)return;
 if(e.recordId){recordEditor(findMatch(e));return}
 openDialog('일정 상세','<div class="details"><div class="recMetaRow">'+tag(e)+metaBadgesHtml(e,{showElig:false})+'</div><h3>'+esc(e.name)+'</h3><b>'+esc(e.task)+'</b><p>'+fmt(e.date)+' '+esc(hasClock(e.time)?e.time:'· 시간 미지정')+'</p>'+periodCaption(e)+deadlineLabel(e)+'<p class="memo">'+esc(e.note)+'</p>'+outLink(e.link)+'<div class="applyLine">'+btn('recordFor','지원 기록',id,'quiet')+btn('applyEvent',ic('copy',16)+'신청하기',id,'primary')+'</div><small class="hint">신청하기를 누르면 AI에 붙여넣을 작업 요청문이 복사됩니다. 외부 접수는 별도입니다.</small></div><div class="bottom">'+btn('remove','삭제',id,'danger')+'<span></span>'+btn('edit','수정',id,'quiet')+btn('done',e.done?'완료 취소':'완료 표시',id,'primary')+'</div>');
}
function buildContestMilestones(r){
 if(!r||!validDate(r.date))return [];
 const det=r._det||{},tag=(r.short||r.title).split(/[:|—]/)[0].trim().slice(0,18)||r.title.slice(0,18);
 const startD=r._edited?(validDate(r.startDate)&&r.startDate<=r.date?r.startDate:''):(validDate(det.startDate)&&det.startDate<=r.date?det.startDate:periodStart(r));
 const endD=r._edited?r.date:(validDate(det.deadline)?det.deadline:r.date);
 const endT=r._edited?(hasClock(r.time)?r.time:''):(hasClock(r.time)?r.time:hasClock(det.time)?det.time:'');
 const annD=validDate(r.announcement)?r.announcement:validDate(det.announcement)?det.announcement:'';
 const baseEv={name:r.title,tag,link:r.link,category:r.category||inferCategory(r),attendance:r.attendance||det.attendance||'',place:r.place||'',eligibility:r.eligibility||det.eligibility||''};
 const list=[];
 if(startD&&startD<endD&&distanceDays(startD,endD)>=2){
  list.push({...baseEv,id:crypto.randomUUID(),date:startD,time:'',kind:'안내',task:'접수 · 준비 시작',note:r.src+' · 확인된 시작일 기준 단계 일정'});
 }
 const span=distanceDays(startD||today(),endD);
 if(span>=7){
  const mid=addDay(endD,-Math.max(2,Math.min(7,Math.floor(span/3))));
  if(validDate(mid)&&mid>=today()&&mid<endD&&(!startD||mid>startD)){
   list.push({...baseEv,id:crypto.randomUUID(),startDate:startD||'',date:mid,time:'',kind:'준비',task:'중간 점검 · 제출 초안',note:'모아 단계 분해(제출일 역산) · 프로토타입/초안 점검'});
  }
 }
 list.push({...baseEv,id:crypto.randomUUID(),startDate:startD||'',date:endD,time:endT,kind:'마감',task:r.deadlineKind==='registration'?'참가 접수 마감':'작품 제출 마감',announcement:annD,note:r.src+' · '+r.basis+'. 참가 자격과 한국 시간 기준 마감을 원문에서 확인하세요.'});
 if(annD&&annD>=endD){
  list.push({...baseEv,id:crypto.randomUUID(),date:annD,time:'',kind:'후속',task:'결과 발표 예정',note:r.src+' · 주최 측 발표 예정일 (원문 재확인 필요)'});
 }
 return list;
}
function saveContestMilestones(r){
 const stages=buildContestMilestones(r);
 if(!stages.length){notify('마감일이 확인된 공고만 단계를 나눌 수 있어요.');return false}
 let addedCount=0;
 if(change(s=>{
  for(const ev of stages){
   const dupe=s.events.find(x=>x.date===ev.date&&(compact(ev.name)===compact(x.name)&&x.task===ev.task||ev.link&&x.link===ev.link&&x.task===ev.task));
   if(!dupe){s.events.push(ev);addedCount++}
  }
 })){
  month=(stages[0].date||r.date).slice(0,7);chosen=stages.at(-1).date;kind='';closeDialog();render();
  notify(addedCount?addedCount+'개 단계 일정을 달력에 담았습니다. 기간·달력에서 연결선을 보세요.':'이미 담긴 단계 일정입니다.');
  return true;
 }
 return false;
}
function recDetail(r){
 if(!r)return;
 draft=r;
 const driftBadge=r.drift?'<p class="notice">마감 변동 감지 · 기존 '+fmt(r.drift.oldDate)+' → 최신 '+fmt(r.drift.newDate)+(r.drift.newTime?' '+r.drift.newTime:'')+'</p>':'';
 const stages=buildContestMilestones(r);
 const splitBtn=!r.calendarId?btn('saveMilestones','단계 일정 '+stages.length+'건 함께 담기','','quiet',stages.length<2?'hidden':''):'';
 openDialog('추천 공고','<div class="details"><b class="blue">'+esc(r.src)+' · '+esc(dd(r.date))+'</b><h3>'+esc(r.title)+'</h3><div class="recMetaRow">'+metaBadgesHtml(r)+'</div>'+driftBadge+listingPeriod(r)+listingTiming(r)+'<div id="detFacts" class="detFacts"><span class="hint">원문 핵심 일정·자격 즉시 확인 중…</span></div><p class="sourceBasis">'+esc(r.basis)+'</p><p class="memo">'+esc(reason(r))+'</p><p>'+esc(r.summary?r.info.split(' · '+r.summary)[0]:r.info)+'</p><p class="hint">'+(r.stale?'저장본입니다. ':'')+(r.conditional?'연령·학교·지역 등 지원 자격을 특히 확인하세요. ':'')+'참가 자격과 조기 마감 여부는 원문에서 최종 확인하세요.</p>'+outLink(r.link,'모집 공고 열기')+(r.deadlineKind==='official'?' '+outLink(r.link+'rules','규정과 시각 확인'):'')+(r.announcement?'<p>결과 발표 예정 · '+fmt(r.announcement)+' 전후 (한국 시간)</p>':'')+workerButton(r)+'<p class="hint">신청하기를 누르면 작업 요청문이 복사되고 준비 중으로 기록됩니다. 주최 측 접수는 별도입니다.</p></div><div class="bottom">'+btn('hide','관심 없음','','quiet')+'<span></span>'+splitBtn+btn('saveDraft',r.calendarId?'담은 일정 보기':'달력에 담기','','quiet')+btn('applyDraft',ic('copy',16)+'신청하기','','primary')+'</div>');
 inspectDeterministic(r);
}
async function inspectDeterministic(r){
 const box=$('#detFacts');if(!box||!r?.sourceKey||!r?.link)return;
 try{
  const res=await fetch('/inspect',{method:'POST',headers:{'X-Calendar':'ContestDay.1','Content-Type':'application/json'},body:JSON.stringify({source:r.sourceKey,link:r.link}),signal:AbortSignal.timeout(7000)});
  if(!res.ok){box.hidden=true;return}
  const body=await res.json();
  const d=body.notice?.deterministic;
  if(!d||(!d.deadline&&!d.eligibility&&!d.reward&&!d.evidence?.length)){box.hidden=true;return}
  r._det=d;
  if(d.announcement&&!r.announcement)r.announcement=d.announcement;
  if(d.startDate&&!r.startDate)r.startDate=d.startDate;
  if(d.eligibility&&!r.eligibility)r.eligibility=d.eligibility.slice(0,80);
  const sb=document.querySelector('#dialog [data-a="saveMilestones"]');
  if(sb&&!r.calendarId){const ms=buildContestMilestones(r);sb.textContent='단계 일정 '+ms.length+'건 함께 담기';sb.hidden=ms.length<2;}
  const confLabel={high:'높음 · 원문 확정',medium:'보통 · 일부 근거',low:'참고용'}[d.confidence]||'원문 추출';
  const attText=d.attendance==='onsite'?'오프라인 · 현장 참가':d.attendance==='hybrid'?'온·오프라인 병행':d.attendance==='remote'?'원격 참가':'';
  const rows=[d.startDate&&'시작 '+d.startDate,d.deadline&&'마감 '+d.deadline+(d.time?' '+d.time:''),d.announcement&&'발표 '+d.announcement,attText,d.reward&&'시상/지원 '+d.reward,d.eligibility&&'자격 '+d.eligibility].filter(Boolean);
  box.innerHTML='<div class="detHead"><b>'+ic('spark',13)+' 1차 결정론 추출</b><span>'+esc(confLabel)+(d.elapsedMs!==undefined?' · '+Number(d.elapsedMs).toFixed(1)+'ms':'')+'</span></div>'+(rows.length?'<div class="detGrid">'+rows.map(x=>'<span>'+esc(x)+'</span>').join('')+'</div>':'')+(d.evidence?.length?'<ul class="detEvidence">'+d.evidence.slice(0,3).map(x=>'<li>'+esc(x)+'</li>').join('')+'</ul>':'');
 }catch{if(box)box.hidden=true}
}
function openDueList(){
 const rows=dueEvents();
 openDialog('3일 이내 마감 일정',rows.length?'<div class="daylist">'+lines(rows)+'</div>':'<p class="noevent">3일 이내 예정된 마감이 없습니다.</p><div class="bottom">'+btn('close','닫기','','quiet')+'</div>');
}
function editor(e={},rec=false,recSource=null){
 draft=e;draft._recSource=recSource;
 const field=(n,l,t='text',max=150,required=true)=>'<label>'+l+'<input name="'+n+'" type="'+t+'" maxlength="'+max+'" value="'+esc(e[n])+'" '+(n==='date'?'min="1900-01-01" max="2199-12-31" ':'')+(required?'required':'')+'></label>';
 const ms=rec&&recSource?buildContestMilestones(recSource):[];
 const splitCheck=ms.length>=2?'<label class="splitCheck"><input type="checkbox" name="splitStages"> 확인된 단계 일정('+ms.length+'건 · 시작/중간점검/마감'+(ms.some(x=>x.kind==='후속')?'/발표':'')+') 함께 담기</label>':'';
 openDialog(e.id?'일정 수정':rec?'달력에 담기':'일정 추가','<form id="editForm">'+(rec?'<p class="notice">'+esc(e.note)+' '+outLink(e.link,'원문 확인')+'</p>':'')+
 field('name','대회명','text',260)+'<div class="pair">'+field('tag','달력에 표시할 이름','text',32,false)+field('task','할 일','text',80)+'</div><div class="pair">'+field('startDate','시작일 · 선택','date',10,false)+field('startTime','시작 시각 · 선택','time',8,false)+'</div><div class="pair">'+field('date','일정일 또는 마감일','date')+field('time','한국 시간 · 선택','time',8,false)+'</div><label>구분<select name="kind">'+kinds.map(k=>'<option '+(e.kind===k?'selected':'')+'>'+k+'</option>').join('')+'</select></label>'+field('link','공고 주소 · 선택 (https)','url',999,false)+'<label>메모<textarea name="note" maxlength="2500" rows="3">'+esc(e.note)+'</textarea></label>'+splitCheck+'<div class="bottom">'+btn('close','취소','','quiet')+'<button class="primary">저장</button></div></form>');
}
function addRec(r){if(!r)return;if(r.calendarId){detail(r.calendarId);return}editor({name:r.title,tag:r.title.split(/[:|—]/)[0].trim().slice(0,18),task:'마감 확인',startDate:periodStart(r),date:r.date,time:r.time,kind:'마감',link:r.link,category:r.category||'',attendance:r.attendance||'',place:r.place||'',eligibility:r.eligibility||'',announcement:r.announcement||'',note:r.src+' · '+r.basis+'. 참가 자격과 한국 시간 기준 마감을 원문에서 확인하세요.'},true,r)}
function preferences(){
 const prof=userProfile(),sel=(name,opts,cur)=>'<select name="'+name+'">'+opts.map(([v,t])=>'<option value="'+v+'" '+(cur===v?'selected':'')+'>'+t+'</option>').join('')+'</select>';
 openDialog('추천 설정','<form id="prefForm"><p class="hint">관심 분야에 맞고 준비 기간이 충분한 공고부터 보여 드려요. 내 참가 조건을 고르면 맞지 않는 공고에 경고나 필터가 적용됩니다.</p><h4>내 참가 조건</h4><div class="prefProfileGrid"><label>참가 신분'+sel('role',[['any','제한 없이 모두'],['student','대학생 · 대학원생'],['general','일반인 · 직장인']],prof.role)+'</label><label>지역 범위'+sel('region',[['any','전국 · 지역 무관'],['wide','원격 · 전국 규모만']],prof.region)+'</label><label>참가 형태'+sel('team',[['any','개인 · 팀 무관'],['solo','개인 참가 가능만']],prof.team)+'</label></div><label class="splitCheck"><input type="checkbox" name="hideMismatch" '+(prof.hideMismatch?'checked':'')+'> 내 조건과 맞지 않는 공고는 목록에서 숨기기</label><label class="splitCheck"><input type="checkbox" name="remind" '+(state.remind!==false?'checked':'')+'> 접수·제출 3일 이내 마감 알림 켜기</label><h4>관심 분야</h4><div class="checks">'+Object.keys(terms).map(t=>'<label><input type="checkbox" name="topic" value="'+t+'" '+(state.interests.includes(t)?'checked':'')+'>'+t+'</label>').join('')+'</div><label>추천에서 뺄 단어<textarea name="except" rows="2" maxlength="500" placeholder="쉼표로 구분하세요">'+esc(state.except)+'</textarea></label><small>캐글, 기존 주요 프로젝트와 달력에 담은 공고는 자동으로 제외합니다.</small><div class="bottom">'+btn('unhide','숨긴 공고 복구 ('+state.hidden.length+')','','quiet')+'<button class="primary">설정 저장</button></div></form><div class="tools"><h4>저장된 일정과 설정</h4><div>'+btn('backup','백업 저장','','quiet')+btn('load','백업 불러오기','','quiet')+btn('export','달력 파일 저장','','quiet')+'</div><input type="file" accept=".json" id="loadFile" hidden><p class="hint">브라우저 데이터를 지우기 전 백업하세요. 구글 계정과 연동하지 않습니다.</p></div>');
}
function sources(){
 openDialog('자동 검색 상태','<p class="hint">실행 시 검색하고 창이 열려 있는 동안 6시간마다 갱신합니다. 최근 5분 내 확인한 공고는 다시 사용합니다. 오류가 나면 마지막 목록을 유지합니다.</p><div class="sourceList">'+Object.keys(feeds).map(k=>'<div><strong>'+esc(feeds[k])+'</strong><span>'+esc(errors[k]||(cache[k]?(cache[k].snapshot?'저장본 ':'')+cache[k].items.length+'건 · '+new Date(cache[k].checked).toLocaleString('ko-KR',{timeZone:'Asia/Seoul',hour12:false,month:'numeric',day:'numeric',hour:'2-digit',minute:'2-digit'}):busy?'확인 중':'미확인'))+'</span></div>').join('')+'</div><p class="hint">국내 해커블·콘테스트코리아(데이콘 포함)·Dev-Event·AI팩토리·데이커·위비티·링커리어·캠퍼스픽·씽굿·올콘과 해외 Devpost·Devfolio·EvalAI·Hack Club 공개 일정을 확인합니다.</p><div class="bottom">'+outLink('https://dacon.io/competitions','데이콘 직접 보기')+'<span></span>'+btn('refresh','다시 검색','','primary',busy?'disabled':'')+'</div>');
}
function download(title,data,mime){
 const a=document.createElement('a'),uri=URL.createObjectURL(new Blob([data],{type:mime}));a.href=uri;a.download=title;document.body.append(a);a.click();a.remove();setTimeout(()=>URL.revokeObjectURL(uri),2500)
}
function ics(events){
 const escape=s=>s.replaceAll('\\','\\\\').replace(/\r?\n|\r/g,'\\n').replace(/[,;]/g,m=>'\\'+m);
 const stamp=d=>d.toISOString().slice(0,19).replace(/[-:]/g,'')+'Z';
 const lines=['BEGIN:VCALENDAR','VERSION:2.0','PRODID:-//Moa//Contest Day//KO','CALSCALE:GREGORIAN','X-WR-CALNAME:모아 공모전 일정'];
 for(const e of events){
   lines.push('BEGIN:VEVENT','UID:'+e.id+'@moa.local','DTSTAMP:'+stamp(new Date()),'SUMMARY:'+escape('['+e.kind+'] '+e.tag+' · '+e.task),'DESCRIPTION:'+escape(e.name+'\n'+e.note+'\n'+e.link),'TRANSP:TRANSPARENT');
   if(e.time){const start=new Date(e.date+'T'+e.time+':00+09:00');lines.push('DTSTART:'+stamp(start),'DTEND:'+stamp(new Date(+start+600000)))}
   else lines.push('DTSTART;VALUE=DATE:'+e.date.replaceAll('-',''),'DTEND;VALUE=DATE:'+addDay(e.date,1).replaceAll('-',''));
   if(e.kind==='마감'&&e.id!=='q1')lines.push('BEGIN:VALARM','ACTION:DISPLAY','DESCRIPTION:'+escape(e.tag+' '+e.task),e.time?'TRIGGER:-P1D':'TRIGGER:-PT14H','END:VALARM');
   lines.push('END:VEVENT')
 }
 lines.push('END:VCALENDAR');
 const enc=new TextEncoder();
 return lines.map(s=>{let line='',n=0;for(let c of s){let k=enc.encode(c).length;if(n+k>75){line+='\r\n ';n=1}line+=c;n+=k}return line}).join('\r\n')+'\r\n'
}
function exportMenu(){
 const upcoming=allEvents().filter(live);
 const opts=[['key','마감과 준비',upcoming.filter(e=>['마감','준비'].includes(e.kind))],['all','후속 포함 전체',upcoming]];
 openDialog('달력 파일 저장','<p class="hint">앞으로의 미완료 일정만 담습니다. 파일을 직접 가져올 때만 다른 달력에 반영됩니다. 마감 알림 적용은 가져오는 앱에 따라 달라요.</p><div class="exportButtons">'+opts.map(([k,t,items])=>btn('ics',ic('download')+t+' · '+items.length+'건',k,'quiet',items.length?'':'disabled')).join('')+'</div>')
}
function updateOne(id,fn){if(change(a=>fn(a.events.find(e=>e.id===id)))){closeDialog();render()}}
document.addEventListener('submit',ev=>{
 ev.preventDefault();const form=ev.target,v=new FormData(form);
 if(form.id==='journalForm'){saveRecord(form);return}
 if(form.id==='weekDateForm'){if(validDate(v.get('day'))){weekStart=v.get('day');closeDialog();drawWeek()}return}
 if(form.id==='editForm'){
    const recSource=draft?._recSource||null;
    const e={...draft,...Object.fromEntries([...v].map(([k,x])=>[k,k==='splitStages'?x:x.trim()]))};
    delete e._recSource;delete e.splitStages;
    if(!e.tag)e.tag=e.name.slice(0,16);
    if(!validPeriodForm(e.startDate,e.startTime,e.date,e.time))return;
    delete e.autoSource;
    if(recSource&&v.get('splitStages')==='on'){
     const baseRec={...recSource,title:e.name,short:e.tag,date:e.date,time:e.time,link:e.link||recSource.link,startDate:e.startDate,_edited:true};
     if(saveContestMilestones(baseRec))return;
    }
    if(!e.id)e.id=crypto.randomUUID();if(!e.name||!e.task){notify('대회명과 할 일을 적어 주세요.');return}
    if(e.link&&!safe(e.link)){notify('https로 시작하는 공고 주소를 입력하세요.');return}
    const dupe=state.events.find(x=>x.id!==e.id&&x.date===e.date&&(compact(e.name)===compact(x.name)&&x.task===e.task||e.link&&x.link===e.link&&x.time===e.time));
    if(dupe){notify('이미 같은 날짜에 담은 일정입니다.');return}
    if(change(s=>{let idx=s.events.findIndex(x=>x.id===e.id);if(idx<0)s.events.push(e);else s.events[idx]=e})){
       month=e.date.slice(0,7);chosen=e.date;kind='';closeDialog();render();notify('내 달력에 저장했습니다.')
    }
 }else if(form.id==='prefForm'){
    const topics=v.getAll('topic');if(!topics.length){notify('관심 분야를 하나 이상 골라 주세요.');return}
    const nextProf={role:v.get('role')||'any',region:v.get('region')||'any',team:v.get('team')||'any',hideMismatch:v.get('hideMismatch')==='on'};
    const nextRemind=v.get('remind')==='on';
    if(change(s=>{s.interests=topics;s.except=v.get('except');s.profile=nextProf;s.remind=nextRemind})){filter='';closeDialog();render();notify('추천·알림 설정을 저장했습니다.')}
 }else if(form.id==='jumpForm'){const m=v.get('ym');if(validDate(m+'-01')){month=m;chosen='';closeDialog();render()}else notify('연도와 월을 확인하세요.')}
});
document.addEventListener('change',async ev=>{
 const input=ev.target;
 if(input.id==='sort')renderFind();
 if(input.id!=='loadFile'||!input.files[0])return;
 const file=input.files[0];input.value='';
 try{
 if(file.size>4e6)throw Error();
 const data=JSON.parse(await file.text());if(!validState(data))throw Error();
 draft=data;openDialog('백업 복원','<p>현재 일정과 설정을 백업에 담긴 '+data.events.length+'건으로 바꿀까요? 현재 기록은 이전 버전으로 남겨 둡니다.</p><div class="bottom">'+btn('close','취소','','quiet')+btn('restore','복원','','primary')+'</div>')
 }catch{notify('올바른 모아 백업이 아닙니다. 기존 일정은 그대로입니다.')}
});
document.addEventListener('click',ev=>{
 const b=ev.target.closest('button[data-a]');if(!b||b.disabled)return;
 const a=b.dataset.a,k=b.dataset.key;
 switch(a){
 case 'close':closeDialog();break;
 case 'weekToday':weekStart=today();drawWeek();break;
 case 'earlier':weekMove(-7);break;
 case 'later':weekMove(7);break;
 case 'pickweek':openDialog('날짜로 이동','<form id="weekDateForm"><label>첫날<input name="day" type="date" min="1900-01-01" max="2199-12-25" value="'+weekStart+'" required></label><div class="bottom"><button class="primary">이동</button></div></form>');break;
 case 'mask':if(weekMask.has(k))weekMask.delete(k);else weekMask.add(k);if(!['week','schedule'].includes(page()))location.hash='week';else render();break;
 case 'discover':discover();break;
 case 'category':category=k;limit=12;renderFind();burstResults();break;
 case 'workerOpen':openWorkers(draft);break;
 case 'workerRun':startWorkers();break;
 case 'workerContinue':showWorkerResults(workerSession);break;
 case 'workerBack':recDetail(workerSession?.item);break;
 case 'workerReset':openWorkers(workerSession.item,true);break;
 case 'workerUse':reviewWorker(k);break;
 case 'applyDraft':applyTo(draft);break;
 case 'applyEvent':applyTo(eventToRecord(entry(k)));break;
 case 'results':location.hash='results';break;
 case 'newRecord':recordEditor();break;
 case 'openRecord':recordEditor(journal.find(r=>r.id===k));break;
 case 'recordFor':recordEditor(eventToRecord(entry(k)));break;
 case 'copyAgain':applyTo(journal.find(r=>r.id===k),true);break;
 case 'prefs':preferences();break;
 case 'sources':sources();break;
 case 'more':limit+=12;renderFind();break;
 case 'filter':filter=k;limit=10;renderFind();burstResults();break;
 case 'resetSearch':filter='';category='all';$('#search').value='';renderFind();break;
 case 'view':recDetail(found[+k]);break;
 case 'saveRec':addRec(found[+k]);break;
 case 'saveDraft':addRec(draft);break;
 case 'saveMilestones':saveContestMilestones(draft);break;
 case 'openDueList':openDueList();break;
 case 'dismissDue':dueDismissedDay=today();renderSchedule();break;
 case 'hide':if(change(s=>s.hidden.push(draft.id))){closeDialog();renderFind();notify('추천에서 숨겼습니다. 설정에서 복구할 수 있어요.')}break;
 case 'unhide':if(change(s=>{s.hidden=[]})){b.textContent='숨긴 공고 복구 (0)';renderFind();notify('숨긴 공고를 복구했습니다.')}break;
 case 'add':editor({date:k||(page()==='schedule'?weekStart:((page()==='find'||month===today().slice(0,7))?today():month+'-01')),task:'작품 제출',kind:'마감'});break;
 case 'edit':editor(entry(k));break;
 case 'remove':openDialog('일정 삭제','<p>'+esc(entry(k).tag+' · '+entry(k).task)+' 일정을 삭제할까요?</p><div class="bottom">'+btn('event','취소',k,'quiet')+btn('confirmDelete','삭제',k,'danger')+'</div>');break;
 case 'confirmDelete':if(change(s=>{s.events=s.events.filter(e=>e.id!==k)})){closeDialog();render();notify('일정을 삭제했습니다.')}break;
 case 'event':detail(k);break;
 case 'done':{
   const e=entry(k);if(e?.recordId){const key=k.slice(6);if(change(s=>{const a=new Set(s.trackedDone||[]);if(a.has(key))a.delete(key);else a.add(key);s.trackedDone=[...a]})){closeDialog();render()}}
   else if(e)updateOne(k,e=>e.done=!e.done);break;}
 case 'day':chosen=k;month=k.slice(0,7);if(page()==='find'){renderSide();if(innerWidth<900)dayView(k)}else{renderDiary();dayView(k)}break;
 case 'upcoming':chosen='';renderSide();break;
 case 'prev':case 'next':{
 const target=iso(new Date(Date.UTC(+month.slice(0,4),+month.slice(-2)+(a==='next'?0:-2),1))).slice(0,7);
 if(validDate(target+'-01'))month=target;chosen='';render();break}
 case 'today':month=today().slice(0,7);chosen='';render();break;
 case 'jump':openDialog('월 이동','<form id="jumpForm"><label>표시할 월<input name="ym" type="month" min="1900-01" max="2199-12" required value="'+month+'"></label><div class="bottom"><button class="primary">이동</button></div></form>');break;
 case 'all':month=today().slice(0,7);location.hash='list';break;
 case 'showDone':if(change(s=>s.showDone=!s.showDone))renderDiary();break;
 case 'kind':kind=k;renderDiary();break;
 case 'jumpTimelineGid':{if(typeof periodView==='object')periodView.selectedGid=k;location.hash='timeline';break}
 case 'backup':download('모아_백업_'+today()+'.json',JSON.stringify(state,null,2),'application/json');break;
 case 'load':$('#loadFile').click();break;
 case 'restore':if(save(draft,true)){closeDialog();kind='';filter='';render();notify('백업을 불러왔습니다.')}break;
 case 'export':exportMenu();break;
 case 'ics':download('모아_일정_'+today()+'.ics',ics(allEvents().filter(e=>live(e)&&(k==='all'||['준비','마감'].includes(e.kind))).sort(byDate)),'text/calendar;charset=utf-8');closeDialog();break;
 case 'toggleTheme':{
  const light=document.documentElement.dataset.theme==='light';
  if(light)delete document.documentElement.dataset.theme;else document.documentElement.dataset.theme='light';
  try{localStorage.setItem('moa.theme',light?'dark':'light')}catch{}
  const tbtn=$('#themeBtn');if(tbtn)tbtn.innerHTML=ic('spark')+(light?'스톤 라이트':'다크 유리');
  break;
 }
 case 'applyDrift':{
  const d=feedDrifts.get(k);if(!d)break;
  if(d.source==='event'){
   const ev=state.events.find(e=>e.id===d.targetId&&!e.done&&e.date===d.expectedDate);
   if(ev){updateOne(ev.id,e=>{e.prevDate=e.date;e.date=d.newDate;if(d.newTime)e.time=d.newTime});notify('새 마감 '+d.newDate+'을 달력에 반영했습니다.')}
   else notify('대상 일정이 이미 변경되었거나 완료됐습니다.');
  }else if(d.source==='journal'){
   const j=journal.find(r=>r.id===d.targetId&&!closedStage(r.stage)&&r.deadline===d.expectedDate);
   if(j){recordEditor({...j,deadline:d.newDate,time:d.newTime||j.time});notify('지원 기록 수정창에 새 마감을 채웠습니다.')}
   else notify('대상 지원 기록이 이미 변경되었거나 마감됐습니다.');
  }
  break;
 }
 case 'refresh':closeDialog();if(page()==='find')discover();else refresh(true);break;
 }
});
$('#search').addEventListener('input',()=>{limit=10;renderFind()});
window.addEventListener('hashchange',()=>{if(typeof hideRelPreview==='function')hideRelPreview();closeDialog();render();$('main').scrollTop=0;sectionEnter()});
window.addEventListener('storage',e=>{if(e.key===storageKey)warn('다른 창에서 일정이 변경됐습니다. 새로고침해 주세요.')});
let _cacheFlushTimer=0,_findRenderQueued=false;
function flushFeedCache(){
 clearTimeout(_cacheFlushTimer);_cacheFlushTimer=0;stateRev++;
 try{localStorage.setItem(feedKey,JSON.stringify(cache))}catch{warn('공고를 임시로만 표시합니다. 브라우저 저장 공간을 확인하세요.')}
}
function queueFindRender(){
 if(_findRenderQueued)return;
 _findRenderQueued=true;
 requestAnimationFrame(()=>{_findRenderQueued=false;if(page()==='find'&&!$('#dialog').open)renderFind()});
}
async function collect(k,mode='',batch=false){
 try{
  const headers={'X-Calendar':'ContestDay.1'};
  if(mode)headers['X-Moa-Cache']=mode;
  const response=await fetch('/feed/'+k,{headers,signal:AbortSignal.timeout(19500)});
  if(!response.ok)throw Error(response.status===409?'다른 창에서 갱신 중':'응답 오류');
  const v=await response.json();if(!Array.isArray(v.items))throw Error(v.error||'목록 확인 필요');
  const old=cache[k]?.first||{};v.first=Object.fromEntries(v.items.map(i=>[i.link,old[i.link]||Date.now()]));
  cache[k]=v;delete errors[k];
  if(!batch)flushFeedCache();
  return v;
 }catch(e){errors[k]=e.name==='TimeoutError'?'시간 초과':e.name==='TypeError'?'연결 실패':e.message.slice(0,60);return null}
 finally{
  listingLookup.invalidate();finishSource(k);
  if(!batch&&page()==='find'&&!$('#dialog').open)renderFind();
  else if(batch&&page()==='find'&&!$('#dialog').open)queueFindRender();
 }
}
let refreshTask=null;
function refresh(force=false){
 if(!refreshTask)refreshTask=refreshFeeds(force).finally(()=>{refreshTask=null});
 return refreshTask;
}
async function refreshFeeds(force){
 const keys=Object.keys(feeds).filter(k=>force||!cache[k]||cache[k].snapshot||Date.now()-Date.parse(cache[k].checked)>300000);
 if(!keys.length)return;lastRefresh=Date.now();
 busy=true;beginProgress(keys);renderStatus();
 const mode=force?'force':'swr';
 const staleKeys=[];
 try{
  const results=await Promise.all(keys.map(k=>collect(k,mode,true)));
  if(!force){
   results.forEach((v,idx)=>{if(v?.revalidating)staleKeys.push(keys[idx])});
  }
  flushFeedCache();
 }finally{
  busy=false;listingLookup.invalidate();
  if(page()==='find')renderFind();else{renderStatus();if(page()==='timeline'&&periodView.public)renderPeriods()}
  if($('#dialog').open&&$('#dialogHeading')?.textContent==='자동 검색 상태')sources();
  if(staleKeys.length){setTimeout(()=>{Promise.all(staleKeys.map(k=>collect(k,'force',true))).then(()=>{flushFeedCache();listingLookup.invalidate();if(page()==='find')renderFind();else renderStatus()})},60)}
 }
}
let lastDay=today(),lastMinute=now().slice(0,16),lastRefresh=Date.now();
async function heartbeat(){
 try{
 const response=await fetch('/system',{signal:AbortSignal.timeout(5500)});
 if(await response.text()!=='ContestDay.1')throw Error();
 if($('#warning').textContent.startsWith('검색 프로그램'))warn('');
 }catch{warn('검색 프로그램 연결이 끊겼습니다. 모아.exe를 다시 실행해 주세요. 저장한 일정은 그대로입니다.')}
 if(lastMinute!==now().slice(0,16)){
 const rolled=lastDay!==today();
 if(rolled&&weekStart===lastDay)weekStart=today();
 if(rolled&&month===lastDay.slice(0,7)){month=today().slice(0,7);chosen=''}
 lastMinute=now().slice(0,16);lastDay=today();
 if(!$('#dialog').open)render();else refreshDue();
 if(rolled&&typeof maybeNotifyToday==='function')maybeNotifyToday();
 }
 if(Date.now()-lastRefresh>=21600000){lastRefresh=Date.now();refresh()}
}
setInterval(heartbeat,45000);
document.addEventListener('visibilitychange',()=>{if(!document.hidden)heartbeat()});
// 화면은 준비가 되면 이 진입점만 호출한다. 일반 갱신으로는 달력에 쓰지 않는다.
window.moa=createDiscovery({
 refresh:async()=>{await refresh(true);return Object.keys(errors)},
 candidates:()=>recommendations({filter:'',query:'',sort:'fit',includeCollected:true}).filter(r=>{
   if(!r.calendarId)return true;
   const old=state.events.find(e=>e.id===r.calendarId);
   return old&&(r.date!==old.date||r.time!==old.time||periodStart(r)!==(old.startDate||""));
 }),
 commit:events=>{
   const saved=change(next=>{
     for(const e of events){
       const i=next.events.findIndex(old=>old.id===e.id&&old.autoSource===e.autoSource&&old.link===e.link);
       if(i<0)next.events.push(e);else next.events[i]=e;
     }
   });
   if(saved)render();
   return saved;
 }
});
