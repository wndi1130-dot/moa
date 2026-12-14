'use strict';
const ko = new Intl.Collator('ko').compare;
const byDays = (a, b) => (a.item.days - b.item.days) || ko(a.item.title, b.item.title);
const cmp = [
  (a, b) => (b.item.first - a.item.first) || byDays(a, b),
  byDays,
  (a, b) => (b.item.score - a.item.score) || byDays(a, b),
];
function createLookup(build, clock = Date.now) {
  const cache = [null, null];
  let cacheMin = NaN;
  function query(includeCollected, scope, word, sort) {
    const now = clock(), min = Math.floor(now / 60000);
    if (min !== cacheMin) { cache[0] = cache[1] = null; cacheMin = min; }
    const key = includeCollected ? 1 : 0;
    const entry = cache[key] || (cache[key] = {
      base: build(includeCollected).map(item => ({ item, text: [item.title, item.info, item.src, item.place || '', item.eligibility || '', ...item.tags].join(' ').toLowerCase() })),
      sorts: [null, null, null],
    });
    const si = sort === 'new' ? 0 : sort === 'date' ? 1 : 2;
    const list = entry.sorts[si] || (entry.sorts[si] = entry.base.slice().sort(cmp[si]));
    const hasWord = word !== '';
    if (!scope && !hasWord) { const out = new Array(list.length); for (let k = 0; k < list.length; k++) out[k] = list[k].item; return out; }
    const mode = !scope ? 0 : scope === '국내' ? 1 : scope === '해외' ? 2 : scope === '새 공고' ? 3 : scope === '원격' ? 4 : scope === '오프라인' ? 5 : 6;
    const out = [];
    for (let k = 0; k < list.length; k++) {
      const e = list[k], i = e.item;
      const isGlobal = !!i.isGlobal || i.src.startsWith('Devpost') || i.src.startsWith('Devfolio') || i.src.startsWith('EvalAI') || i.src.startsWith('Hack Club');
      const ok = mode === 0 || (mode === 1 ? !isGlobal : mode === 2 ? isGlobal : mode === 3 ? now - i.first < 864e5 : mode === 4 ? ['remote','hybrid'].includes(i.attendance) : mode === 5 ? ['onsite','hybrid'].includes(i.attendance) : false) || i.tags.includes(scope);
      if (ok && (!hasWord || e.text.includes(word))) out.push(i);
    }
    return out;
  }
  return { query, invalidate() { cache[0] = cache[1] = null; cacheMin = NaN; } };
}
if (typeof module !== 'undefined') module.exports = { createLookup };
