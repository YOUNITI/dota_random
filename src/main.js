import "./style.css";
import { invoke } from "@tauri-apps/api/core";

// ═══════════════════════════════════════════════════════════
//  КОНСТАНТЫ
// ═══════════════════════════════════════════════════════════

const STAGES = [
  { id: "starting", label: "Стартовый",    budget: 600,     slots: 6 },
  { id: "early",    label: "Ранняя игра",  budget: 6000,    slots: 6 },
  { id: "mid",      label: "Средняя игра", budget: 15000,   slots: 6 },
  { id: "late",     label: "Поздняя игра", budget: Infinity, slots: 6 },
];

const FUN_MAX_QTY = 6;
const LATE_MIN_COST = 2500;
const TYPES_LIST = ["consumable", "component", "boots", "upgraded_boots", "early", "mid", "late"];
const STAGE_IDS = STAGES.map(s => s.id);

// ═══════════════════════════════════════════════════════════
//  СОСТОЯНИЕ
// ═══════════════════════════════════════════════════════════

let config = null;
let currentStageId = "starting";
let editMode = false;

// История роллов: каждый этап фиксируется
let stageResults = { starting: null, early: null, mid: null, late: null };

// ═══════════════════════════════════════════════════════════
//  DOM
// ═══════════════════════════════════════════════════════════

const app = document.getElementById("app");
app.innerHTML = `
  <div class="header">
    <h1>Dota <span>Build Randomizer</span></h1>
    <div class="stage-tabs" id="stageTabs"></div>
    <div class="header-actions">
      <button class="btn" id="editBtn">Редактировать</button>
      <button class="btn btn-primary" id="randomBtn">🎲 Рандом</button>
      <button class="btn" id="saveBtn" style="display:none">💾 Сохранить</button>
    </div>
  </div>
  <div class="main">
    <div class="panel panel-left" id="leftPanel">
      <div class="panel-title">Вещи <span class="count-badge" id="itemCount"></span></div>
      <div id="itemsList"></div>
      <div class="add-item-bar">
        <input id="newItemName" placeholder="Название">
        <input id="newItemCost" class="cost-input" type="number" placeholder="Цена" min="0">
        <button class="btn btn-sm" id="addItemBtn">+ Добавить</button>
      </div>
    </div>
    <div class="panel panel-right">
      <div id="resultsArea"></div>
    </div>
  </div>
`;

const stageTabsEl   = document.getElementById("stageTabs");
const itemsListEl   = document.getElementById("itemsList");
const resultsArea   = document.getElementById("resultsArea");
const itemCountEl   = document.getElementById("itemCount");
const leftPanel     = document.getElementById("leftPanel");
const editBtn       = document.getElementById("editBtn");
const randomBtn     = document.getElementById("randomBtn");
const saveBtn       = document.getElementById("saveBtn");
const newItemName   = document.getElementById("newItemName");
const newItemCost   = document.getElementById("newItemCost");
const addItemBtn    = document.getElementById("addItemBtn");

// ═══════════════════════════════════════════════════════════
//  INIT
// ═══════════════════════════════════════════════════════════

async function init() {
  try { config = await invoke("load_config"); }
  catch (e) { console.error("Load failed:", e); return; }
  renderAll();
}

// ═══════════════════════════════════════════════════════════
//  RENDER
// ═══════════════════════════════════════════════════════════

function renderAll() {
  renderTabs();
  renderItems();
  renderResults();
  updateButtons();
}

function renderTabs() {
  stageTabsEl.innerHTML = "";
  for (const s of STAGES) {
    const tab = document.createElement("button");
    tab.className = "stage-tab" + (s.id === currentStageId ? " active" : "");
    // Показываем статус этапа
    const done = stageResults[s.id] !== null;
    tab.textContent = (done ? "✓ " : "") + s.label;
    tab.onclick = () => { currentStageId = s.id; renderAll(); };
    stageTabsEl.appendChild(tab);
  }
}

