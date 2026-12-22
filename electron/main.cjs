const { app, BrowserWindow, ipcMain, screen } = require('electron');
const path = require('path');
const fs = require('fs');

const PROJECT_ROOT = path.resolve(__dirname, '..');
// Portable builds extract to a temp folder; saves must sit next to the downloaded exe.
const PORTABLE_BASE = app.isPackaged
  ? process.env.PORTABLE_EXECUTABLE_DIR || path.dirname(process.execPath)
  : PROJECT_ROOT;
const USER_DATA_DIR = path.join(PORTABLE_BASE, '_userdata');
const SAVES_DIR = path.join(PORTABLE_BASE, 'saves');
const DISPLAY_MODE_FILE = path.join(USER_DATA_DIR, 'display-mode.json');
const VALID_DISPLAY_MODES = new Set(['fullscreen', 'borderless', 'windowed']);

// Keep Electron caches, userData, and saves local alongside the app
fs.mkdirSync(USER_DATA_DIR, { recursive: true });
fs.mkdirSync(SAVES_DIR, { recursive: true });
app.setPath('userData', USER_DATA_DIR);

const IS_SMOKE_TEST = process.argv.some((a) => a.startsWith('--smoke-test='));
let currentDisplayMode = 'fullscreen';

function loadSavedDisplayMode() {
  try {
    if (fs.existsSync(DISPLAY_MODE_FILE)) {
      const parsed = JSON.parse(fs.readFileSync(DISPLAY_MODE_FILE, 'utf8'));
      if (parsed && VALID_DISPLAY_MODES.has(parsed.mode)) {
        return parsed.mode;
      }
    }
  } catch {
    // Fallback to fullscreen if file is missing or malformed
  }
  return 'fullscreen';
}

function persistDisplayMode(mode) {
  try {
    fs.writeFileSync(DISPLAY_MODE_FILE, JSON.stringify({ mode }), 'utf8');
  } catch {
    // Ignore write failures
  }
}

function getWindowedBounds(display) {
  const area = display.workArea;
  const width = Math.max(1120, Math.min(1480, area.width - 40));
  const height = Math.max(700, Math.min(920, area.height - 40));
  const x = Math.round(area.x + (area.width - width) / 2);
  const y = Math.round(area.y + (area.height - height) / 2);
  return { x, y, width, height };
}

function applyDisplayMode(win, mode, persist = true) {
  if (!win || win.isDestroyed()) return currentDisplayMode;
  const safeMode = VALID_DISPLAY_MODES.has(mode) ? mode : 'fullscreen';
  currentDisplayMode = safeMode;
  if (persist) {
    persistDisplayMode(safeMode);
  }

  let display;
  try {
    display = screen.getDisplayMatching(win.getBounds());
  } catch {
    display = screen.getPrimaryDisplay();
  }

  if (safeMode === 'fullscreen') {
    if (win.isMaximized()) win.unmaximize();
    win.setResizable(true);
    win.setFullScreen(true);
  } else if (safeMode === 'borderless') {
    if (win.isFullScreen()) win.setFullScreen(false);
    if (win.isMaximized()) win.unmaximize();
    win.setResizable(false);
    win.setBounds(display.bounds, false);
  } else {
    if (win.isFullScreen()) win.setFullScreen(false);
    if (win.isMaximized()) win.unmaximize();
    win.setResizable(true);
    win.setBounds(getWindowedBounds(display), false);
  }

  return safeMode;
}

function sanitizeSlot(slot) {
  return String(slot || 'autosave')
    .replace(/[^a-zA-Z0-9_-]/g, '_')
    .slice(0, 64) || 'autosave';
}

