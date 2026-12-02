//! ALSA playback. Purist accepts only hw:CARD=...,DEV=... and exact rate/channels.
use crate::common::{err, Result};
use serde_json::{json, Value};
use std::{ffi::{c_char,c_int,c_long,c_uint,c_ulong,c_void,CStr,CString},ptr,time::{Duration,Instant}};

#[link(name="asound")]
extern "C" {
    fn snd_pcm_open(p:*mut *mut c_void,name:*const c_char,stream:c_int,mode:c_int)->c_int;
    fn snd_pcm_close(p:*mut c_void)->c_int;
    fn snd_pcm_type(p:*mut c_void)->c_int;
    fn snd_pcm_hw_params_malloc(p:*mut *mut c_void)->c_int;
    fn snd_pcm_hw_params_free(p:*mut c_void);
    fn snd_pcm_hw_params_any(p:*mut c_void,h:*mut c_void)->c_int;
    fn snd_pcm_hw_params_set_access(p:*mut c_void,h:*mut c_void,a:c_int)->c_int;
    fn snd_pcm_hw_params_set_format(p:*mut c_void,h:*mut c_void,f:c_int)->c_int;
    fn snd_pcm_hw_params_set_rate_resample(p:*mut c_void,h:*mut c_void,on:c_uint)->c_int;
    fn snd_pcm_hw_params_set_rate(p:*mut c_void,h:*mut c_void,r:c_uint,d:c_int)->c_int;
    fn snd_pcm_hw_params_set_rate_near(p:*mut c_void,h:*mut c_void,r:*mut c_uint,d:*mut c_int)->c_int;
    fn snd_pcm_hw_params_set_channels(p:*mut c_void,h:*mut c_void,c:c_uint)->c_int;
    fn snd_pcm_hw_params_set_buffer_time_near(p:*mut c_void,h:*mut c_void,t:*mut c_uint,d:*mut c_int)->c_int;
    fn snd_pcm_hw_params_set_period_time_near(p:*mut c_void,h:*mut c_void,t:*mut c_uint,d:*mut c_int)->c_int;
    fn snd_pcm_hw_params(p:*mut c_void,h:*mut c_void)->c_int;
    fn snd_pcm_hw_params_get_rate(h:*const c_void,r:*mut c_uint,d:*mut c_int)->c_int;
    fn snd_pcm_hw_params_get_channels(h:*const c_void,c:*mut c_uint)->c_int;
    fn snd_pcm_format_value(s:*const c_char)->c_int;
    fn snd_pcm_prepare(p:*mut c_void)->c_int;
    fn snd_pcm_avail_update(p:*mut c_void)->c_long;
    fn snd_pcm_writei(p:*mut c_void,b:*const c_void,n:c_ulong)->c_long;
    fn snd_pcm_wait(p:*mut c_void,ms:c_int)->c_int;
    fn snd_pcm_drain(p:*mut c_void)->c_int;
    fn snd_pcm_drop(p:*mut c_void)->c_int;
    fn snd_strerror(e:c_int)->*const c_char;
}
fn check(n:c_int)->Result<()> {if n<0 {Err(unsafe{CStr::from_ptr(snd_strerror(n))}.to_string_lossy().into_owned())}else{Ok(())}}
struct Params(*mut c_void);
impl Drop for Params {fn drop(&mut self){unsafe{snd_pcm_hw_params_free(self.0)}}}
pub struct Output {
    pcm:*mut c_void,
    pub rate:u32,pub channels:usize,pub valid_bits:u32,pub container_bits:u32,
    pub exclusive:bool,pub integer:bool,pub started:bool,
}
pub fn initialize_thread()->Result<()> {Ok(())}
pub fn valid_device(value:&str)->bool {
    let Some((card,device))=value.strip_prefix("hw:CARD=").and_then(|v|v.split_once(",DEV=")) else{return false};
    !card.is_empty()&&card.len()<=64&&card.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_'||c==b'-')
        &&!device.is_empty()&&device.len()<=3&&device.bytes().all(|c|c.is_ascii_digit())
}
pub fn devices()->Value {
    let mut result=Vec::new();
    if let Ok(text)=std::fs::read_to_string("/proc/asound/pcm") {
        for line in text.lines().filter(|line|line.contains("playback")) {
            let Some((numbers,label))=line.split_once(':') else{continue};
            let Some((card,device))=numbers.trim().split_once('-') else{continue};
            let Ok(card)=card.parse::<u32>() else{continue};let Ok(device)=device.parse::<u32>() else{continue};
            let Ok(card_id)=std::fs::read_to_string(format!("/proc/asound/card{card}/id")) else{continue};
            let id=format!("hw:CARD={},DEV={device}",card_id.trim());if !valid_device(&id){continue}
            let usb=std::path::Path::new(&format!("/proc/asound/card{card}/usbid")).exists();
            result.push(json!({"id":id,"name":format!("{} — {}{}",card_id.trim(),label.trim(),if usb{" · USB DAC"}else{""}),"usb":usb}));
        }
    }
    json!(result)
}
impl Output {
    pub fn open(rate:u32,channels:usize,bits:u32,exclusive:bool,device:&str)->Result<Self>{
        if exclusive&&!valid_device(device){return Err("Chọn USB DAC/thiết bị ALSA hw: trong Settings → Phát nhạc trước khi bật Purist.".into())}
        let output=Self::open_pcm(rate,channels,bits,exclusive,if exclusive{device}else{"default"})?;
        if exclusive&&unsafe{snd_pcm_type(output.pcm)}!=0{return Err("Purist yêu cầu thiết bị ALSA hardware thực, không dùng plugin/mixer.".into())}
        Ok(output)
    }
    fn open_pcm(rate:u32,channels:usize,bits:u32,exclusive:bool,device:&str)->Result<Self>{
        if rate==0||channels==0||channels>32{return Err("Định dạng PCM không hợp lệ.".into())}
        if exclusive&&!matches!(bits,8|16|20|24|32){return Err(format!("Purist không hỗ trợ PCM {bits} bit."))}
        let mut pcm=ptr::null_mut();let name=CString::new(device).map_err(err)?;
        // NONBLOCK plus NO_AUTO_RESAMPLE/CHANNELS/FORMAT. Never use plughw in Purist.
        check(unsafe{snd_pcm_open(&mut pcm,name.as_ptr(),0,if exclusive{1|0x10000|0x20000|0x40000|0x80000}else{1})})
            .map_err(|e|format!("{device}: {e}. DAC có thể đang bị ứng dụng khác/PipeWire giữ; chọn đầu ra khác trong Sound Settings rồi thử lại."))?;
        let mut output=Self{pcm,rate,channels,valid_bits:if exclusive{bits}else{32},container_bits:32,exclusive,integer:true,started:false};
        let mut h=ptr::null_mut();check(unsafe{snd_pcm_hw_params_malloc(&mut h)})?;let params=Params(h);
        unsafe {
            check(snd_pcm_hw_params_any(pcm,h))?;check(snd_pcm_hw_params_set_access(pcm,h,3))?; // RW_INTERLEAVED
            if exclusive{check(snd_pcm_hw_params_set_rate_resample(pcm,h,0))?;}
            let candidates:Vec<(&str,u32,bool)>=if exclusive {
                if bits<=16{vec![("S16_LE",16,true)]}else if bits==24{vec![("S24_3LE",24,true),("S32_LE",32,true)]}else{vec![("S32_LE",32,true)]}
            }else{vec![("FLOAT_LE",32,false),("S32_LE",32,true),("S16_LE",16,true)]};
            let mut selected=None;
            for (name,width,integer) in candidates {
                let f=CString::new(name).unwrap();let format=snd_pcm_format_value(f.as_ptr());
                if snd_pcm_hw_params_set_format(pcm,h,format)>=0 {selected=Some((width,integer));break}
            }
            let (width,integer)=selected.ok_or("DAC không nhận định dạng PCM gốc. Purist đã dừng; không resample/fallback.")?;
            output.container_bits=width;output.integer=integer;if !exclusive{output.valid_bits=width;}
            check(snd_pcm_hw_params_set_channels(pcm,h,channels as u32))?;
            let mut negotiated_rate=rate;let mut direction=0;
            if exclusive{check(snd_pcm_hw_params_set_rate(pcm,h,rate,0))?;}else{check(snd_pcm_hw_params_set_rate_near(pcm,h,&mut negotiated_rate,&mut direction))?;}
            let mut period=10_000;let mut buffer=200_000;
            check(snd_pcm_hw_params_set_period_time_near(pcm,h,&mut period,&mut direction))?;
            check(snd_pcm_hw_params_set_buffer_time_near(pcm,h,&mut buffer,&mut direction))?;
            check(snd_pcm_hw_params(pcm,h))?;
            let mut actual_rate=0;let mut actual_channels=0;
            check(snd_pcm_hw_params_get_rate(h,&mut actual_rate,&mut direction))?;
            check(snd_pcm_hw_params_get_channels(h,&mut actual_channels))?;
            if exclusive&&(actual_rate!=rate||actual_channels as usize!=channels){return Err("DAC thay đổi sample rate/kênh. Purist đã dừng.".into())}
            output.rate=actual_rate;output.channels=actual_channels as usize;
            check(snd_pcm_prepare(pcm))?;
        }
        drop(params);Ok(output)
    }
    pub fn available(&mut self)->Result<usize>{
        if self.started{check(unsafe{snd_pcm_wait(self.pcm,20)})?;}
        let n=unsafe{snd_pcm_avail_update(self.pcm)};
        if n<0{return Err(format!("ALSA: {}. Luồng bị ngắt (xrun/rút DAC); phát lại để mở lại thiết bị.",unsafe{CStr::from_ptr(snd_strerror(n as i32))}.to_string_lossy()))}
        Ok((n as usize).min(2048))
    }
    pub fn write(&mut self,frames:usize,data:&[u8])->Result<()> {
        let stride=self.channels*self.container_bits as usize/8;
        if data.len()!=frames*stride{return Err("Kích thước buffer ALSA không hợp lệ.".into())}
        let mut offset=0;let deadline=Instant::now()+Duration::from_millis(750);
        while offset<frames {
            let n=unsafe{snd_pcm_writei(self.pcm,data[offset*stride..].as_ptr() as _,(frames-offset) as _)};
            if n==-11||n==0{if Instant::now()>=deadline{return Err("ALSA không nhận buffer đúng hạn.".into())}check(unsafe{snd_pcm_wait(self.pcm,20)})?;continue}
            if n<0{check(n as i32)?;}offset+=n as usize;
        }
        self.started=true;Ok(())
    }
    pub fn drain(&mut self)->Result<()> {
        if !self.started{return Ok(())}let deadline=Instant::now()+Duration::from_secs(1);
        loop {let n=unsafe{snd_pcm_drain(self.pcm)};if n==0{self.started=false;return Ok(())}if n!=-11{return check(n)}if Instant::now()>=deadline{return Err("ALSA không phát hết buffer cuối.".into())}std::thread::sleep(Duration::from_millis(10));}
    }
    pub fn pause(&mut self)->Result<()> {self.drain()?;check(unsafe{snd_pcm_prepare(self.pcm)})?;self.started=false;Ok(())}
    pub fn resume(&mut self)->Result<()> {Ok(())}
    pub fn append_sample(&self,sample:f64,bytes:&mut Vec<u8>){if self.integer{super::output::encode_integer(sample,self.valid_bits,self.container_bits,bytes)}else{bytes.extend_from_slice(&(sample as f32).to_le_bytes())}}
}
impl Drop for Output {fn drop(&mut self){unsafe{snd_pcm_drop(self.pcm);snd_pcm_close(self.pcm);}}}

