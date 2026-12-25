'use strict';
const { invoke } = window.__TAURI__.core;
const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => [...r.querySelectorAll(s)];
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const nf = (n, d = 0) => Number(n).toLocaleString('fr-FR', { maximumFractionDigits: d });
const go = n => nf(n, n < 10 ? 1 : 0) + ' Go';

const USES = [['equilibre', 'Équilibrée', 'Capable de tout faire'], ['chat', 'Discussion', 'Parler comme avec ChatGPT'], ['code', 'Code', 'Programmer, corriger, expliquer'],
  ['3d', 'Modélisation 3D', 'Créer des objets 3D'], ['taches', 'Tâches internes', 'Résumer, trier, extraire, automatiser'],
  ['jarvis', 'OpenJarvis', 'Faire tourner l\'assistant personnel OpenJarvis, qui enchaîne des actions avec des outils']];
const PLACES = { gpu: ['Carte graphique', '--gpu'], mixte: ['Carte + RAM', '--ram'], cpu: ['Processeur + RAM', '--ram'], disque: ['Carte + RAM + NVMe', '--disk'] };
const RAMS = [4, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256];
const DEFAULT_CPU = { DDR5: 'r5-am5', DDR4: 'r5-am4', DDR3: 'i5-4' };

let HW, PC, catalog, pcUse = 'equilibre', openRow = null;
let my = null;
const bench = { ram_gb: 32, ram_type: 'DDR5', cpu_id: 'r5-am5', storage: 'nvme4', stream: false, usage: 'equilibre', laptop: false };
const store = { get: k => { try { return JSON.parse(localStorage.getItem(k)); } catch { return null; } }, set: (k, v) => localStorage.setItem(k, JSON.stringify(v)) };

const options = (list, sel) => list.map(([v, t]) => `<option value="${esc(v)}"${String(v) === String(sel) ? ' selected' : ''}>${esc(t)}</option>`).join('');
const ramOptions = v => options([...new Set([...RAMS, Math.round(v)])].sort((a, b) => a - b).map(n => [n, n + ' Go']), Math.round(v));
const cpuOptions = (type, sel, extra) => (extra ? options([['', extra]], sel ?? '') : '') + options(HW.cpus.filter(c => c.ram.includes(type)).map(c => [c.id, c.name]), sel);
const storageOptions = sel => options(HW.storages.map(s => [s.id, s.name]), sel);
const isNvme = id => HW.storages.find(s => s.id === id)?.nvme;

function diskText(p, storage) {
  const name = HW.storages.find(s => s.id === storage)?.name ?? '';
  const short = name.startsWith('NVMe') ? 'NVMe' : storage === 'hdd' ? 'HDD' : 'SSD';
  const load = p.load_s < 60 ? nf(Math.max(1, p.load_s)) + ' s' : nf(p.load_s / 60) + ' min';
  if (p.disk_role === 'continu') return [`${short} utilisé en continu`, `${go(p.disk_gb)} lus pendant la réponse`];
  if (p.disk_role === 'engram') return [`${short} utilisé en continu`, `${go(p.disk_gb)} de table annexe, sans ralentir`];
  return ['Au démarrage seulement', `chargement en ${load} environ`];
}
const commands = p => `<div class="cmds">
  <div class="cmd"><span>llama.cpp</span><code>${esc(p.cmd_llama)}</code><button class="btn" data-copy="${esc(p.cmd_llama)}">Copier</button></div>
  ${p.cmd_ollama ? `<div class="cmd"><span>Ollama</span><code>${esc(p.cmd_ollama)}</code><button class="btn" data-copy="${esc(p.cmd_ollama)}">Copier</button></div>` : ''}</div>`;
