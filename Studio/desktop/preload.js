const {ipcRenderer,contextBridge}=require('electron')
contextBridge.exposeInMainWorld('webkit',{messageHandlers:{studio:{postMessage:data=>ipcRenderer.send('studio',data)}}})