function renderItems() {
  itemCountEl.textContent = config.items.length;
  itemsListEl.innerHTML = "";
  leftPanel.classList.toggle("editing", editMode);

  for (let i = 0; i < config.items.length; i++) {
    const it = config.items[i];
    const row = document.createElement("div");
    row.className = "item-row";

    if (it.icon) {
      const img = document.createElement("img");
      img.className = "item-icon";
      img.src = `/icons/${it.icon}`;
      img.onerror = () => { img.style.display = "none"; };
      row.appendChild(img);
    }

    const wrap = document.createElement("div");
    wrap.className = "item-edit-wrap";

    if (editMode) {
      const nameIn = document.createElement("input");
      nameIn.className = "item-name-input";
      nameIn.value = it.name;
      nameIn.oninput = () => { it.name = nameIn.value; };
      wrap.appendChild(nameIn);

      // stages (only for cal)
      const stDiv = document.createElement("div");
      stDiv.className = "edit-stages";
      for (const sid of STAGE_IDS) {
        const chip = document.createElement("button");
        chip.className = "edit-stage-chip" + (it.stages.includes(sid) ? " selected" : "");
        chip.textContent = STAGES.find(s => s.id === sid).label;
        chip.onclick = () => {
          const idx = it.stages.indexOf(sid);
          if (idx >= 0) it.stages.splice(idx, 1); else it.stages.push(sid);
          renderItems();
        };
        stDiv.appendChild(chip);
      }
      wrap.appendChild(stDiv);

      // types
      const tyDiv = document.createElement("div");
      tyDiv.className = "edit-types";
      for (const t of TYPES_LIST) {
        const chip = document.createElement("button");
        chip.className = "edit-type-chip" + (it.types.includes(t) ? " selected" : "");
        chip.textContent = t;
        chip.onclick = () => {
          const idx = it.types.indexOf(t);
          if (idx >= 0) it.types.splice(idx, 1); else it.types.push(t);
          renderItems();
        };
        tyDiv.appendChild(chip);
      }
      wrap.appendChild(tyDiv);

      const fl = document.createElement("label");
      fl.className = "fun-toggle";
      fl.innerHTML = `<input type="checkbox" ${it.fun ? "checked" : ""}> Кайф (1-${FUN_MAX_QTY} шт)`;
      fl.querySelector("input").onchange = (e) => { it.fun = e.target.checked; };
      wrap.appendChild(fl);

      const upDiv = document.createElement("div");
      upDiv.className = "edit-upgrades";
      upDiv.innerHTML = `<label>Улучшается в (через запятую):</label>`;
      const ta = document.createElement("textarea");
      ta.value = (it.upgrades_to || []).join(", ");
      ta.oninput = () => {
        it.upgrades_to = ta.value.split(",").map(s => s.trim()).filter(Boolean);
      };
      upDiv.appendChild(ta);
      wrap.appendChild(upDiv);
    } else {
      const ns = document.createElement("span");
      ns.className = "item-name";
      ns.textContent = it.name || "(без названия)";
      wrap.appendChild(ns);
    }

    row.appendChild(wrap);

    if (editMode) {
      const ci = document.createElement("input");
      ci.className = "item-cost-input";
      ci.type = "number";
      ci.min = "0";
      ci.value = it.cost;
      ci.oninput = () => { it.cost = parseInt(ci.value) || 0; };
      row.appendChild(ci);
    } else {
      const cs = document.createElement("span");
      cs.className = "item-cost";
      cs.textContent = it.cost + "g";
      row.appendChild(cs);
    }

    const badges = document.createElement("div");
    badges.className = "stage-badges";
    for (const sid of it.stages) {
      const b = document.createElement("span");
      b.className = "stage-badge";
      b.dataset.stage = sid;
      b.textContent = STAGES.find(s => s.id === sid)?.label || sid;
      badges.appendChild(b);
    }
    for (const t of it.types) {
      if (["boots", "upgraded_boots"].includes(t)) {
        const tb = document.createElement("span");
        tb.className = "type-badge";
        tb.textContent = t === "boots" ? "ботинки" : "грейд";
        badges.appendChild(tb);
      }
    }
    if (it.fun) {
      const fb = document.createElement("span");
      fb.className = "fun-badge";
      fb.textContent = "КАЙФ";
      badges.appendChild(fb);
    }
    row.appendChild(badges);

    const acts = document.createElement("div");
    acts.className = "item-actions";
    const del = document.createElement("button");
    del.className = "btn btn-sm btn-danger";
    del.textContent = "✕";
    del.onclick = () => { config.items.splice(i, 1); renderItems(); };
    acts.appendChild(del);
    row.appendChild(acts);

    itemsListEl.appendChild(row);
  }
}