/** Mode d'emploi pour brancher le modèle conseillé sur OpenJarvis. Sans version Ollama, on passe par llama.cpp. */
function jarvisGuide(p) {
  const id = p.cmd_ollama?.replace('ollama run ', ''), ctx = p.context_k * 1024;
  const steps = id ? [['Télécharger', `ollama pull ${id}`], ['Lancer', `jarvis chat -e ollama -m ${id} --num-ctx ${ctx}`]]
    : [['Démarrer', p.cmd_llama], ['Lancer', `jarvis chat -e llamacpp -m ${p.cmd_llama.split(' ')[2]}`]];
  return `<div class="jarvis"><h3>Utiliser ${esc(p.name)} dans OpenJarvis</h3>
    <p>Installez <button class="link" data-url="https://github.com/open-jarvis/OpenJarvis#installation">OpenJarvis</button>${id ? '' : ' et <button class="link" data-url="https://github.com/ggml-org/llama.cpp/releases">llama.cpp</button>'}, puis lancez ces deux commandes${id ? '' : ', chacune dans son terminal'}.</p>
    <div class="cmds">${steps.map(([n, c]) => `<div class="cmd"><span>${n}</span><code>${esc(c)}</code><button class="btn" data-copy="${esc(c)}">Copier</button></div>`).join('')}</div>
    <p class="note">${p.openjarvis ? `Modèle testé dans l'étude OpenJarvis de Stanford : ${nf(p.openjarvis, 1)} % en moyenne sur 8 tests d'agents, avant compression.` : "Ce modèle n'est pas dans l'étude OpenJarvis de Stanford : sa note est estimée d'après ses résultats en tâches, code et usage général."}</p></div>`;
}
const place = p => `<span class="place" style="--c:var(${PLACES[p.place][1]})">${PLACES[p.place][0]}</span>`;
const speed = p => p.tps < 6 ? `<span style="color:var(--bad)">${nf(p.tps, 1)} jetons/s</span>` : `${nf(p.tps)} jetons/s`;

function gauges(p, vram, ram, storage) {
  const [a, b] = diskText(p, storage);
  const bar = (v, max, c) => `<div class="bar"><i class="${c}" style="width:${max ? Math.min(100, v / max * 100) : 0}%"></i></div>`;
  return `<div class="mem">
    <div><span>Carte graphique</span>${bar(p.vram_gb, vram, 'g')}<small>${vram ? `${go(p.vram_gb)} sur ${go(vram)}` : 'Pas de carte dédiée'}</small></div>
    <div><span>RAM</span>${bar(p.ram_gb, ram, 'r')}<small>${go(p.ram_gb)} sur ${go(ram)}</small></div>
    <div><span>Stockage</span>${bar(p.disk_gb, p.download_gb, 'd')}<small>${a}, ${b}</small></div></div>`;
}

/* ---------- Priorité et tri ---------- */
const PRIOS = [[0.1, 'Intelligence'], [0.5, 'Équilibre'], [0.9, 'Vitesse']];
const prio = { pc: 0.5, gpu: 0.5 };
const prioHtml = id => `<div class="field">Priorité<div class="seg" role="group" aria-label="Priorité">${PRIOS.map(([v, n]) => `<button data-prio="${id}:${v}" aria-pressed="${prio[id] === v}">${n}</button>`).join('')}</div></div>`;

const PLACE_ORDER = ['gpu', 'mixte', 'disque', 'cpu'];
/** clé : [titre, valeur à trier, premier sens (1 = croissant), colonne de nombres] */
const PICK_COLS = {
  rank: ['Rang', p => p.rank, 1, 1], name: ['IA', p => p.name, 1], quality: ['Intelligence', p => p.quality, -1, 1], tps: ['Vitesse', p => p.tps, -1, 1],
  time: ['300 mots en', p => 1 / p.tps, 1, 1], score: ['Note globale', p => p.score, -1, 1], place: ['Où elle tourne', p => PLACE_ORDER.indexOf(p.place), 1],
  disk: ['Stockage', p => p.disk_role, 1], size: ['Taille', p => p.download_gb, 1, 1],
};
const PICK3_COLS = { rank: ['Rang', p => p.rank, 1, 1], name: ['IA', p => p.name, 1], mode: ['Mode', p => p.mode, 1], output: ['Résultat', p => p.output, 1], vram: ['VRAM demandée', p => p.vram_need, 1, 1] };
const rowCol = (k, title) => { const [n, f, d, num] = PICK_COLS[k]; return [title ?? n, r => r.picks[0] && f(r.picks[0]), d, num]; };
const GPU_COLS = { card: ['Carte', r => r.gpu.name, 1], vram: ['VRAM', r => r.gpu.vram, -1, 1], name: rowCol('name', 'IA conseillée'), tps: rowCol('tps'), quality: rowCol('quality'), place: rowCol('place'), disk: rowCol('disk'),
  gen: ['Générateur 3D conseillé', r => r.trois_d[0]?.name, 1], mode: ['Mode', r => r.trois_d[0]?.mode, 1], coder: ['Pour scripter Blender', r => r.picks[0]?.name, 1] };
