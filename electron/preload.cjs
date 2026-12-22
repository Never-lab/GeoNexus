const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('geoNexusDesktop', {
  saveGame: (slot, data, meta) => ipcRenderer.invoke('geonexus:saveGame', { slot, data, meta }),
  loadGame: (slot) => ipcRenderer.invoke('geonexus:loadGame', { slot }),
  listSaves: () => ipcRenderer.invoke('geonexus:listSaves'),
  deleteSave: (slot) => ipcRenderer.invoke('geonexus:deleteSave', { slot }),
  getAppInfo: () => ipcRenderer.invoke('geonexus:getAppInfo'),
  quitApp: () => ipcRenderer.invoke('geonexus:quitApp'),
});
