if(window.__LUMA_NATIVE_SMOKE__&&!window.__smokeStarted){
 window.__smokeStarted=true;
 void(async()=>{
  const report={engine:'Rust/Tauri + ALSA null + WebKitGTK',checks:[],errors:[],hardwareDACVerified:false};
  const sleep=ms=>new Promise(r=>setTimeout(r,ms));
  const until=async(fn)=>{const end=Date.now()+15000;while(Date.now()<end){const value=await fn();if(value)return value;await sleep(60)}throw Error('Timed out waiting for playback/UI')};
  const check=(name,value)=>{report.checks.push({name,ok:!!value});if(!value)throw Error(name)};
  try{
   await until(()=>window.music&&document.querySelector('.sidebar'));
   let data=await window.music.bootstrap();check('linuxBootstrap',data.settings.platform==='linux');
   const tracks=await window.music.importFiles();check('importFLACandALAC',tracks.length===2&&tracks.every(t=>t.lossless));
   await window.music.saveSettings({exclusiveMode:false,crossfadeSeconds:0,automix:false});
   await window.music.audioCommand({op:'play',trackId:tracks[0].id,queueIds:tracks.map(t=>t.id)});
   let state=await until(async()=>{let s=await window.music.audioState();return s.playing&&s.decodedFrames>0&&s.position>.05?s:false});
   check('alsaPlayback',state.backend==='ALSA'&&!state.bitPerfect&&state.muted&&!state.error);
   await window.music.audioCommand({op:'pause'});await sleep(80);check('pause',!(await window.music.audioState()).playing);
   await window.music.audioCommand({op:'resume'});check('resume',(await window.music.audioState()).playing);
   await window.music.audioCommand({op:'seek',position:1});state=await window.music.audioState();check('seek',state.position>=1);
   await window.music.audioCommand({op:'next'});check('nextTrack',(await window.music.audioState()).trackId===tracks[1].id);
   const devices=await window.music.audioDevices();check('deviceList',Array.isArray(devices));
   let rejected=false;try{await window.music.saveSettings({alsaDevice:'plughw:0,0'})}catch{rejected=true}check('rejectResamplingPlugin',rejected);
   rejected=false;try{await window.music.saveSettings({exclusiveMode:true,alsaDevice:'hw:CARD=LumaMissingDAC,DEV=0'})}catch{rejected=true}
   state=await window.music.audioState();check('puristFailsWithoutFallback',rejected&&!state.playing&&!state.bitPerfect&&state.requestedMode==='exclusive'&&!!state.error);
   await window.music.saveSettings({exclusiveMode:false,alsaDevice:''});
   await window.music.audioCommand({op:'stop'});
   const settings=[...document.querySelectorAll('button')].find(b=>b.textContent.trim()==='Settings');settings.click();await sleep(150);
   const playback=[...document.querySelectorAll('button')].find(b=>b.textContent.includes('Phát nhạc'));playback.click();await sleep(150);
   check('usbDACPickerRendered',!!document.getElementById('alsa-device'));
   check('puristSwitchRendered',!!document.querySelector('[aria-label="Bật Purist Mode"]'));
   report.ok=true;
  }catch(error){report.ok=false;report.errors.push(String(error));report.lastState=await window.music.audioState().catch(()=>null);}
  await window.__TAURI_INTERNALS__.invoke('music',{action:'smokeReport',args:[report]});
  await window.__TAURI_INTERNALS__.invoke('music',{action:'desktopTest',args:['quit']});
 })();
}