function createWindow() {
  const smokeFlag = process.argv.find((a) => a.startsWith('--smoke-test='));
  const isSmoke = Boolean(smokeFlag);
  const initialMode = isSmoke ? 'windowed' : loadSavedDisplayMode();
  currentDisplayMode = initialMode;

  const primaryDisplay = screen.getPrimaryDisplay();
  const initialBounds =
    initialMode === 'borderless'
      ? primaryDisplay.bounds
      : isSmoke
        ? { width: 1480, height: 920 }
        : getWindowedBounds(primaryDisplay);

  const win = new BrowserWindow({
    ...(initialBounds.x !== undefined ? { x: initialBounds.x, y: initialBounds.y } : {}),
    width: initialBounds.width,
    height: initialBounds.height,
    minWidth: 1120,
    minHeight: 700,
    backgroundColor: '#13181e',
    title: 'GeoNexus 2026 — Simulatore Geopolitico Globale',
    frame: isSmoke,
    fullscreen: !isSmoke && initialMode === 'fullscreen',
    resizable: isSmoke || initialMode !== 'borderless',
    autoHideMenuBar: true,
    show: false,
    webPreferences: {
      preload: path.join(__dirname, 'preload.cjs'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: false,
      webgl: true,
    },
  });

  win.once('ready-to-show', () => {
    if (!isSmoke && initialMode === 'borderless') {
      win.setBounds(primaryDisplay.bounds, false);
    }
    win.show();
  });

  const devUrl = process.env.GEONEXUS_DEV_URL;
  if (devUrl) {
    win.loadURL(devUrl);
  } else {
    win.loadFile(path.join(PROJECT_ROOT, 'dist', 'index.html'));
  }

  if (smokeFlag) {
    const outDir = smokeFlag.slice('--smoke-test='.length);
    const errors = [];
    win.webContents.on('console-message', (_e, level, message) => {
      if (level >= 3) errors.push(message);
    });
    win.webContents.on('render-process-gone', (_e, details) => {
      errors.push(`render-process-gone: ${details.reason}`);
    });
    win.webContents.once('did-finish-load', async () => {
      try {
        await new Promise((r) => setTimeout(r, 2600));
        const menuInfo = await win.webContents.executeJavaScript(`(() => {
          const canvas = document.querySelector('canvas');
          return {
            title: document.title,
            rootHtmlLen: document.getElementById('root')?.innerHTML.length || 0,
            canvasW: canvas ? canvas.width : 0,
            canvasH: canvas ? canvas.height : 0,
            h1: document.querySelector('h1')?.textContent || ''
          };
        })()`);
        fs.mkdirSync(outDir, { recursive: true });
        const img1 = await win.webContents.capturePage();
        fs.writeFileSync(path.join(outDir, 'smoke_menu.png'), img1.toPNG());

        // Open Nation Setup from the 2-step Main Menu ("Nuova Partita")
        await win.webContents.executeJavaScript(`(() => {
          const btns = Array.from(document.querySelectorAll('button'));
          const newGameBtn = btns.find(b => b.textContent && b.textContent.includes('Nuova Partita'));
          if (newGameBtn) newGameBtn.click();
        })()`);
        await new Promise((r) => setTimeout(r, 600));
        const imgNewGame = await win.webContents.capturePage();
        fs.writeFileSync(path.join(outDir, 'smoke_new_game.png'), imgNewGame.toPNG());

        // Click "Inizia Simulazione 2026" and capture in-game HUD + strategic map
        await win.webContents.executeJavaScript(`(() => {
          const btns = Array.from(document.querySelectorAll('button'));
          const startBtn = btns.find(b => b.textContent && b.textContent.includes('Inizia Simulazione'));
          if (startBtn) startBtn.click();
        })()`);
        await new Promise((r) => setTimeout(r, 2200));
        const img2 = await win.webContents.capturePage();
        fs.writeFileSync(path.join(outDir, 'smoke_ingame.png'), img2.toPNG());

        // Click Governo tab to inspect Cabinet, Ministers & Portraits
        await win.webContents.executeJavaScript(`(() => {
          const btns = Array.from(document.querySelectorAll('.nav-rail-btn'));
          const govBtn = btns.find(b => b.textContent && b.textContent.includes('Governo'));
          if (govBtn) govBtn.click();
        })()`);
        await new Promise((r) => setTimeout(r, 900));
        const imgGov = await win.webContents.capturePage();
        fs.writeFileSync(path.join(outDir, 'smoke_government.png'), imgGov.toPNG());

        // Click Politica tab to inspect Parliament Hemicycle too
        await win.webContents.executeJavaScript(`(() => {
          const btns = Array.from(document.querySelectorAll('.nav-rail-btn'));
          const polBtn = btns.find(b => b.textContent && b.textContent.includes('Politica'));
          if (polBtn) polBtn.click();
        })()`);
        await new Promise((r) => setTimeout(r, 900));
        const img3 = await win.webContents.capturePage();
        fs.writeFileSync(path.join(outDir, 'smoke_politics.png'), img3.toPNG());

        fs.writeFileSync(
          path.join(outDir, 'smoke_result.json'),
          JSON.stringify({ menuInfo, errors }, null, 2),
          'utf8'
        );
        console.log('SMOKE_RESULT:', JSON.stringify({ menuInfo, errors }));
        app.exit(errors.length > 0 ? 2 : 0);
      } catch (err) {
        fs.mkdirSync(outDir, { recursive: true });
        fs.writeFileSync(
          path.join(outDir, 'smoke_result.json'),
          JSON.stringify({ exception: String(err) }, null, 2),
          'utf8'
        );
        console.error('SMOKE_EXCEPTION:', err);
        app.exit(3);
      }
    });
  }

  return win;
}

ipcMain.handle('geonexus:saveGame', async (_event, { slot, data, meta }) => {
  try {
    const safe = sanitizeSlot(slot);
    const filePath = path.join(SAVES_DIR, `${safe}.json`);
    const payload = {
      version: '1.1.0',
      slot: safe,
      savedAt: new Date().toISOString(),
      meta: meta || {},
      data,
    };
    fs.writeFileSync(filePath, JSON.stringify(payload), 'utf8');
    return { ok: true, slot: safe, filePath };
  } catch (err) {
    return { ok: false, error: err instanceof Error ? err.message : String(err) };
  }
});

ipcMain.handle('geonexus:loadGame', async (_event, { slot }) => {
  try {
    const safe = sanitizeSlot(slot);
    const filePath = path.join(SAVES_DIR, `${safe}.json`);
    if (!fs.existsSync(filePath)) {
      return { ok: false, error: 'Salvataggio non trovato' };
    }
    const raw = fs.readFileSync(filePath, 'utf8');
    const parsed = JSON.parse(raw);
    return { ok: true, payload: parsed };
  } catch (err) {
    return { ok: false, error: err instanceof Error ? err.message : String(err) };
  }
});

ipcMain.handle('geonexus:listSaves', async () => {
  try {
    const files = fs.readdirSync(SAVES_DIR).filter((f) => f.endsWith('.json'));
    const saves = [];
    for (const file of files) {
      try {
        const raw = fs.readFileSync(path.join(SAVES_DIR, file), 'utf8');
        const parsed = JSON.parse(raw);
        saves.push({
          slot: parsed.slot || file.replace(/\.json$/, ''),
          savedAt: parsed.savedAt || '',
          meta: parsed.meta || {},
        });
      } catch {
        // Ignore corrupted file
      }
    }
    saves.sort((a, b) => String(b.savedAt).localeCompare(String(a.savedAt)));
    return { ok: true, saves };
  } catch (err) {
    return { ok: false, saves: [], error: err instanceof Error ? err.message : String(err) };
  }
});

ipcMain.handle('geonexus:deleteSave', async (_event, { slot }) => {
  try {
    const safe = sanitizeSlot(slot);
    const filePath = path.join(SAVES_DIR, `${safe}.json`);
    if (fs.existsSync(filePath)) {
      fs.unlinkSync(filePath);
    }
    return { ok: true };
  } catch (err) {
    return { ok: false, error: err instanceof Error ? err.message : String(err) };
  }
});

ipcMain.handle('geonexus:getAppInfo', async () => ({
  version: '1.1.0',
  isDesktop: true,
  savesDir: SAVES_DIR,
  projectRoot: PROJECT_ROOT,
}));

ipcMain.handle('geonexus:setDisplayMode', (event, { mode }) => {
  if (IS_SMOKE_TEST) {
    return { ok: true, mode: 'windowed' };
  }
  const win = BrowserWindow.fromWebContents(event.sender) || BrowserWindow.getAllWindows()[0];
  const applied = applyDisplayMode(win, mode, true);
  return { ok: true, mode: applied };
});

ipcMain.handle('geonexus:getDisplayMode', (event) => {
  const win = BrowserWindow.fromWebContents(event.sender) || BrowserWindow.getAllWindows()[0];
  return {
    ok: true,
    mode: currentDisplayMode,
    isMaximized: win && !win.isDestroyed() ? win.isMaximized() : false,
  };
});

ipcMain.handle('geonexus:windowControl', (event, { action }) => {
  const win = BrowserWindow.fromWebContents(event.sender) || BrowserWindow.getAllWindows()[0];
  if (!win || win.isDestroyed()) return { ok: false };
  if (action === 'minimize') {
    win.minimize();
  } else if (action === 'toggleMaximize') {
    if (win.isMaximized()) {
      win.unmaximize();
    } else {
      win.maximize();
    }
  } else if (action === 'close') {
    win.close();
  }
  return { ok: true, isMaximized: !win.isDestroyed() && win.isMaximized() };
});

ipcMain.handle('geonexus:quitApp', () => {
  app.quit();
  return { ok: true };
});

app.whenReady().then(() => {
  createWindow();

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) {
      createWindow();
    }
  });
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') {
    app.quit();
  }
});