const TABLES = { pc: PICK_COLS, pc3: PICK3_COLS, gpu: GPU_COLS, gpu3: GPU_COLS, cmp: PICK_COLS };
const sorts = { cmp: { k: 'tps', d: -1 } };
function th(table, k) {
  const [title, , , num] = TABLES[table][k], s = sorts[table], on = s?.k === k;
  return `<th class="s${num ? ' n' : ''}"${on ? ` aria-sort="${s.d > 0 ? 'ascending' : 'descending'}"` : ''}><button data-sort="${table}:${k}" title="Trier">${title}</button></th>`;
}
function sorted(table, list, cols) {
  const s = sorts[table]; if (!s) return list;
  const f = cols[s.k][1];
  return [...list].sort((a, b) => {
    const x = f(a), y = f(b);
    if (x == null || y == null) return (x == null) - (y == null); // sans valeur : toujours à la fin
    return s.d * (typeof x === 'string' ? x.localeCompare(y, 'fr', { numeric: true }) : x - y);
  });
}
/** Premier clic : sens naturel. Deuxième : inverse. Troisième : ordre d'origine. */
function clickSort(key) {
  const [table, k] = key.split(':'), first = TABLES[table][k][2], s = sorts[table];
  sorts[table] = s?.k !== k ? { k, d: first } : s.d === first ? { k, d: -first } : null;
  if (table === 'cmp') drawCmpTable(); else if (table.startsWith('gpu')) drawRows(); else drawRank();
  $(`[data-sort="${key}"]`)?.focus();
}

/* ---------- Mon PC ---------- */
function pcControls() {
  const groups = [['NVIDIA', HW.nvidia], ['AMD', HW.amd], ['Intel', HW.intel]];
  const known = groups.some(([, l]) => l.some(g => g.name === my.gpu));
  return `<div class="controls" id="pc-form">
    <label class="field">Carte graphique<select name="gpu"><option value="">Aucune ou intégrée</option>
      ${my.gpu && !known ? options([[my.gpu, my.gpu]], my.gpu) : ''}
      ${groups.map(([n, l]) => `<optgroup label="${n}">${options(l.map(g => [g.name, g.name]), my.gpu)}</optgroup>`).join('')}</select></label>
    <label class="field">RAM<select name="ram_gb">${ramOptions(my.ram_gb)}</select></label>
    <label class="field">Type<select name="ram_type">${options(['DDR5', 'DDR4', 'DDR3'].map(x => [x, x]), my.ram_type)}</select></label>
    <label class="field">Processeur<select name="cpu_id">${cpuOptions(my.ram_type, my.cpu_id, PC.cpu_id ? '' : PC.cpu_name || 'Autre processeur')}</select></label>
    <label class="field">Stockage<select name="storage">${storageOptions(my.storage)}</select></label>
    <label class="check"><input type="checkbox" name="stream"${my.stream ? ' checked' : ''}${isNvme(my.storage) ? '' : ' disabled'}>Autoriser le NVMe à compléter la RAM</label>
    ${prioHtml('pc')}
    <button class="btn" id="redetect">Relire mon PC</button></div>
    ${PC.disks.length ? `<p class="note">Disques trouvés : ${esc(PC.disks.join(', '))}.${PC.storage === 'nvme4' ? ' Windows n\'indique pas la génération du NVMe : PCIe 4.0 est supposé, corrigez si besoin.' : ''}</p>` : ''}`;
}

