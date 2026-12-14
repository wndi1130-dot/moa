// 전송 대상은 서버가 공개 목록에서 다시 찾은 공고 한 건이다. 브라우저의 지원 기록은 보내지 않는다.
const workerNames={claude:'Claude Code',deepseek:'DeepSeek',agy:'Antigravity'};
const workerRoute={claude:'로컬 CLI',deepseek:'자동 연결',agy:'기본 모델'};
let workerSession=null;
const currentWorker=s=>s===workerSession&&$('#dialog').open&&!!$('#workerPane');
function workerButton(r){
 const s=workerSession;
 const label=s&&s.item.link===r.link&&s.results?(s.pending?'비교 진행 중':'비교 결과 보기'):'워커로 비교';
 return '<div class="workerEntry">'+btn('workerOpen',ic('spark',16)+label,'','quiet')+'<small>마감 · 자격 · 준비할 일</small></div>';
}
async function requestWorker(path,payload,timeout){
 const res=await fetch(path,{method:'POST',headers:{...pipelineHeaders,'Content-Type':'application/json'},body:JSON.stringify(payload),signal:AbortSignal.timeout(timeout)});
 const data=await res.json();
 if(!res.ok)throw Error(data.error||'연결을 확인하세요.');
 return data
}
function workerProblem(e){
 if(e.name==='TimeoutError')return '응답을 기다리는 시간이 지났습니다. 같은 요청은 다시 보내지 않았어요.';
 if(e.name==='TypeError'||e.name==='SyntaxError')return '모아와의 연결을 확인해 주세요.';
 return e.message
}
const workerBack=()=>'<div class="bottom">'+btn('workerBack','공고로 돌아가기','','quiet')+'</div>';
function workerDetHtml(n){
 const d=n?.deterministic;
 if(!d||(!d.deadline&&!d.eligibility&&!d.evidence?.length))return '';
 const rows=[d.startDate&&'시작 '+d.startDate,d.deadline&&'마감 '+d.deadline+(d.time?' '+d.time:''),d.announcement&&'발표 '+d.announcement,d.reward&&'상금 '+d.reward].filter(Boolean);
 return '<div class="workerLead"><div class="workerLeadHead"><b>Lead · 결정론 1차 스캔</b><span>'+esc({high:'확정 근거',medium:'일부 근거',low:'참고'}[d.confidence]||'완료')+(d.elapsedMs!==undefined?' · '+Number(d.elapsedMs).toFixed(1)+'ms':'')+'</span></div>'+(rows.length?'<p>'+rows.map(esc).join(' · ')+'</p>':'')+'</div>';
}
async function openWorkers(item,reset=false){
 if(!item)return;
 if(!reset&&workerSession?.item.link===item.link&&workerSession.results){showWorkerResults(workerSession);return}
 if(workerSession?.pending){
   const other=workerSession;
   openDialog('다른 공고를 비교하고 있어요','<div class="details"><h3>'+esc(other.item.title)+'</h3><p>진행 중인 비교가 끝나면 새 공고를 보낼 수 있습니다.</p></div><div class="bottom">'+btn('close','닫기','','quiet')+btn('workerContinue','진행 상황 보기','','primary')+'</div>');
   return
 }
 const s=workerSession={item,pending:0};
 openDialog('워커로 비교','<div id="workerPane"><strong>'+esc(item.title)+'</strong><p class="hint" role="status">전송할 공개 자료를 확인하고 있어요…</p></div>'+workerBack());
 try{
   // 앱을 방금 다시 연 경우 화면에는 저장한 목록이 있지만 본체의 수집 기록은 비어 있다.
   if(!Object.hasOwn(feeds,item.sourceKey))throw Error('수집한 공고만 비교할 수 있습니다.');
   const fresh=await fetch('/feed/'+item.sourceKey,{headers:pipelineHeaders,signal:AbortSignal.timeout(19500)});
   if(!fresh.ok)throw Error('목록을 갱신하고 있어요. 잠시 후 다시 열어 주세요.');
   const latest=await fresh.json();
   if(!latest.items?.some(row=>row.link===item.link&&row.title===item.title))throw Error('지금 목록에서 찾을 수 없어요. 공고 원문을 확인하세요.');
   if(!currentWorker(s))return;
   const data=await requestWorker('/brief',{source:item.sourceKey,link:item.link},20000);
   if(!currentWorker(s))return;
   if(data.notice.link!==item.link||data.notice.title!==item.title)throw Error('공고가 변경됐습니다. 목록을 새로 확인해 주세요.');
   s.ticket=data.ticket;s.notice=data.notice;
   const n=s.notice;
   const choices=Object.keys(workerNames).map(key=>'<label><input type="checkbox" name="worker" value="'+key+'" checked><strong>'+workerNames[key]+'</strong><small>'+workerRoute[key]+'</small></label>').join('');
   openDialog('워커로 비교','<section id="workerPane"><h3>'+esc(item.title)+'</h3>'+workerDetHtml(n)+'<div class="workerPick">'+choices+'</div>'+
    '<details><summary>보낼 자료 확인 · '+(n.excerpt?'공고 본문 일부 포함':'목록 정보만')+'</summary><div class="workerExcerpt">'+
    '<b>'+esc(n.title)+'</b><p>'+esc([n.info,n.basis,n.date,n.time].filter(Boolean).join(' · '))+'</p>'+outLink(n.link,'공고 열기')+
    (n.excerpt?'<p>'+esc(n.excerpt)+'</p>'+outLink(n.detailLink,'본문 출처'):'')+'</div></details>'+
    '<p class="hint">선택한 워커에 위 자료만 보냅니다. DeepSeek는 잔액이 부족하면 등록된 다음 연결을 사용합니다. 각 서비스의 이용량이 차감될 수 있어요.</p>'+
    '<div class="bottom">'+btn('workerBack','돌아가기','','quiet')+'<span></span>'+btn('workerRun','선택한 워커에 보내기','','primary','id="workerRun"')+'</div></section>');
   $('#workerPane').addEventListener('change',updateWorkerCount);updateWorkerCount()
 }catch(e){
   if(currentWorker(s))$('#workerPane').innerHTML='<p class="notice" role="alert">'+esc(workerProblem(e))+'</p>'+outLink(item.link)
 }
}
function updateWorkerCount(){
 const n=document.querySelectorAll('#workerPane input[name="worker"]:checked').length;
 const b=$('#workerRun');if(!b)return;
 b.disabled=!n;b.textContent=n?n+'곳에 보내기':'워커를 선택하세요'
}
function showWorkerResults(s){
 if(!s?.results)return;
 openDialog('워커 답변 비교','<section id="workerPane"><h3>'+esc(s.item.title)+'</h3>'+workerDetHtml(s.notice)+
  '<div id="workerStatus" role="status"></div><div id="workerGrid" data-count="'+s.keys.length+'">'+
  s.keys.map(key=>'<article id="worker-'+key+'" class="w-'+key+'"></article>').join('')+'</div>'+
  '<div id="workerSummary"></div>'+
  '<div class="bottom">'+outLink(s.item.link,'공고 원문')+'<span></span>'+btn('workerReset','다시 선택','','quiet','id="workerReset"')+btn('workerBack','공고로 돌아가기','','quiet')+'</div></section>');
 for(const key of s.keys)paintWorker(s,key)
}
function paintWorker(s,key){
 if(!currentWorker(s)||!$('#workerGrid'))return;
 const res=s.results[key],head='<div class="workerHead"><b>'+workerNames[key]+'</b>';
 const el=$('#worker-'+key);
 const durMs=s.timings?.[key]?.end&&s.timings?.[key]?.start?((s.timings[key].end-s.timings[key].start)/1000).toFixed(1)+'s':'';
 if(!res)el.innerHTML=head+'<span class="wBadge waiting">분석 중</span></div><p class="hint">답변 기다리는 중…</p>';
 else if(res.error)el.innerHTML=head+'<span class="wBadge err">오류</span></div><p class="hint" role="alert">'+esc(res.error)+'</p>';
 else{
   const a=res.answer;
   const line=(name,v)=>'<dt>'+name+'</dt><dd>'+esc(v||'확인 필요')+'</dd>';
   el.innerHTML=head+'<span class="wBadge done">완료'+(durMs?' '+durMs:'')+'</span></div><small>'+esc(res.model)+'</small><dl>'+
     line('마감 · 한국 시간',[a.deadline,a.time].filter(Boolean).join(' '))+line('발표 예정',a.announcement)+line('지원 자격',a.eligibility)+
     line('첫 작업',a.suggestion)+line('원문 확인',a.check)+'</dl>'+btn('workerUse','일정 검토',key,'quiet',s.pending?'disabled':'')
 }
 const answers=Object.values(s.results).filter(r=>r.answer).map(r=>r.answer);
 const diff=['deadline','time','announcement'].filter(k=>new Set(answers.map(a=>a[k]).filter(Boolean)).size>1);
 const missing=answers.some(a=>!a.deadline||!a.announcement||!a.time);
 const reason=diff.length?diff.map(k=>({deadline:'마감일',time:'마감 시각',announcement:'발표일'})[k]).join('·')+'이 다릅니다. 원문을 먼저 확인하세요.':
  (missing?'확인되지 않은 날짜나 시각이 있어요. 원문과 대조하세요.':'저장하기 전에 원문과 일정을 대조하세요.');
 $('#workerStatus').textContent=s.pending?s.pending+'곳 답변 대기 중 · '+answers.length+'곳 도착':(answers.length?answers.length+'곳 응답 · '+reason:'도착한 답이 없어요. 각 연결 상태를 확인하세요.');
 $('#workerReset').disabled=!!s.pending;
 for(const b of document.querySelectorAll('#workerGrid [data-a="workerUse"]'))b.disabled=!!s.pending;
 const sum=$('#workerSummary');
 if(sum){
  if(!answers.length){sum.innerHTML='';return}
  const fields=[['deadline','마감일'],['time','마감 시각'],['announcement','발표일']];
  const pills=fields.map(([k,lbl])=>{
   const nonEmpty=answers.map(a=>a[k]).filter(Boolean);
   const uniq=[...new Set(nonEmpty)];
   const unanimous=uniq.length===1&&nonEmpty.length===answers.length;
   const text=!nonEmpty.length?'미확인':uniq.length===1?(answers.length>1&&nonEmpty.length<answers.length?uniq[0]+' ('+nonEmpty.length+'/'+answers.length+' 확인)':uniq[0]):uniq.join(' vs ');
   return '<div class="wDiffPill '+(unanimous?'ok':'warn')+'"><b>'+lbl+'</b><span>'+esc(text)+'</span></div>';
  }).join('');
  const durs=Object.values(s.timings||{}).filter(t=>t.end&&t.start).map(t=>t.end-t.start);
  const seqMs=durs.reduce((a,b)=>a+b,0),wallMs=s.doneAt&&s.startedAt?(s.doneAt-s.startedAt):Math.max(0,...durs);
  const speedup=(durs.length>1&&wallMs>0)?(seqMs/wallMs).toFixed(1)+'x 병렬 단축':'';
  sum.innerHTML='<div class="workerSumBox"><div class="workerSumHead"><b>Summary · 합의 요약</b><span>'+answers.length+'/'+s.keys.length+' 응답'+(speedup?' · '+speedup:'')+'</span></div><div class="wDiffRow">'+pills+'</div></div>';
 }
}
function startWorkers(){
 const s=workerSession;
 if(!s?.ticket||s.results||!currentWorker(s))return;
 const keys=Array.from(document.querySelectorAll('#workerPane input[name="worker"]:checked'),e=>e.value);
 if(!keys.length)return;
 s.keys=keys;s.pending=keys.length;s.results={};s.startedAt=performance.now();s.timings={};showWorkerResults(s);
 for(const provider of keys){
   s.timings[provider]={start:performance.now()};
   requestWorker('/compare',{ticket:s.ticket,provider},provider==='deepseek'?210000:130000)
    .then(data=>{s.results[provider]=data})
    .catch(e=>{s.results[provider]={error:workerProblem(e)}})
    .finally(()=>{s.timings[provider].end=performance.now();s.pending--;if(!s.pending)s.doneAt=performance.now();paintWorker(s,provider)})
 }
}
function reviewWorker(key){
 const s=workerSession;
 const a=s?.results?.[key]?.answer;
 if(!a||s.pending)return;
 const r=draftFor(s.item);
 const next={...r};
 if(!r.deadline&&a.deadline){next.deadline=a.deadline;next.time=a.time}
 if(!r.announcement&&a.announcement)next.announcement=a.announcement;
 recordEditor(next);
 const note=document.createElement('div');note.className='notice';
 note.textContent=workerNames[key]+' 답변 중 비어 있던 날짜만 채웠습니다. 기존 일정과 단계는 유지했어요. 원문을 확인하고 저장하세요.';
 $('#journalForm').prepend(note);
 const link=outLink(s.item.link,'원문 확인');
 note.insertAdjacentHTML('beforeend',' '+link)
}