function renderResults() {
  const stage = STAGES.find(s => s.id === currentStageId);
  const res = stageResults[currentStageId];

  let html = `<div class="panel-title">${stage.label} <span class="count-badge">${res ? res.length + " поз." : "не сгенерирован"}</span></div>`;

  if (!res) {
    html += '<div class="empty-state">Нажми «Рандом» чтобы сгенерировать</div>';
    // Показываем подсказку о зависимости
    if (currentStageId === "mid" && !stageResults.early) {
      html += '<div class="empty-state" style="font-size:12px;color:var(--red)">Сначала сгенерируй раннюю игру</div>';
    }
    if (currentStageId === "late" && !stageResults.mid) {
      html += '<div class="empty-state" style="font-size:12px;color:var(--red)">Сначала сгенерируй среднюю игру</div>';
    }
    resultsArea.innerHTML = html;
    return;
  }

  const totalSpent = res.reduce((s, r) => s + r.cost * (r.qty || 1), 0);
  if (stage.budget !== Infinity) {
    const cls = totalSpent > stage.budget ? "over" : "";
    html += `<div class="budget-bar">Бюджет: <span class="spent ${cls}">${totalSpent}g</span> / ${stage.budget}g</div>`;
  } else {
    html += `<div class="budget-bar">Потрачено: <span class="spent">${totalSpent}g</span></div>`;
  }

  resultsArea.innerHTML = html;

  const card = document.createElement("div");
  card.className = "result-card";
  for (const r of res) {
    const row = document.createElement("div");
    row.className = "result-item-row";
    if (r.icon) {
      const img = document.createElement("img");
      img.className = "item-icon";
      img.src = `/icons/${r.icon}`;
      img.onerror = () => { img.style.display = "none"; };
      row.appendChild(img);
    }
    const qty = document.createElement("span");
    qty.className = "qty";
    qty.textContent = r.qty > 1 ? `×${r.qty}` : "";
    const name = document.createElement("span");
    name.className = "rname";
    name.textContent = r.name;
    const cost = document.createElement("span");
    cost.className = "rcost";
    cost.textContent = (r.cost * (r.qty || 1)) + "g";
    row.appendChild(qty);
    row.appendChild(name);
    row.appendChild(cost);
    if (r.fun) {
      const f = document.createElement("span");
      f.className = "rfun";
      f.textContent = "кайф";
      row.appendChild(f);
    }
    if (r.upgraded) {
      const u = document.createElement("span");
      u.className = "rupgrade";
      u.textContent = "↑ " + (r.upgradedFrom || "");
      row.appendChild(u);
    }
    if (r.replaced) {
      const u = document.createElement("span");
      u.className = "rupgrade";
      u.style.color = "var(--red)";
      u.textContent = "↻ " + (r.replacedFrom || "");
      row.appendChild(u);
    }
    card.appendChild(row);
  }
  resultsArea.appendChild(card);
}

function updateButtons() {
  editBtn.textContent = editMode ? "Готово" : "Редактировать";
  editBtn.classList.toggle("btn-primary", editMode);
  saveBtn.style.display = editMode ? "" : "none";
  randomBtn.style.display = editMode ? "none" : "";
}

// ═══════════════════════════════════════════════════════════
//  УТИЛИТЫ
// ═══════════════════════════════════════════════════════════

function shuffle(arr) {
  const a = [...arr];
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
}

function pickRandom(arr) { return arr[Math.floor(Math.random() * arr.length)]; }

function getItem(name) { return config.items.find(i => i.name === name); }

