// Run from a temporary copy of resources/app alongside main.js.
const {app,BrowserWindow}=require('electron')
require('./main')
const timeout=setTimeout(()=>{console.error('Timeout');app.exit(1)},45000)
app.whenReady().then(async()=>{
 const w=BrowserWindow.getAllWindows()[0]
 const js=s=>w.webContents.executeJavaScript(s)
 async function wait(s){
  for(let i=0;i<200;i++){
   try{if(await js(s))return}catch{}
   await new Promise(r=>setTimeout(r,100))
  }
  throw Error('Missing '+s)
 }
 await wait("document.querySelectorAll('#examples button').length===54")
 await js("post('sample','pipeline')")
 await wait("typeof active!=='undefined'&&active?.name==='pipeline.cel'")
 await js("receive('run')")
 await wait("!busy&&document.getElementById('output').textContent.includes('120')")
 await js("receive('bench')")
 await wait("!busy&&document.getElementById('output').textContent.includes('median')")
 console.log('Desktop: 54 examples, file loading, execution and benchmark passed')
 clearTimeout(timeout);app.exit(0)
}).catch(e=>{console.error(e);app.exit(1)})