#[cfg(test)]mod tests {
    use super::*;
    #[test]fn purist_rejects_plugins_and_injected_device_names(){
        for name in ["default","pulse","plughw:0,0","hw:0,0","hw:CARD=USB,DEV=0;touch /tmp/x","hw:CARD=USB,DEV=0,FORMAT=S16_LE"]{assert!(!valid_device(name),"{name}");}
        assert!(valid_device("hw:CARD=USB_DAC,DEV=0"));assert!(valid_device("hw:CARD=DAC-2,DEV=12"));
        assert!(Output::open(44100,2,16,true,"default").is_err());
    }
    #[test]fn alsa_null_accepts_real_interleaved_pcm_and_drains(){
        // libasound's null PCM exercises negotiation/write/drain without claiming hardware validation.
        for (rate,bits) in [(44100,16),(48000,24),(96000,24),(192000,32)]{
            let mut output=Output::open_pcm(rate,2,bits,true,"null").unwrap();assert_eq!(output.rate,rate);
            let mut bytes=Vec::new();for i in 0..128{output.append_sample(if i%2==0{0.5}else{-0.5},&mut bytes);}
            output.write(64,&bytes).unwrap();output.pause().unwrap();output.resume().unwrap();output.write(64,&bytes).unwrap();output.drain().unwrap();
        }
    }
}