// Проверка: есть ли уже ботинки/грейд-ботинки/исключительные сапоги в picked
const BOOTS_NAMES = ["Sabatons of Mordiggian", "Guardian Greaves", "Boots of Bearing"];
function isBootsItem(item) {
  if (!item) return false;
  return item.types.includes("boots") || item.types.includes("upgraded_boots") || BOOTS_NAMES.includes(item.name);
}
function hasBootsIn(arr) {
  return arr.some(p => isBootsItem(getItem(p.name)));
}

function makeResult(item, qty, extra = {}) {
  return { name: item.name, cost: item.cost, qty: qty || 1, fun: item.fun || false, icon: item.icon || "", ...extra };
}

// Пул для этапа: cal-вещи (stages includes) + все без stages
function getPool(stageId) {
  return config.items.filter(it => it.stages.length === 0 || it.stages.includes(stageId));
}

// Вещи без cal-тега (для этапов кроме стартового)
// Исключаем cal-only (stages === ["starting"])
function getNonCalPool() {
  return config.items.filter(it => !(it.stages.length === 1 && it.stages[0] === "starting"));
}

// Пул для конкретного этапа (не cal, доступен на этом этапе)
function getStagePool(stageId) {
  return getNonCalPool().filter(it => it.stages.length === 0 || it.stages.includes(stageId));
}

// ═══════════════════════════════════════════════════════════
//  РАНДОМИЗАЦИЯ — 4 ЭТАПА
// ═══════════════════════════════════════════════════════════

// ── Этап 1: Стартовый (600g, 6 слотов) ──
// cal выпадает только тут, но и другие вещи могут если проходят по бюджету
function genStarting() {
  const budget = 600;
  const pool = shuffle(getPool("starting"));
  const picked = [];
  let spent = 0;

  for (const item of pool) {
    if (picked.length >= 6) break;
    if (spent >= budget) break;
    const qty = item.fun ? (1 + Math.floor(Math.random() * FUN_MAX_QTY)) : 1;
    if (spent + item.cost * qty <= budget) {
      picked.push(makeResult(item, qty));
      spent += item.cost * qty;
    }
  }
  if (picked.length === 0 && pool.length > 0) {
    const cheapest = pool.reduce((a, b) => a.cost < b.cost ? a : b);
    picked.push(makeResult(cheapest, 1));
  }
  return picked;
}

// ── Этап 2: Ранняя игра (6000g, 6 слотов) ──
// Все вещи, максимум 6, минимум 1 tapki
function genEarly() {
  const budget = 6000;
  const picked = [];
  let spent = 0;

  // Гарантируем минимум 1 tapki
  const tapkiPool = getStagePool("early").filter(i => i.types.includes("boots") && !i.types.includes("upgraded_boots"));
  if (tapkiPool.length > 0) {
    const boots = pickRandom(tapkiPool);
    picked.push(makeResult(boots, 1));
    spent += boots.cost;
  }

  // Остальные вещи
  const pool = shuffle(getStagePool("early"));
  for (const item of pool) {
    if (picked.length >= 6) break;
    if (spent >= budget) break;
    if (picked.find(p => p.name === item.name && !item.fun)) continue;
    if (isBootsItem(item) && hasBootsIn(picked)) continue;
    const qty = item.fun ? (1 + Math.floor(Math.random() * 3)) : 1;
    if (spent + item.cost * qty <= budget) {
      picked.push(makeResult(item, qty));
      spent += item.cost * qty;
    }
  }
  return picked;
}

