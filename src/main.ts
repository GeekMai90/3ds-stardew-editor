/**
 * [INPUT]: 依赖 Tauri invoke 与 dialog plugin，接收 Rust 返回的存档记录
 * [OUTPUT]: 对外提供 3DS 与 Switch 存档的扫描、选择、编辑、保存交互
 * [POS]: 前端应用层；不解析二进制、ZIP 或 XML，只编排用户操作与状态反馈
 * [PROTOCOL]: 变更时更新此头部，然后检查 AGENTS.md
 */

import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import './styles.css';

type SaveFormat = 'sv3ds' | 'switchJksv';

interface SaveRecord {
  savePath: string;
  entryPath: string | null;
  format: SaveFormat;
  slot: number | null;
  displayName: string;
  fileSize: number;
  modifiedAt: number;
  farmerName: string;
  farmName: string;
  favoriteThing: string;
}

interface WriteResult {
  savePath: string;
  format: SaveFormat;
  outputPath: string;
  backupPath: string | null;
  farmerName: string;
  farmName: string;
  favoriteThing: string;
}

const app = document.querySelector<HTMLDivElement>('#app');

if (!app) {
  throw new Error('找不到应用挂载节点');
}

app.innerHTML = `
  <main class="shell">
    <header class="hero" aria-labelledby="app-title">
      <div class="hero-scene" aria-hidden="true"></div>
      <div class="hero-copy">
        <p class="eyebrow">STARDEW SAVE TOOL</p>
        <h1 id="app-title">星露谷物语存档修改器</h1>
        <p class="subtitle">（3DS 与 Switch · 中文存档编辑工具）</p>
      </div>
      <div class="status-pill" id="status-pill" aria-live="polite"><span class="status-dot"></span><span id="status-label">准备扫描</span></div>
    </header>

    <section class="notice">
      <div>
        <strong>安全备份</strong>
        <p>3DS 会先备份原文件；Switch 会保留原 ZIP 并生成新的 JKSV 修改包。</p>
      </div>
    </section>

    <section class="workspace">
      <aside class="panel slots-panel">
        <div class="panel-heading">
          <div class="section-titlebar">
            <h2>选择存档</h2>
            <button class="button button-quiet" id="scan-button" type="button">重新扫描</button>
          </div>
        </div>
        <div class="drive-actions">
          <button class="button button-outline" id="pick-button" type="button">选择内存卡目录</button>
        </div>
        <div class="slot-list" id="slot-list" aria-live="polite"></div>
      </aside>

      <section class="panel editor-panel">
        <div class="panel-heading">
          <div class="section-titlebar">
            <h2>编辑中文名称</h2>
          </div>
        </div>
        <div class="editor-empty" id="editor-empty">
          <p>选择左侧的存档后开始编辑</p>
        </div>
        <form class="editor-form" id="editor-form" hidden>
          <label class="field">
            <span class="field-label">人物名</span>
            <input id="farmer-name" name="farmerName" autocomplete="off" maxlength="15" placeholder="例如：麦麦" />
          </label>
          <label class="field">
            <span class="field-label">农场名</span>
            <input id="farm-name" name="farmName" autocomplete="off" maxlength="12" placeholder="例如：四岔林场" />
          </label>
          <label class="field">
            <span class="field-label">喜欢的事</span>
            <input id="favorite-thing" name="favoriteThing" autocomplete="off" maxlength="12" placeholder="例如：发呆" />
          </label>
          <div class="save-result" id="save-result" aria-live="polite"></div>
          <div class="save-actions">
            <button class="button button-primary" id="save-button" type="submit">保存到内存卡</button>
            <span class="backup-note">根据格式安全备份或生成修改包</span>
          </div>
        </form>
      </section>
    </section>

    <footer class="footer-note">
      <span>本地运行 · 不联网 · 支持 3DS 与 Switch 存档</span>
      <span id="author-label"><span aria-hidden="true">❤️</span> 作者：麦先生说</span>
    </footer>
  </main>
`;

function requiredElement<T extends Element>(selector: string): T {
  const element = document.querySelector<T>(selector);
  if (!element) throw new Error(`修改器界面初始化失败：${selector}`);
  return element;
}

