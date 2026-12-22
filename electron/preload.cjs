const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('geoNexusDesktop', {
  saveGame: (slot, data, meta) => ipcRenderer.invoke('geonexus:saveGame', { slot, data, meta }),
  loadGame: (slot) => ipcRenderer.invoke('geonexus:loadGame', { slot }),
  listSaves: () => ipcRenderer.invoke('geonexus:listSaves'),
  deleteSave: (slot) => ipcRenderer.invoke('geonexus:deleteSave', { slot }),
  getAppInfo: () => ipcRenderer.invoke('geonexus:getAppInfo'),
  setDisplayMode: (mode) => ipcRenderer.invoke('geonexus:setDisplayMode', { mode }),
  getDisplayMode: () => ipcRenderer.invoke('geonexus:getDisplayMode'),
  windowControl: (action) => ipcRenderer.invoke('geonexus:windowControl', { action }),
  quitApp: () => ipcRenderer.invoke('geonexus:quitApp'),
});