// ── Этап 3: Средняя игра (15000g, 6 слотов) ──
// Берём предметы из раннего этапа, грейдим
function genMid() {
  const early = stageResults.early;
  if (!early || early.length === 0) return [];

  const budget = 15000;
  const picked = [];
  let spent = 0;

  for (const r of early) {
    const item = getItem(r.name);
    if (!item) continue;

    // Пропускаем дубликаты (уже есть такой предмет)
    if (picked.find(p => p.name === item.name && !item.fun)) continue;

    // Второй ботинок — заменяем на не-сапог
    if (isBootsItem(item) && hasBootsIn(picked)) {
      const candidates = getStagePool("mid").filter(i =>
        !isBootsItem(i) && spent + i.cost <= budget
      );
      if (candidates.length > 0) {
        const replacement = pickRandom(candidates);
        picked.push(makeResult(replacement, 1, { replaced: true, replacedFrom: item.name }));
        spent += replacement.cost;
      }
      continue;
    }

    const isBoots = isBootsItem(item);

    // Если есть улучшения — роллим один вариант (50% шанс, как у всех)
    if (item.upgrades_to && item.upgrades_to.length > 0) {
      if (Math.random() < 0.5) {
        const upName = pickRandom(item.upgrades_to);
        const upItem = getItem(upName);
        if (upItem) {
          // Если улучшение — сапог, а уже есть сапог, заменяем на не-сапог
          if (isBootsItem(upItem) && hasBootsIn(picked)) {
            const candidates = getStagePool("mid").filter(i => !isBootsItem(i) && spent + i.cost <= budget);
            if (candidates.length > 0) {
              const replacement = pickRandom(candidates);
              picked.push(makeResult(replacement, 1, { replaced: true, replacedFrom: item.name }));
              spent += replacement.cost;
            }
            continue;
          }
          picked.push(makeResult(upItem, 1, { upgraded: true, upgradedFrom: item.name }));
          spent += upItem.cost;
          continue;
        }
      }
    }

    // Нет улучшения или не выпал — 50% замена на другой предмет (кроме ботинок)
    if (!isBoots && Math.random() < 0.5) {
      const candidates = getStagePool("mid").filter(i =>
        i.name !== item.name &&
        !isBootsItem(i) &&
        spent + i.cost <= budget
      );
      if (candidates.length > 0) {
        const replacement = pickRandom(candidates);
        picked.push(makeResult(replacement, 1, { replaced: true, replacedFrom: item.name }));
        spent += replacement.cost;
        continue;
      }
    }

    // Оставляем как есть
    picked.push(makeResult(item, r.qty || 1));
    spent += item.cost * (r.qty || 1);
  }

  // Если меньше 6 — добираем случайными
  // Гарантируем ботинки если их нет
  const hasBoots = hasBootsIn(picked);
  if (!hasBoots) {
    const bootsPool = getStagePool("mid").filter(i => i.types.includes("boots") && !i.types.includes("upgraded_boots"));
    if (bootsPool.length > 0 && picked.length < 6) {
      const b = pickRandom(bootsPool);
      picked.push(makeResult(b, 1));
      spent += b.cost;
    }
  }

  // Добираем до 6 слотов случайными (без лимита бюджета для мид/лейт)
  const pool = shuffle(getStagePool("mid"));
  for (const item of pool) {
    if (picked.length >= 6) break;
    if (picked.find(p => p.name === item.name && !item.fun)) continue;
    if (isBootsItem(item) && hasBootsIn(picked)) continue;
    picked.push(makeResult(item, 1));
    spent += item.cost;
  }

  return picked.slice(0, 6);
}