let adviceRun = 0, advice;
async function renderPc() {
  const run = ++adviceRun;
  const a = await invoke('advise', { config: { ...my, balance: prio.pc } });
  if (run !== adviceRun) return;
  advice = a;
  store.set('pc', { my, sig: JSON.stringify(fromPc()) });
  const top = a.equilibre[0], vram = a.gpu?.vram ?? 0;
  const chosen = PC.gpus.length > 1 ? ` ${PC.gpus.length} cartes trouvées, la plus puissante est retenue.` : '';
  $('#pc').innerHTML = `<div class="head"><h1>La meilleure IA pour votre PC</h1>
    <p>Configuration lue automatiquement.${chosen} Corrigez une valeur si besoin, le classement se refait aussitôt.</p></div>
    ${pcControls()}
    ${top ? `<article class="hero"><div><h2>${esc(top.name)}</h2><p class="why">${esc(top.summary)}</p></div>
      <div class="facts"><div><b>${speed(top)}</b><span>vitesse estimée</span></div><div><b>${go(top.download_gb)}</b><span>à télécharger</span></div>
        <div><b>${esc(top.quant.replace('UD-', ''))}</b><span>compression choisie</span></div><div><b>${nf(top.quality)} / 100</b><span>intelligence, usage équilibré</span></div></div>
      ${gauges(top, vram, my.ram_gb, my.storage)}
      <div class="actions"><button class="btn main" data-url="${esc(top.url)}">Télécharger ${esc(top.name)}</button><button class="btn" data-url="${esc(top.page)}">Fiche de l'éditeur</button></div>
      <details><summary>Comment l'installer</summary><p>Le plus simple : installez <button class="link" data-url="https://lmstudio.ai/">LM Studio</button>, cherchez « ${esc(top.name)} » et prenez la version ${esc(top.quant)}.</p>
        <p>En ligne de commande, avec <button class="link" data-url="https://github.com/ggml-org/llama.cpp/releases">llama.cpp</button> ou <button class="link" data-url="https://ollama.com/download">Ollama</button> à jour :</p><br>${commands(top)}</details></article>` : '<p>Aucun modèle ne tient dans cette configuration.</p>'}
    <div class="uses">${USES.map(([id, n, d]) => { const p = a[id === '3d' ? 'trois_d' : id][0];
      return `<button class="use" data-use="${id}" aria-pressed="${id === pcUse}"><span>${n}</span><b>${esc(p?.name ?? 'Pas assez de mémoire')}</b><span>${p ? (id === '3d' ? esc(p.mode) : speed(p)) : d}</span></button>`; }).join('')}</div>
    <div class="head"><h2>Classement : ${pcUse === 'jarvis' ? 'OpenJarvis' : USES.find(u => u[0] === pcUse)[1].toLowerCase()}</h2><p>${USES.find(u => u[0] === pcUse)[2]}.</p></div>
    ${pcUse === 'jarvis' && a.jarvis[0] ? jarvisGuide(a.jarvis[0]) : ''}
    <div id="pc-rank"></div>
    <p class="note">La note globale réunit l'intelligence et la vitesse, selon la priorité choisie : c'est elle qui fait le classement.</p>
    <p class="note">Les vitesses sont des estimations calculées depuis les caractéristiques du matériel, à ±50 % près. Un jeton vaut environ trois quarts de mot : dès 10 jetons/s, la réponse arrive plus vite qu'on ne lit. L'intelligence est une note indicative inspirée de tests publics.</p>`;
  drawRank();
}
function drawRank() {
  const list = advice[pcUse === '3d' ? 'trois_d' : pcUse].map((p, i) => ({ ...p, rank: i + 1 }));
  $('#pc-rank').innerHTML = pcUse === '3d' ? table3d(sorted('pc3', list, PICK3_COLS), advice.code[0]) : tableText(sorted('pc', list, PICK_COLS));
}
const tableText = l => `<div class="wrap"><table><thead><tr>${['rank', 'name', 'quality', 'tps', 'score', 'place', 'disk', 'size'].map(k => th('pc', k)).join('')}<th></th></tr></thead><tbody>
  ${l.map(p => `<tr><td class="n">${p.rank}</td><td><strong>${esc(p.name)}</strong><small>${esc(p.publisher)}, ${esc(p.quant.replace('UD-', ''))}, licence ${esc(p.license)}</small></td><td class="n">${nf(p.quality)}</td><td class="n">${speed(p)}</td><td class="n">${nf(p.score)}</td><td>${place(p)}</td><td>${diskText(p, my.storage)[0]}</td><td class="n">${go(p.download_gb)}</td><td><button class="link" data-url="${esc(p.url)}">Télécharger</button></td></tr>`).join('')}</tbody></table></div>`;
const table3d = (l, coder) => `<div class="wrap"><table><thead><tr>${['rank', 'name', 'mode', 'output', 'vram'].map(k => th('pc3', k)).join('')}<th></th></tr></thead><tbody>
  ${l.length ? l.map(p => `<tr><td class="n">${p.rank}</td><td><strong>${esc(p.name)}</strong><small>${esc(p.note)}</small></td><td>${esc(p.mode)}</td><td>${esc(p.output)}</td><td class="n">${p.vram_need ? go(p.vram_need) : 'aucune'}</td><td><button class="link" data-url="${esc(p.url)}">Télécharger</button></td></tr>`).join('') : '<tr><td colspan="6">Aucun générateur 3D ne tient dans cette configuration.</td></tr>'}</tbody></table></div>
  ${coder ? `<p class="note">Ces IA partent d'une image et créent un objet. Pour écrire des scripts Blender ou OpenSCAD, prenez plutôt ${esc(coder.name)} : <button class="link" data-url="${esc(coder.url)}">télécharger</button>.</p>` : ''}`;

