'use strict';

// 모집 화면과 달력 사이의 실행 계약. 브라우저 DOM, 저장소, 외부 CLI에 직접 접근하지 않는다.
// reviewers[provider]({category, listings, signal}) -> Promise<Array<{id, decision}>>
// decision: keep | review | drop. 링크, 날짜와 개인 설정은 모델 답변으로 바꾸지 않는다.
const categoryFor=r=>{
 if(r.category&&['hackathon','paper','submission','global','contest','policy'].includes(r.category))return r.category;
 const t=(r.title||'').toLowerCase();
 const explicitEvent=/해커톤|hackathon|공모전|경진대회|아이디어톤|데이터톤|datathon|ideathon/.test(t);
 if(r.sourceKey==='bizinfo'||(!explicitEvent&&/정책|지원\s*사업|창업\s*지원|지원금|보조금|창업기업 모집|지원\s*프로그램/.test(t)))return 'policy';
 if(['evalai'].includes(r.sourceKey)||/논문|학술대회|심포지엄|연구계획서|paper|cvpr|iccv|neurips/i.test(t))return 'paper';
 if(['devpost','devpost2','devfolio','hackclub','daker'].includes(r.sourceKey)||/해커톤|게임잼|데이터톤|아이디어톤|hackathon|datathon|ideathon|game\s*jam|buildathon/i.test(t))return 'hackathon';
 if(/영상|숏폼|필름|포스터|디자인|릴스|노래|작품\s*제출/.test(t))return 'submission';
 if(r.isGlobal)return 'global';
 return 'contest';
};
function createDiscovery({refresh, candidates, commit, reviewers = {}, timeoutMs = 120000}) {
  let active = null;
  const error = code => Object.assign(new Error(code), {code});
  const supported = ['local','codex','claude-code','antigravity'];
  function eligibility(item) {
    if (item.stale) return 'stale';
    if (item.conditional) return 'eligibility';
    if (!item.date || !item.time) return 'missing_time';
    if (item.deadlineKind !== 'registration' && item.deadlineKind !== 'official') return 'unverified';
    return null;
  }
  function asEvent(item) {
    return {
      id: item.calendarId || crypto.randomUUID(), autoSource:item.sourceKey, announcement:item.announcement||'', name:item.title, tag:(item.short || item.title).slice(0,18),
      startDate:item.startDate||"", date:item.date, time:item.time, kind:'마감',
      task:item.deadlineKind === 'registration' ? '참가 접수 마감' : '작품 제출 마감',
      link:item.link, category:item.category||'', attendance:item.attendance||'', place:item.place||'', eligibility:item.eligibility||'',
      note:item.src + ' · ' + item.basis + '\n지원 자격과 최신 공고를 확인하세요.'
    };
  }
  function publicListing(item) {
    return {id:item.id, title:item.title, source:item.src, info:item.info,
      link:item.link, date:item.date, time:item.time};
  }
  function decisionsFor(items, reply) {
    const ids = new Set(items.map(item => item.id));
    const decisions = new Map();
    if (!Array.isArray(reply)) throw error('invalid_reply');
    for (const row of reply) {
      if (!row || !ids.has(row.id) || decisions.has(row.id) ||
          !['keep','review','drop'].includes(row.decision) ||
          Object.keys(row).some(k => k !== 'id' && k !== 'decision')) throw error('invalid_reply');
      decisions.set(row.id, row.decision);
    }
    return decisions;
  }
  async function execute(job, category, provider, mode) {
    const {signal} = job.control;
    signal.throwIfAborted();
    const failedSources = await refresh();
    signal.throwIfAborted();
    const batch = candidates().filter(r => category === 'all' || categoryFor(r) === category);
    const decisions = new Map();
    if (provider !== 'local' && batch.length) {
      job.phase = 'reviewing';
      const listings = batch.map(publicListing);
      const reply = await reviewers[provider]({category, listings, signal});
      signal.throwIfAborted();
      for (const [id,choice] of decisionsFor(batch,reply)) decisions.set(id,choice);
    }

    // 사용자가 검토 중 숨기거나 이미 담은 공고는 제외한다.
    const latest = new Map(candidates().map(r => [r.id,r]));
    const review = [], planned = [], added = [], updated = [];
    for (const before of batch) {
      const item = latest.get(before.id);
      const choice = provider === 'local' ? 'keep' : decisions.get(before.id);
      if (!item || choice === 'drop') continue;
      const changed = ['date','startDate','time','title','link','deadlineKind','info','sourceKey'].some(k => item[k] !== before[k]);
      const reason = changed ? 'changed' : eligibility(item) || (choice !== 'keep' ? 'agent_review' : null);
      if (reason) review.push({...publicListing(item), reason});
      else planned.push(publicListing(item));
    }
    signal.throwIfAborted();
    if (mode === 'calendar' && planned.length) {
      job.phase = 'saving';
      // 한 번의 동기 저장만 허용. 저장 전까지 개인 일정은 불변이다.
      if (commit(planned.map(item => asEvent(latest.get(item.id)))) !== true) throw error('save_failed');
      for(const item of planned)(latest.get(item.id).calendarId ? updated : added).push(item.id);
    }
    return {category, provider, mode, failedSources, planned, review, added, updated};
  }
  function run(input) {
    const {category,provider='local',mode='calendar'} = input || {};
    if (!['hackathon','contest','paper','submission','global','policy','all'].includes(category) || !supported.includes(provider) ||
        !['calendar','preview'].includes(mode)) return Promise.reject(error('invalid_request'));
    if (provider !== 'local' && (!Object.hasOwn(reviewers,provider) || typeof reviewers[provider] !== 'function'))
      return Promise.reject(error('provider_unavailable'));

    const key = [category,provider,mode].join('/');
    if (active) return active.key === key ? active.promise : Promise.reject(error('busy'));
    const job = {key,phase:'collecting',control:new AbortController()};
    const stop = new Promise((_,reject) => job.control.signal.addEventListener('abort',
      () => reject(job.control.signal.reason), {once:true}));
    const timer = setTimeout(() => job.control.abort(error('timeout')),timeoutMs);
    const work = Promise.resolve().then(() => execute(job,category,provider,mode));
    job.promise = Promise.race([work,stop]).finally(() => {
      clearTimeout(timer);
      if (active === job) active=null;
    });
    active=job;
    return job.promise;
  }
  return Object.freeze({
    run,
    status:() => active?.phase || 'idle',
    cancel:() => {
      if (!active || active.phase === 'saving') return false;
      active.control.abort(error('cancelled'));
      return true;
    }
  });
}
if (typeof module !== 'undefined') module.exports = {createDiscovery};