// ── Этап 4: Поздняя игра (∞, 6 слотов) ──
// Вход: предметы из среднего этапа
// < 2500g → замена на > 2500g
// Есть улучшения → выбор одного варианта
// tapki → 100% грейд в greyd_tapki
function genLate() {
  const mid = stageResults.mid;
  if (!mid || mid.length === 0) return [];

  const picked = [];

  for (const r of mid) {
    const item = getItem(r.name);
    if (!item) continue;

    // Пропускаем дубликаты
    if (picked.find(p => p.name === item.name && !item.fun)) continue;

    // Второй ботинок — заменяем на не-сапог > 2500
    if (isBootsItem(item) && hasBootsIn(picked)) {
      const expensive = getStagePool("late").filter(i =>
        i.cost >= LATE_MIN_COST && !isBootsItem(i) && i.name !== item.name
      );
      if (expensive.length > 0) {
        const replacement = pickRandom(expensive);
        picked.push(makeResult(replacement, 1, { replaced: true, replacedFrom: item.name }));
      }
      continue;
    }

    // tapki → 100% улучшение через upgrades_to (не случайный greyd)
    if (isBootsItem(item) && !item.types.includes("upgraded_boots") && !BOOTS_NAMES.includes(item.name)) {
      if (item.upgrades_to && item.upgrades_to.length > 0) {
        const upName = pickRandom(item.upgrades_to);
        const upItem = getItem(upName);
        if (upItem) {
          picked.push(makeResult(upItem, 1, { upgraded: true, upgradedFrom: item.name }));
          continue;
        }
      }
      // Если нет upgrades_to — берём greyd
      const greyd = getStagePool("late").filter(i => i.types.includes("upgraded_boots"));
      if (greyd.length > 0) {
        const upBoots = pickRandom(greyd);
        picked.push(makeResult(upBoots, 1, { upgraded: true, upgradedFrom: item.name }));
        continue;
      }
    }

    // Если есть улучшения — выбираем вариант > 2500 (или единственный)
    if (item.upgrades_to && item.upgrades_to.length > 0) {
      const upItems = item.upgrades_to.map(n => getItem(n)).filter(Boolean);
      const expensiveUps = upItems.filter(i => i.cost >= LATE_MIN_COST);
      if (expensiveUps.length > 0) {
        const upItem = pickRandom(expensiveUps);
        picked.push(makeResult(upItem, 1, { upgraded: true, upgradedFrom: item.name }));
        continue;
      }
    }

    // Если дешевле 2500 и нет улучшения > 2500 — замена на дорогой
    if (item.cost < LATE_MIN_COST) {
      const expensive = getStagePool("late").filter(i =>
        i.cost >= LATE_MIN_COST &&
        !isBootsItem(i) &&
        i.name !== item.name
      );
      if (expensive.length > 0) {
        const replacement = pickRandom(expensive);
        picked.push(makeResult(replacement, 1, { replaced: true, replacedFrom: item.name }));
        continue;
      }
    }

    // Оставляем как есть
    picked.push(makeResult(item, r.qty || 1));
  }

  // Гарантируем ботинки в лейте
  const hasBoots = hasBootsIn(picked);
  if (!hasBoots && picked.length < 6) {
    const greyd = getStagePool("late").filter(i => i.types.includes("upgraded_boots"));
    if (greyd.length > 0) {
      const b = pickRandom(greyd);
      picked.push(makeResult(b, 1));
    } else {
      const boots = getStagePool("late").filter(i => i.types.includes("boots"));
      if (boots.length > 0) {
        const b = pickRandom(boots);
        picked.push(makeResult(b, 1));
      }
    }
  }

  // Добираем до 6 слотов
  const pool = shuffle(getStagePool("late"));
  for (const item of pool) {
    if (picked.length >= 6) break;
    if (picked.find(p => p.name === item.name && !item.fun)) continue;
    if (isBootsItem(item) && hasBootsIn(picked)) continue;
    picked.push(makeResult(item, 1));
  }

  return picked.slice(0, 6);
}

// ── Диспетчер ──
function randomize() {
  let res;
  switch (currentStageId) {
    case "starting": res = genStarting(); break;
    case "early":    res = genEarly();    break;
    case "mid":      res = genMid();      break;
    case "late":     res = genLate();     break;
    default:         res = [];
  }

  stageResults[currentStageId] = res;

  // Сброс зависимых этапов
  if (currentStageId === "early") { stageResults.mid = null; stageResults.late = null; }
  if (currentStageId === "mid")  { stageResults.late = null; }

  renderAll();
}

// ═══════════════════════════════════════════════════════════
//  EDITOR
// ═══════════════════════════════════════════════════════════

editBtn.onclick = () => { editMode = !editMode; renderItems(); updateButtons(); };
randomBtn.onclick = randomize;
saveBtn.onclick = async () => {
  try { await invoke("save_config", { config }); editMode = false; renderItems(); updateButtons(); }
  catch (e) { console.error("Save failed:", e); }
};

addItemBtn.onclick = () => {
  const name = newItemName.value.trim();
  const cost = parseInt(newItemCost.value) || 0;
  if (!name) return;
  config.items.push({ name, cost, types: [], upgrades_to: [], stages: [], fun: false, icon: "" });
  newItemName.value = "";
  newItemCost.value = "";
  renderItems();
};
newItemName.onkeydown = (e) => { if (e.key === "Enter") addItemBtn.click(); };

init();