/* ---------- NVIDIA / AMD ---------- */
let vendor = 'nvidia', tableRun = 0, rows = [];
async function renderGpu() {
  const run = ++tableRun, nv = vendor === 'nvidia';
  const cfg = { gpu: null, gpu_vram: null, ram_gb: bench.ram_gb, ram_type: bench.ram_type, ram_mts: null, ram_sticks: null, cpu_id: bench.cpu_id, cpu_name: null, cores: null, storage: bench.storage, stream: bench.stream, balance: prio.gpu };
  const data = await invoke('gpu_table', { vendor, usage: bench.usage, config: cfg });
  if (run !== tableRun) return;
  rows = data; store.set('bench', bench);
  $('#gpu').innerHTML = `<div class="head"><h1>Cartes ${nv ? 'NVIDIA, de la RTX 5090 à la GT 1030' : 'AMD, de la RX 9070 XT à la RX 550'}</h1>
    <p>Réglez le reste du PC : chaque carte reçoit l'IA qui lui convient le mieux avec cette RAM, ce processeur et ce stockage.</p></div>
    <div class="controls" id="bench-form">
      <label class="field">Type de RAM<select name="ram_type">${options(['DDR5', 'DDR4', 'DDR3'].map(x => [x, x]), bench.ram_type)}</select></label>
      <label class="field">Quantité<select name="ram_gb">${ramOptions(bench.ram_gb)}</select></label>
      <label class="field">Processeur<select name="cpu_id">${cpuOptions(bench.ram_type, bench.cpu_id)}</select></label>
      <label class="field">Stockage<select name="storage">${storageOptions(bench.storage)}</select></label>
      <label class="check"><input type="checkbox" name="stream"${bench.stream ? ' checked' : ''}${isNvme(bench.storage) ? '' : ' disabled'}>Autoriser le NVMe à compléter la RAM</label>
      ${prioHtml('gpu')}
      <label class="check"><input type="checkbox" name="laptop"${bench.laptop ? ' checked' : ''}>Afficher les cartes de portables</label></div>
    <div class="tabs" role="tablist">${USES.map(([id, n]) => `<button role="tab" data-tab="${id}" aria-selected="${id === bench.usage}">${n}</button>`).join('')}</div>
    <div class="wrap"><table id="gpu-table"></table></div>
    <p class="note">${bench.usage === '3d' ? (nv ? 'La VRAM demandée est celle publiée par chaque éditeur.' : "Sur AMD, ces générateurs passent par ComfyUI avec ROCm. La texture, qui exige CUDA, n'est pas proposée.") : 'Vitesses estimées, à ±50 % près. Cliquez sur un titre de colonne pour trier, sur une carte pour voir les autres choix et les commandes.'}
    ${bench.storage === 'hdd' ? ' Un disque dur ne sert qu\'au stockage : le chargement est très long.' : ''}</p>`;
  drawRows();
}
function drawRows() {
  const d3 = bench.usage === '3d', tb = d3 ? 'gpu3' : 'gpu'; let series = '', html = `<thead><tr>${(d3 ? ['card', 'vram', 'gen', 'mode', 'coder'] : ['card', 'vram', 'name', 'tps', 'quality', 'place', 'disk']).map(k => th(tb, k)).join('')}</tr></thead><tbody>`;
  sorted(tb, rows.filter(r => bench.laptop || !r.gpu.laptop), GPU_COLS).forEach(r => {
    const g = r.gpu, p = r.picks[0], t = r.trois_d[0], open = openRow === g.name;
    if (!sorts[tb] && g.series !== series) { series = g.series; html += `<tr class="series"><td colspan="7">${esc(series)}</td></tr>`; }
    html += `<tr class="row" data-row="${esc(g.name)}"><td><button class="toggle" aria-expanded="${open}">${esc(g.name)}</button><small>${nf(g.bw)} Go/s, ${esc(g.backend)}</small></td><td class="n">${go(g.vram)}</td>` + (d3
      ? `<td><strong>${esc(t?.name ?? 'Aucun ne tient')}</strong><small>${esc(t?.output ?? '')}</small></td><td>${esc(t?.mode ?? '')}</td><td>${esc(p?.name ?? '')}<small>${p ? speed(p) : ''}</small></td>`
      : p ? `<td><strong>${esc(p.name)}</strong><small>${esc(p.quant.replace('UD-', ''))}, ${go(p.download_gb)}</small></td><td class="n">${speed(p)}</td><td class="n">${nf(p.quality)}</td><td>${place(p)}</td><td>${diskText(p, bench.storage).map((x, i) => i ? `<small>${x}</small>` : x).join('')}</td>` : '<td colspan="5">Aucun modèle ne tient</td>') + '</tr>';
    if (open) html += `<tr><td colspan="7"><div class="detail">${d3 ? `<ul>${r.trois_d.map(x => `<li><button class="link" data-url="${esc(x.url)}">${esc(x.name)}</button> (${esc(x.mode)}). ${esc(x.note)}</li>`).join('') || '<li>Aucun générateur ne tient dans cette configuration.</li>'}</ul>` : ''}
      ${p ? `${d3 ? `<h3>${esc(p.name)} pour scripter Blender</h3>` : `<p>${esc(p.summary)}</p>`}${gauges(p, g.vram, bench.ram_gb, bench.storage)}${bench.usage === 'jarvis' ? jarvisGuide(p) : commands(p)}
      <div class="actions"><button class="btn main" data-url="${esc(p.url)}">Télécharger ${esc(p.name)}</button></div>
      ${d3 ? '' : `<div><h3>Autres bons choix</h3><ul>${r.picks.slice(1).map(x => `<li><button class="link" data-url="${esc(x.url)}">${esc(x.name)}</button>, ${esc(x.quant.replace('UD-', ''))}, ${speed(x)}, ${PLACES[x.place][0].replace(/^C/, 'c').replace(/^P/, 'p')}</li>`).join('')}</ul></div>`}` : ''}</div></td></tr>`;
  });
  $('#gpu-table').innerHTML = html + '</tbody>';
}

