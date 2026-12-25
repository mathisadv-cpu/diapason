'use strict';
/* ---------- Comparer : vitesse et intelligence ---------- */
const cmp = { gpu: '', usage: 'equilibre', balance: 50, all: false, minQ: 0, minS: 0 };
const cmpSel = new Set();
const MAX_SEL = 4;
let cmpData = { gpu: null, picks: [] }, cmpRun = 0, plotPts = [];
const WORDS = 300, answerTime = p => WORDS / 0.75 / p.tps;
const secs = s => s < 1 ? 'moins d\'1 s' : s < 90 ? nf(s) + ' s' : nf(s / 60) + ' min';
const cmpKey = p => cmp.all ? p.id + '|' + p.quant : p.id;
const quantName = p => p.quant.replace('UD-', '');
const cmpShown = () => cmpData.picks.filter(p => p.quality >= cmp.minQ && p.tps >= cmp.minS);
const balanceText = b => b <= 15 ? "L'intelligence d'abord, même si la réponse est lente" : b < 45 ? "Plutôt l'intelligence" : b <= 55 ? "Autant l'une que l'autre" : b < 85 ? 'Plutôt la vitesse' : "La vitesse d'abord, même si l'IA est moins fine";

function renderCompare() {
  Object.assign(cmp, store.get('cmp'));
  const groups = [['NVIDIA', HW.nvidia], ['AMD', HW.amd], ['Intel', HW.intel]];
  $('#compare').innerHTML = `<div class="head"><h1>Comparer vitesse et intelligence</h1>
    <p>Une petite IA répond vite, une grosse répond mieux. Placez le curseur selon ce qui compte pour vous.</p></div>
    <div class="controls" id="cmp-form">
      <label class="field">Carte graphique<select name="gpu">${options([['', `Mon PC${my.gpu ? ' : ' + my.gpu : ''}`]], cmp.gpu)}${groups.map(([n, l]) => `<optgroup label="${n}">${options(l.map(g => [g.name, g.name]), cmp.gpu)}</optgroup>`).join('')}</select></label>
      <label class="field">Usage<select name="usage">${options(USES.filter(u => u[0] !== '3d').map(u => [u[0], u[1]]), cmp.usage)}</select></label>
      <label class="field">Vitesse minimale<select name="minS">${options([[0, 'Aucune'], ...[10, 20, 40, 80, 150].map(n => [n, n + ' jetons/s'])], cmp.minS)}</select></label>
      <label class="field">Intelligence minimale<select name="minQ">${options([[0, 'Aucune'], ...[40, 50, 60, 70, 80].map(n => [n, n + ' / 100'])], cmp.minQ)}</select></label>
      <label class="check"><input type="checkbox" name="all"${cmp.all ? ' checked' : ''}>Détailler chaque version compressée</label></div>
    <article class="hero balance"><div class="slider"><label for="balance">Intelligence</label><input type="range" id="balance" min="0" max="100" step="5" value="${cmp.balance}" aria-label="Entre intelligence et vitesse"><label for="balance">Vitesse</label></div>
      <p class="why" id="balance-text"></p><div id="cmp-top" aria-live="polite"></div></article>
    <figure class="plot"><figcaption><h2>Toutes les IA d'un coup d'œil</h2><p class="note">En haut, les plus intelligentes. À droite, les plus rapides. Cliquez sur un point pour l'ajouter au face-à-face.</p>
      <div class="legend"><span class="k top">Conseillée à ce réglage</span><span class="k front">Aucune autre n'est à la fois plus rapide et plus intelligente</span><span class="k rest">Les autres</span></div></figcaption><div id="plot"></div></figure>
    <div id="cmp-side"></div>
    <div><div class="head"><h2>Classement</h2><p id="cmp-count"></p></div><div class="wrap" id="cmp-table"></div></div>
    <p class="note">La note globale réunit l'intelligence et la vitesse selon le curseur : c'est elle qui désigne l'IA conseillée.</p>
    <p class="note">RAM, processeur et stockage : ceux de l'écran Mon PC (${go(my.ram_gb)} de ${esc(my.ram_type)}). Vitesses estimées, à ±50 % près. Le temps de réponse vaut pour ${WORDS} mots : certaines IA réfléchissent avant de répondre, ce qui ajoute de l'attente. L'intelligence est une note indicative, inspirée de tests publics et réduite selon la compression.</p>`;
  return loadCompare();
}
async function loadCompare() {
  const run = ++cmpRun;
  $('#balance-text').textContent = balanceText(cmp.balance) + '.';
  $('#balance').setAttribute('aria-valuetext', balanceText(cmp.balance));
  const config = { ...my, balance: cmp.balance / 100 };
  if (cmp.gpu) { config.gpu = cmp.gpu; config.gpu_vram = null; }
  const data = await invoke('compare', { config, usage: cmp.usage, all: cmp.all });
  if (run !== cmpRun) return;
  cmpData = data; store.set('cmp', cmp);
  drawCompare();
}
function drawCompare() {
  const list = cmpShown(), top = list[0];
  $('#cmp-top').innerHTML = top ? `<h2>${esc(top.name)}</h2><p class="why">${esc(top.summary)}</p>
    <div class="facts"><div><b>${speed(top)}</b><span>vitesse estimée</span></div><div><b>${nf(top.quality)} / 100</b><span>intelligence</span></div><div><b>${secs(answerTime(top))}</b><span>pour ${WORDS} mots</span></div><div><b>${go(top.download_gb)}</b><span>à télécharger, ${esc(quantName(top))}</span></div></div>
    <div class="actions"><button class="btn main" data-url="${esc(top.url)}">Télécharger ${esc(top.name)}</button></div>${cmp.usage === 'jarvis' ? jarvisGuide(top) : ''}` : '<p>Aucune IA ne remplit ces conditions. Baissez la vitesse ou l\'intelligence minimale.</p>';
  $('#cmp-count').textContent = `${nf(list.length)} ${cmp.all ? 'versions' : 'IA'} sur ${nf(cmpData.picks.length)}. Cliquez sur un titre de colonne pour trier, cochez jusqu'à ${MAX_SEL} IA pour les mettre face à face.`;
  drawPlot(); drawSide(); drawCmpTable();
}
function drawCmpTable() {
  const list = cmpShown(), l = sorted('cmp', list, PICK_COLS);
  $('#cmp-table').innerHTML = `<table><thead><tr><th></th>${th('cmp', 'name')}${th('cmp', 'tps')}${th('cmp', 'time')}${th('cmp', 'quality')}${th('cmp', 'score')}${th('cmp', 'place')}${th('cmp', 'size')}<th></th></tr></thead><tbody>${l.map(p => {
    const k = cmpKey(p), on = cmpSel.has(k);
    return `<tr><td><input type="checkbox" class="pick" data-pick="${esc(k)}" aria-label="Comparer ${esc(p.name)} ${esc(quantName(p))}"${on ? ' checked' : cmpSel.size >= MAX_SEL ? ' disabled' : ''}></td><td><strong>${esc(p.name)}</strong><small>${esc(p.publisher)}, ${esc(quantName(p))}</small></td><td class="n">${speed(p)}</td><td class="n">${secs(answerTime(p))}</td><td class="n">${nf(p.quality)}</td><td class="n">${nf(p.score)}</td><td>${place(p)}</td><td class="n">${go(p.download_gb)}</td><td><button class="link" data-url="${esc(p.url)}">Télécharger</button></td></tr>`; }).join('') || '<tr><td colspan="9">Aucune IA ne remplit ces conditions.</td></tr>'}</tbody></table>`;
}
function drawSide() {
  const l = cmpData.picks.filter(p => cmpSel.has(cmpKey(p)));
  if (!l.length) { $('#cmp-side').innerHTML = ''; return; }
  const row = (name, val, show, best, bar) => {
    const v = l.map(val), b = best && l.length > 1 ? Math[best](...v) : null, m = Math.max(...v);
    return `<tr><th scope="row">${name}</th>${l.map((p, i) => `<td${b !== null && v[i] === b ? ' class="best"' : ''}>${show(p)}${bar ? `<div class="bar"><i class="g" style="width:${v[i] / (bar === 'max' ? m : bar) * 100}%"></i></div>` : ''}</td>`).join('')}</tr>`;
  };
  $('#cmp-side').innerHTML = `<div class="head"><h2>Face à face</h2><p>${l.length > 1 ? 'En gras, la meilleure valeur de chaque ligne.' : 'Cochez une deuxième IA pour comparer.'} <button class="link" id="cmp-clear">Tout décocher</button></p></div>
    <div class="wrap"><table class="side-by"><thead><tr><th></th>${l.map(p => `<th scope="col">${esc(p.name)}</th>`).join('')}</tr></thead><tbody>
    ${row('Vitesse', p => p.tps, speed, 'max', 'max')}${row('Intelligence', p => p.quality, p => nf(p.quality) + ' / 100', 'max', 100)}
    ${row(`Réponse de ${WORDS} mots`, p => p.tps, p => secs(answerTime(p)), 'max')}${row('À télécharger', p => p.download_gb, p => go(p.download_gb), 'min')}
    ${row('Mémoire de la carte', p => p.vram_gb, p => go(p.vram_gb))}${row('RAM utilisée', p => p.ram_gb, p => go(p.ram_gb))}${row('Où elle tourne', () => 0, place)}${row('Compression', () => 0, p => esc(quantName(p)))}${row('Lit les images', () => 0, p => p.vision ? 'Oui' : 'Non')}
    ${row('', () => 0, p => `<button class="link" data-url="${esc(p.url)}">Télécharger</button>`)}</tbody></table></div>`;
}
function drawPlot() {
  const list = cmpShown(), box = $('#plot'), W = box.clientWidth, H = 380, L = 46, R = 24, T = 34, B = 46;
  plotPts = [];
  if (!list.length || W < 200) { box.innerHTML = ''; return; }
  // Échelle logarithmique : passer de 5 à 10 jetons/s se ressent autant que de 50 à 100.
  const sp = list.map(p => p.tps), qs = list.map(p => p.quality);
  const x0 = Math.log(Math.min(...sp) * 0.8), x1 = Math.log(Math.max(...sp) * 1.25);
  const y0 = Math.max(0, Math.floor((Math.min(...qs) - 4) / 10) * 10), y1 = Math.min(100, Math.ceil((Math.max(...qs) + 3) / 10) * 10);
  const X = v => L + (Math.log(v) - x0) / (x1 - x0) * (W - L - R), Y = v => H - B - (v - y0) / (y1 - y0) * (H - T - B);
  plotPts = list.map((p, i) => ({ p, x: X(p.tps), y: Y(p.quality), top: i === 0, front: !list.some(o => o.tps >= p.tps && o.quality >= p.quality && (o.tps > p.tps || o.quality > p.quality)) }));
  const xt = [0.1, 0.2, 0.5, 1, 2, 5, 10, 20, 50, 100, 200, 500, 1000].filter(v => Math.log(v) >= x0 && Math.log(v) <= x1), yt = []; for (let v = y0; v <= y1; v += 10) yt.push(v);
  const line = plotPts.filter(d => d.front).sort((a, b) => a.x - b.x);
  // Étiquettes : la conseillée puis la ligne de tête, seulement là où il y a la place.
  const taken = plotPts.map(d => [d.x - 6, d.y - 6, d.x + 6, d.y + 6]), named = new Set();
  const labels = [...plotPts.filter(d => d.top), ...line.filter(d => !d.top)].map(d => {
    if (named.has(d.p.id)) return '';
    const w = d.p.name.length * 7 + 4;
    for (const [x, y, a] of [[d.x + 11, d.y + 4, 'start'], [d.x, d.y - 12, 'middle'], [d.x - 11, d.y + 4, 'end'], [d.x, d.y + 21, 'middle']]) {
      const l = a === 'start' ? x : a === 'end' ? x - w : x - w / 2, r = [l, y - 12, l + w, y + 4];
      if (r[0] < L || r[2] > W || r[1] < 0 || r[3] > H - B || taken.some(t => r[0] < t[2] && r[2] > t[0] && r[1] < t[3] && r[3] > t[1])) continue;
      taken.push(r); named.add(d.p.id);
      return `<text x="${x}" y="${y}" text-anchor="${a}" class="${d.top ? 'lab top' : 'lab'}">${esc(d.p.name)}</text>`;
    }
    return '';
  }).join('');
  const dot = d => `<circle cx="${d.x}" cy="${d.y}" r="${d.top ? 8 : 5}" class="${d.top ? 'top' : d.front ? 'front' : 'rest'}"/>${cmpSel.has(cmpKey(d.p)) ? `<circle cx="${d.x}" cy="${d.y}" r="${d.top ? 12 : 9}" class="sel"/>` : ''}`;
  box.innerHTML = `<svg width="${W}" height="${H}" role="img" aria-label="Nuage de points : vitesse en abscisse, intelligence en ordonnée. Le tableau plus bas donne les mêmes valeurs.">
    ${yt.map(v => `<line class="grid" x1="${L}" x2="${W - R}" y1="${Y(v)}" y2="${Y(v)}"/><text class="tick" x="${L - 8}" y="${Y(v) + 4}" text-anchor="end">${v}</text>`).join('')}
    ${xt.map(v => `<text class="tick" x="${X(v)}" y="${H - B + 18}" text-anchor="middle">${nf(v, 1)}</text>`).join('')}
    <text class="tick" x="${W - R}" y="${H - 6}" text-anchor="end">Vitesse, en jetons/s</text><text class="tick" x="${L}" y="14">Intelligence, sur 100</text>
    <polyline class="frontier" points="${line.map(d => d.x + ',' + d.y).join(' ')}"/>
    ${[...plotPts].sort((a, b) => a.top - b.top || a.front - b.front).map(dot).join('')}${labels}</svg><div class="tip" hidden></div>`;
}
function nearest(e) {
  const r = $('#plot').getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top;
  let best = null, bd = 26;
  for (const d of plotPts) { const k = Math.hypot(d.x - x, d.y - y); if (k < bd) { bd = k; best = d; } }
  return best;
}
function togglePick(k) {
  if (cmpSel.has(k)) cmpSel.delete(k); else if (cmpSel.size < MAX_SEL) cmpSel.add(k); else return;
  drawPlot(); drawSide(); drawCmpTable();
}
document.addEventListener('mousemove', e => {
  const tip = $('#plot .tip'); if (!tip) return;
  const d = e.target.closest('#plot') && nearest(e);
  tip.hidden = !d; $('#plot').style.cursor = d ? 'pointer' : '';
  if (!d) return;
  tip.innerHTML = `<b>${esc(d.p.name)}</b><span>${speed(d.p)}, ${secs(answerTime(d.p))} pour ${WORDS} mots</span><span>Intelligence ${nf(d.p.quality)} / 100</span><span>${esc(quantName(d.p))}, ${go(d.p.download_gb)}</span>`;
  const w = $('#plot').clientWidth;
  tip.style.left = Math.max(0, Math.min(w - tip.offsetWidth, d.x + 16 + tip.offsetWidth > w ? d.x - 16 - tip.offsetWidth : d.x + 16)) + 'px';
  tip.style.top = Math.max(0, d.y - tip.offsetHeight / 2) + 'px';
});
document.addEventListener('click', e => {
  if (e.target.id === 'cmp-clear') { cmpSel.clear(); drawPlot(); drawSide(); drawCmpTable(); }
  else if (e.target.closest('#plot')) { const d = nearest(e); if (d) togglePick(cmpKey(d.p)); }
});
document.addEventListener('input', e => { if (e.target.id === 'balance') { cmp.balance = +e.target.value; loadCompare(); } });
document.addEventListener('change', e => {
  const t = e.target;
  if (t.dataset.pick) { const k = t.dataset.pick; togglePick(k); $$('.pick').find(x => x.dataset.pick === k)?.focus(); return; }
  if (!t.closest('#cmp-form')) return;
  if (t.name === 'all') cmpSel.clear();
  cmp[t.name] = t.type === 'checkbox' ? t.checked : t.name.startsWith('min') ? +t.value : t.value;
  if (t.name.startsWith('min')) { store.set('cmp', cmp); drawCompare(); } else loadCompare();
});
let plotTimer; addEventListener('resize', () => { clearTimeout(plotTimer); plotTimer = setTimeout(() => { if (!$('#compare').hidden) drawPlot(); }, 120); });