const slotList = requiredElement<HTMLDivElement>('#slot-list');
const editorEmpty = requiredElement<HTMLDivElement>('#editor-empty');
const editorForm = requiredElement<HTMLFormElement>('#editor-form');
const farmerInput = requiredElement<HTMLInputElement>('#farmer-name');
const farmInput = requiredElement<HTMLInputElement>('#farm-name');
const favoriteInput = requiredElement<HTMLInputElement>('#favorite-thing');
const saveButton = requiredElement<HTMLButtonElement>('#save-button');
const scanButton = requiredElement<HTMLButtonElement>('#scan-button');
const pickButton = requiredElement<HTMLButtonElement>('#pick-button');
const statusLabel = requiredElement<HTMLSpanElement>('#status-label');
const statusPill = requiredElement<HTMLDivElement>('#status-pill');
const saveResult = requiredElement<HTMLDivElement>('#save-result');

let saves: SaveRecord[] = [];
let selectedSave: SaveRecord | null = null;
const expandedArchives = new Set<string>();

function setStatus(label: string, kind: 'idle' | 'busy' | 'success' | 'error' = 'idle'): void {
  statusLabel.textContent = label;
  statusPill.dataset.state = kind;
}

function basename(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

function formatSize(bytes: number): string {
  return `${(bytes / 1024).toFixed(1)} KB`;
}

function formatSource(save: SaveRecord): string {
  if (save.format === 'sv3ds' && save.slot !== null) {
    return `3DS 存档 ${save.slot}`;
  }
  return save.entryPath ?? save.displayName;
}

function saveKey(save: SaveRecord): string {
  return `${save.savePath}::${save.entryPath ?? ''}`;
}

function updateSaveAction(): void {
  saveButton.textContent = selectedSave?.format === 'switchJksv' ? '生成 JKSV 修改包' : '保存到内存卡';
}

function createSaveCard(save: SaveRecord): HTMLButtonElement {
  const item = document.createElement('button');
  item.type = 'button';
  item.className = `slot-card${selectedSave && saveKey(selectedSave) === saveKey(save) ? ' selected' : ''}`;
  item.dataset.path = saveKey(save);
  item.title = save.displayName;
  item.innerHTML = `
    <span class="slot-index" aria-hidden="true">${save.slot === null ? 'SW' : String(save.slot).padStart(2, '0')}</span>
    <span class="slot-content">
      <strong class="slot-number"></strong>
      <span class="slot-meta"><span class="slot-farmer"></span><span class="slot-size"></span></span>
    </span>
  `;
  item.querySelector<HTMLElement>('.slot-number')!.textContent = formatSource(save);
  item.querySelector<HTMLElement>('.slot-farmer')!.textContent = save.farmerName || '未命名人物';
  item.querySelector<HTMLElement>('.slot-size')!.textContent = `${save.farmName || '未命名农场'} · ${formatSize(save.fileSize)}`;
  item.addEventListener('click', () => selectSave(save));
  return item;
}

function createArchiveGroup(records: SaveRecord[], index: number): HTMLDivElement {
  const archive = records[0];
  const expanded = expandedArchives.has(archive.savePath);
  const group = document.createElement('div');
  group.className = 'save-group';

  const archiveButton = document.createElement('button');
  archiveButton.type = 'button';
  archiveButton.className = `archive-card${expanded ? ' expanded' : ''}`;
  archiveButton.title = archive.savePath;
  archiveButton.setAttribute('aria-expanded', String(expanded));
  archiveButton.setAttribute('aria-controls', `archive-children-${index}`);
  archiveButton.innerHTML = `
    <span class="slot-index archive-index" aria-hidden="true">ZIP</span>
    <span class="slot-content">
      <strong class="slot-number"></strong>
      <span class="slot-meta"></span>
    </span>
    <span class="archive-arrow" aria-hidden="true">›</span>
  `;
  archiveButton.querySelector<HTMLElement>('.slot-number')!.textContent = basename(archive.savePath);
  archiveButton.querySelector<HTMLElement>('.slot-meta')!.textContent = `${records.length} 个存档 · ${formatSize(archive.fileSize)}`;
  archiveButton.addEventListener('click', () => {
    const wasExpanded = expandedArchives.has(archive.savePath);
    if (wasExpanded) expandedArchives.delete(archive.savePath);
    else expandedArchives.add(archive.savePath);
    if (records.length === 1 && !wasExpanded) {
      selectSave(records[0]);
    } else {
      renderSlots();
    }
  });
  group.append(archiveButton);

  const children = document.createElement('div');
  children.id = `archive-children-${index}`;
  children.className = 'archive-children';
  children.hidden = !expanded;
  for (const save of records) {
    children.append(createSaveCard(save));
  }
  group.append(children);
  return group;
}

function renderSlots(): void {
  slotList.replaceChildren();

  if (saves.length === 0) {
    const empty = document.createElement('div');
    empty.className = 'slot-empty';
    empty.innerHTML = '<p>没有找到支持的存档</p><small>请插入内存卡，或手动选择卡的根目录</small>';
    slotList.append(empty);
    return;
  }

  const renderedArchives = new Set<string>();
  for (const save of saves) {
    if (save.format !== 'switchJksv') {
      slotList.append(createSaveCard(save));
      continue;
    }
    if (renderedArchives.has(save.savePath)) continue;
    const records = saves.filter((candidate) => candidate.format === 'switchJksv' && candidate.savePath === save.savePath);
    renderedArchives.add(save.savePath);
    slotList.append(createArchiveGroup(records, renderedArchives.size));
  }
}

function selectSave(save: SaveRecord): void {
  selectedSave = save;
  if (save.format === 'switchJksv') expandedArchives.add(save.savePath);
  farmerInput.value = save.farmerName;
  farmInput.value = save.farmName;
  favoriteInput.value = save.favoriteThing;
  editorEmpty.hidden = true;
  editorForm.hidden = false;
  saveResult.replaceChildren();
  updateSaveAction();
  renderSlots();
  setStatus(`已选择${formatSource(save)}`);
}

function showResult(message: string, kind: 'success' | 'error'): void {
  saveResult.className = `save-result ${kind}`;
  saveResult.textContent = message;
}

async function scanAll(): Promise<void> {
  setStatus('正在扫描…', 'busy');
  scanButton.disabled = true;
  try {
    saves = await invoke<SaveRecord[]>('scan_saves');
    selectedSave = saves[0] ?? null;
    renderSlots();
    if (selectedSave) selectSave(selectedSave);
    else {
      editorEmpty.hidden = false;
      editorForm.hidden = true;
      setStatus('未找到存档');
    }
  } catch (error) {
    saves = [];
    selectedSave = null;
    renderSlots();
    editorEmpty.hidden = false;
    editorForm.hidden = true;
    setStatus('扫描失败', 'error');
    showResult(String(error), 'error');
  } finally {
    scanButton.disabled = false;
  }
}

async function pickRoot(): Promise<void> {
  const selected = await open({ directory: true, multiple: false });
  if (typeof selected !== 'string') return;

  setStatus('正在读取…', 'busy');
  pickButton.disabled = true;
  try {
    saves = await invoke<SaveRecord[]>('scan_saves_in_root', { root: selected });
    selectedSave = saves[0] ?? null;
    renderSlots();
    if (selectedSave) selectSave(selectedSave);
    else setStatus('该目录没有存档');
  } catch (error) {
    setStatus('读取失败', 'error');
    showResult(String(error), 'error');
  } finally {
    pickButton.disabled = false;
  }
}

editorForm.addEventListener('submit', async (event) => {
  event.preventDefault();
  if (!selectedSave) return;

  const farmerName = farmerInput.value.trim();
  const farmName = farmInput.value.trim();
  const favoriteThing = favoriteInput.value.trim();
  if (!farmerName || !farmName || !favoriteThing) {
    showResult('三个字段都需要填写。', 'error');
    return;
  }

  saveButton.disabled = true;
  setStatus('正在保存…', 'busy');
  saveResult.replaceChildren();
  try {
    const result = await invoke<WriteResult>('write_save', {
      request: {
        savePath: selectedSave.savePath,
        entryPath: selectedSave.entryPath,
        format: selectedSave.format,
        farmerName,
        farmName,
        favoriteThing,
      },
    });
    selectedSave = { ...selectedSave, farmerName: result.farmerName, farmName: result.farmName, favoriteThing: result.favoriteThing };
    saves = saves.map((save) => saveKey(save) === saveKey(selectedSave!) ? selectedSave! : save);
    renderSlots();
    if (result.format === 'switchJksv') {
      showResult(`已生成 ${basename(result.outputPath)}，请将它放回 JKSV 后恢复。`, 'success');
    } else {
      showResult(`保存成功，原存档已备份为 ${result.backupPath ? basename(result.backupPath) : '备份文件'}。`, 'success');
    }
    setStatus('保存成功', 'success');
  } catch (error) {
    showResult(String(error), 'error');
    setStatus('保存失败', 'error');
  } finally {
    saveButton.disabled = false;
  }
});

scanButton.addEventListener('click', () => { void scanAll(); });
pickButton.addEventListener('click', () => { void pickRoot(); });

void scanAll();