/* ---------- Catalogue ---------- */
const letter = n => { const c = n.normalize('NFD')[0].toUpperCase(); return c >= 'A' && c <= 'Z' ? c : '#'; };
function fit(m) {
  if (!m.params_b || !/^(Texte|Multimodal)/.test(m.cat)) return '';
  const vram = [...HW.nvidia, ...HW.amd, ...HW.intel].find(g => g.name === my.gpu)?.vram ?? 0, need = m.params_b * 0.6 + 1;
  return need <= vram - 0.8 ? 'Tient sur votre carte' : need <= vram + my.ram_gb - 7 ? 'Carte + RAM' : 'Trop gros pour ce PC';
}
/** Taille en milliards de paramètres ; à défaut, la plus petite version annoncée par Ollama (« 270m », « 8b »). */
function sizeOf(m) {
  if (m.params_b >= 0.01) return m.params_b;
  const l = (m.sizes ?? []).map(s => /^e?([\d.]+)([mb])$/i.exec(s)).filter(Boolean).map(x => x[1] / (/m/i.test(x[2]) ? 1000 : 1)).filter(n => n >= 0.01); // « 1m » désigne un contexte, pas une taille
  return l.length ? Math.min(...l) : null;
}
const CAT_SORTS = [['az', 'De A à Z'], ['za', 'De Z à A'], ['small', 'Les plus légères, donc rapides'], ['big', 'Les plus grosses'], ['by', 'Par éditeur']];
const item = m => `<div class="item"><div><b>${esc(m.name)}</b><small>${esc(m.by)}${m.sizes?.length ? ', ' + esc(m.sizes.join(' ')) : m.params_b ? m.params_b < 0.95 ? `, ${nf(Math.max(1, m.params_b * 1000))} millions de paramètres` : `, ${nf(m.params_b, 1)} milliards de paramètres` : ''}${m.gated ? ', compte requis' : ''}${m.desc ? '. ' + esc(m.desc) : ''}</small></div>
  <span>${esc(m.cat)}</span><span>${fit(m)}</span><button class="btn" data-url="${esc(m.url)}">Télécharger</button></div>`;
async function renderCatalog() {
  catalog ??= await invoke('catalog');
  if (!$('#cat-q')) {
    const cats = [...new Set(catalog.map(m => m.cat))].sort((a, b) => a.localeCompare(b, 'fr'));
    $('#catalog').innerHTML = `<div class="head"><h1>Toutes les IA locales, de A à Z</h1><p>${nf(catalog.length)} IA avec leur lien de téléchargement. Il en paraît chaque jour : ce qui manque ici se cherche en direct sur Hugging Face.</p></div>
      <div class="sticky"><div class="controls"><input class="search" id="cat-q" type="search" placeholder="Nom, éditeur ou usage" aria-label="Rechercher une IA" style="width:280px">
        <select class="search" id="cat-c" aria-label="Catégorie"><option value="">Toutes les catégories</option>${options(cats.map(c => [c, c]))}</select>
        <select class="search" id="cat-s" aria-label="Trier">${options(CAT_SORTS)}</select>
        <label class="check"><input type="checkbox" id="cat-f">Seulement celles qui tiennent sur mon PC</label><button class="btn" id="hf">Chercher sur Hugging Face</button></div>
        <div class="letters">${[...'#ABCDEFGHIJKLMNOPQRSTUVWXYZ'].map(l => `<button data-letter="${l}">${l}</button>`).join('')}</div></div><div id="live"></div><div class="list" id="cat-list"></div>`;
  }
  drawCatalog();
}
function drawCatalog() {
  const q = $('#cat-q').value.trim().toLowerCase(), c = $('#cat-c').value, f = $('#cat-f').checked, sort = $('#cat-s').value, alpha = sort === 'az' || sort === 'za', by = {};
  for (const m of catalog) {
    if (c && m.cat !== c || q && !`${m.name} ${m.by} ${m.cat} ${m.desc}`.toLowerCase().includes(q)) continue;
    if (f && !/^(Tient|Carte)/.test(fit(m))) continue;
    const g = alpha ? letter(m.name) : sort === 'by' ? m.by : sizeOf(m) == null ? 'Taille non précisée' : 'Triées par nombre de paramètres';
    (by[g] ??= []).push(m);
  }
  const keys = Object.keys(by).sort((a, b) => a.localeCompare(b, 'fr'));
  if (sort === 'za') { keys.reverse(); keys.forEach(k => by[k].reverse()); }
  if (sort === 'small' || sort === 'big') { keys.sort((a, b) => a.startsWith('Taille') - b.startsWith('Taille')); by[keys[0]]?.sort((a, b) => (sizeOf(a) - sizeOf(b)) * (sort === 'big' ? -1 : 1)); }
  $('.letters').hidden = !alpha;
  $('#cat-list').innerHTML = keys.map(l => `<div class="group"${alpha ? ` id="l-${l === '#' ? 'num' : l}"` : ''}><h2>${esc(l)}</h2>${by[l].map(item).join('')}</div>`).join('')
    || '<p>Rien dans la liste. Essayez « Chercher sur Hugging Face ».</p>';
  $$('[data-letter]').forEach(b => b.disabled = alpha && !by[b.dataset.letter]);
}
async function searchLive() {
  const q = $('#cat-q').value.trim(), out = $('#live');
  if (!q) { $('#cat-q').focus(); out.innerHTML = '<p class="note">Écrivez d\'abord un nom à chercher.</p>'; return; }
  out.innerHTML = '<p class="note">Recherche en cours…</p>'; $('main').scrollTop = 0;
  try {
    const r = await fetch(`https://huggingface.co/api/models?search=${encodeURIComponent(q)}&sort=downloads&direction=-1&limit=40`);
    if (!r.ok) throw new Error(r.status);
    const l = (await r.json()).map(m => ({ name: m.id.split('/').pop(), by: m.id.split('/')[0], cat: m.pipeline_tag ?? 'Non précisé', url: 'https://huggingface.co/' + m.id }));
    out.innerHTML = `<div class="group"><h2>Sur Hugging Face : « ${esc(q)} »</h2>${l.map(item).join('') || '<p>Aucun résultat.</p>'}</div>`;
  } catch { out.innerHTML = '<p class="note">Hugging Face ne répond pas. Vérifiez votre connexion puis réessayez.</p>'; }
}

/* ---------- Mise à jour ---------- */
async function update(manual) {
  const msg = $('#update-msg');
  if (manual) msg.textContent = 'Recherche en cours…';
  try {
    const u = await invoke('fetch_update');
    if (!u) { msg.textContent = manual ? 'Vous avez la dernière version.' : ''; return; }
    msg.textContent = '';
    let left = 15; const box = $('#update');
    box.innerHTML = `<div><b>Diapason ${esc(u.version)} est prêt</b><p>Installation dans <span id="left">${left}</span> s. L'application se rouvrira seule.</p></div><div class="actions"><button class="btn main" id="now">Installer maintenant</button><button class="btn" id="later">Plus tard</button></div>`;
    box.hidden = false;
    const apply = () => { clearInterval(t); invoke('apply_update').catch(e => { box.innerHTML = `<p>L'installation a échoué : ${esc(e)}</p>`; }); };
    const t = setInterval(() => { left--; if ($('#left')) $('#left').textContent = left; if (left <= 0) apply(); }, 1000);
    $('#now').onclick = apply; $('#later').onclick = () => { clearInterval(t); box.hidden = true; msg.textContent = 'Mise à jour reportée au prochain démarrage.'; };
  } catch { msg.textContent = manual ? 'Impossible de vérifier. Réessayez avec une connexion internet.' : ''; }
}

/* ---------- Démarrage ---------- */
function fromPc() {
  return { gpu: PC.gpus[0]?.known?.name ?? PC.gpus[0]?.name ?? '', gpu_vram: PC.gpus[0]?.vram ?? null, ram_gb: Math.round(PC.ram_gb) || 16, ram_type: PC.ram_type ?? 'DDR4', ram_mts: PC.ram_mts, ram_sticks: PC.ram_sticks || null,
    cpu_id: PC.cpu_id, cpu_name: PC.cpu_name, cores: PC.cores || null, storage: PC.storage ?? 'nvme4', stream: false };
}
function show(page) {
  $$('.side [data-page]').forEach(b => b.dataset.page === page ? b.setAttribute('aria-current', 'page') : b.removeAttribute('aria-current'));
  const sec = page === 'nvidia' || page === 'amd' ? 'gpu' : page;
  $$('main>section').forEach(s => s.hidden = s.id !== sec);
  $('main').scrollTop = 0;
  if (sec === 'gpu') { vendor = page; openRow = null; renderGpu(); } else if (sec === 'pc') renderPc(); else if (sec === 'compare') renderCompare(); else renderCatalog();
}
document.addEventListener('click', async e => {
  const t = e.target.closest('button,tr.row'); if (!t) return;
  const d = t.dataset;
  if (d.page) show(d.page);
  else if (d.url) invoke('open_link', { url: d.url });
  else if (d.copy) { await navigator.clipboard.writeText(d.copy); t.textContent = 'Copié'; setTimeout(() => t.textContent = 'Copier', 1500); }
  else if (d.use) { pcUse = d.use; const y = $('main').scrollTop; await renderPc(); $('main').scrollTop = y; }
  else if (d.tab) { bench.usage = d.tab; await renderGpu(); $(`[data-tab="${d.tab}"]`)?.focus(); }
  else if (d.sort) clickSort(d.sort);
  else if (d.prio) { const [id, v] = d.prio.split(':'); prio[id] = +v; store.set('prio', prio); const y = $('main').scrollTop; await (id === 'pc' ? renderPc() : renderGpu()); $('main').scrollTop = y; $(`[data-prio="${d.prio}"]`)?.focus(); }
  else if (d.letter) $(`#l-${d.letter === '#' ? 'num' : d.letter}`)?.scrollIntoView();
  else if (t.id === 'redetect') { PC = await invoke('detect_pc'); my = fromPc(); renderPc(); }
  else if (t.id === 'check') update(true);
  else if (t.id === 'hf') searchLive();
  else { const r = t.closest('tr.row'); if (r) { openRow = openRow === r.dataset.row ? null : r.dataset.row; drawRows(); if (e.target.closest('.toggle')) $$('tr.row').find(x => x.dataset.row === r.dataset.row)?.querySelector('.toggle').focus(); } }
});
document.addEventListener('input', e => { if (e.target.id === 'cat-q') drawCatalog(); });
document.addEventListener('keydown', e => { if (e.target.id === 'cat-q' && e.key === 'Enter') searchLive(); });
document.addEventListener('change', async e => {
  const t = e.target, form = t.closest('#pc-form,#bench-form');
  if (['cat-c', 'cat-f', 'cat-s'].includes(t.id)) return drawCatalog();
  if (!form) return;
  const c = form.id === 'pc-form' ? my : bench, k = t.name;
  c[k] = t.type === 'checkbox' ? t.checked : k === 'ram_gb' ? +t.value : t.value || null;
  if (k === 'ram_type') {
    if (c === my) { const same = c.ram_type === PC.ram_type; c.ram_mts = same ? PC.ram_mts : null; c.ram_sticks = same ? PC.ram_sticks : null; }
    if (!HW.cpus.find(x => x.id === c.cpu_id)?.ram.includes(c.ram_type)) c.cpu_id = DEFAULT_CPU[c.ram_type];
  }
  if (k === 'cpu_id' && c === my) c.cpu_name = c.cpu_id === PC.cpu_id ? PC.cpu_name : null;
  if (k === 'storage' && !isNvme(c.storage)) c.stream = false;
  await (c === my ? renderPc() : renderGpu());
  $(`#${form.id} [name=${k}]`)?.focus();
});
(async () => {
  $('#pc').innerHTML = '<div class="head"><h1>Lecture de votre PC…</h1></div>';
  [HW, PC] = await Promise.all([invoke('hardware_lists'), invoke('detect_pc')]);
  my = fromPc();
  const saved = store.get('pc'); if (saved?.sig === JSON.stringify(my)) my = saved.my; // le matériel n'a pas changé : on garde les corrections
  Object.assign(bench, store.get('bench')); Object.assign(prio, store.get('prio'));
  $('#version').textContent = 'Version ' + await window.__TAURI__.app.getVersion();
  show('pc');
  update(false);
})().catch(e => { $('#pc').innerHTML = `<div class="head"><h1>Démarrage impossible</h1><p>${esc(e)}</p></div>`; });
