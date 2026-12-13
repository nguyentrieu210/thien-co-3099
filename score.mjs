// "Gió qua cầu Ngọc" — a 20-bar circular score in D, 80 BPM.
// Offline synthesis: no instrument samples or runtime synthesis costs.
import { mkdirSync, writeFileSync } from 'node:fs';
const out='assets/sound/';
mkdirSync(out,{recursive:true});
const sr=32000, tau=2*Math.PI, {sin,exp,cos,min,max,sqrt}=Math;
let seed=3099;
function noise(){seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/2147483648-1}
const hz=n=>440*2**((n-69)/12);
function studio(sec,loop=false){
 const size=Math.round(sr*sec), L=new Float32Array(size),R=new Float32Array(size);
 function add(at,len,level,pan,voice){
   const a=Math.round(at*sr),l=level*sqrt(1-pan),r=level*sqrt(1+pan);
   for(let k=0;k<len*sr;k++){
      const j=(a+k)%size;if(!loop&&a+k>=size)break;
      let t=k/sr, v=voice(t)*min(1,t*950,(len-t)*32);
      L[j]+=v*l;R[j]+=v*r;
   }
 }
 function bell(at,n,amp,pan=0){
   const f=tau*hz(n);
   add(at,2.6,amp,pan,t=>exp(-2.3*t)*(sin(f*t)+.38*sin(2.005*f*t)*exp(-1.4*t)+.19*sin(f*t*4.13)*exp(-3*t)));
 }
 function space(wet){
   const a=L.slice(),b=R.slice();
   for(let k=0;k<11;k++){
     const lag=Math.round([.064,.091,.121,.161,.207,.264,.354,.462,.563,.75,1.125][k]*sr);
     let l=0,r=0;
     for(let j=0;j<size;j++){
       let x=(j+lag)%size;if(!loop&&j+lag>=size)break;
       l+=.32*((k%2?a[j]:b[j])-l);r+=.32*((k%2?b[j]:a[j])-r);
       L[x]+=wet*l*(k%2?.34:-.14)*exp(-k*.115);R[x]+=wet*r*(k%2?-.16:.33)*exp(-k*.115);
     }
   }
 }
 function save(name,peak){
   let high=.00001,energy=0;
   for(let i=0;i<size;i++){high=max(high,Math.abs(L[i]),Math.abs(R[i]));energy+=L[i]**2+R[i]**2;}
   if(!Number.isFinite(high)||energy<.001)throw Error('Invalid mix '+name);
   const file=Buffer.alloc(44+size*4);
   file.write('RIFF');file.writeUInt32LE(file.length-8,4);file.write('WAVEfmt ',8);
   file.writeUInt32LE(16,16);file.writeUInt16LE(1,20);file.writeUInt16LE(2,22);
   file.writeUInt32LE(sr,24);file.writeUInt32LE(4*sr,28);file.writeUInt16LE(4,32);file.writeUInt16LE(16,34);
   file.write('data',36);file.writeUInt32LE(size*4,40);
   for(let i=0;i<size;i++){
     const gain=32767*peak/high*(loop?1:min(1,i/75,(size-1-i)/800));
     file.writeInt16LE(Math.round(L[i]*gain),44+i*4);
     file.writeInt16LE(Math.round(R[i]*gain),46+i*4);
   }
   writeFileSync(out+name+'.wav',file);
   console.log(name, sec+'s', (20*Math.log10(sqrt(energy/(size*2))*peak/high)).toFixed(1)+' dBFS RMS');
 }
 return {add,bell,space,save};
}
const tune=studio(60,true), beat=.75;
function silk(tone,at,gain,pan){
 let w=tau*hz(tone),soft=0;
 tune.add(at*beat,3.3,gain,pan,t=>{
   let a=w*t+.085*(1-exp(-50*t));
   soft+=.25*(noise()-soft);
   return (1-exp(-350*t))*(exp(-1.66*t)*(.77*sin(a)+.25*sin(a*1.0023))+
     exp(-3.4*t)*(.39*sin(a*2.0007)+.18*sin(a*3.006))+
     exp(-6*t)*(.16*sin(a*4.013)+.065*sin(a*6.01))+.19*soft*exp(-25*t));
 });
}
function flute(at,n,beats,amp){
 let w=tau*hz(n),phi=0,breath=0,len=beats*beat+.09;
 tune.add(at*beat,len,amp,.13,t=>{
    let env=(1-exp(-23*t))*min(1,(len-t)*5.6);
    phi+=w/sr*(1-.025*exp(-32*t)+.0038*sin(tau*4.9*t)*min(1,t*2.3));
    breath+=.32*(noise()-breath);
    return env*(.89+.072*sin(8.7*t))*(sin(phi)+.14*sin(phi*2)+.074*sin(phi*3)+.04*breath*(1+sin(phi)));
 });
}
const chords=[
 [38,45,54,57,64],[35,42,50,54,57],[31,38,47,50,57],[33,40,52,57,62],
 [38,45,50,54,64],[33,40,49,52,59],[35,42,50,54,61],[31,38,47,50,57],
 [38,45,54,57,62],[33,40,52,57,62],[31,38,47,54,57],[33,40,52,59,64],
 [35,42,50,54,62],[31,38,47,50,57],[38,45,54,57,64],[33,40,52,57,59],
 [31,38,47,50,57],[33,40,52,57,62],[38,45,50,54,64],[38,45,52,57,62]
];
chords.forEach((notes,i)=>{
 let start=i*4;
 notes.slice(0,4).forEach((n,j)=>{
   let w=tau*hz(n);
   tune.add(start*beat,4.27,j===0?.17:.079,[-.03,.54,-.47,.25][j],t=>{
      const env=min(1,t*1.63,(4.27-t)*.79);
      return env*(.7*sin(w*t)+.32*sin(1.002*w*t)+.20*sin(2*w*t)+.073*sin(3.003*w*t));
   });
 });
 const pick=i%3===1?[0,2,3,4,2,3,1]:[0,1,2,4,3,2,4];
 pick.forEach((j,k)=>{
   if((i===19&&k>3)||(i%4===3&&k===5))return;
   silk(notes[j]+(j===0?12:0),start+[0,.5,1,1.5,2.5,3,3.5][k]+.011*noise(),[.34,.17,.22,.17,.2,.115,.133][k],-.31+.13*noise());
 });
 if(i%4===0) tune.bell(start*beat+.05,notes[4]+12,.078,.47);
});
// Flute and picked strings answer each other, leaving a breath before the loop.
const phrases=[
 [[0,69,1],[1.5,74,.5],[2,76,.5],[2.5,78,1.3],[4,76,.9],[5,74,1.4],[6.5,69,.5],[7,66,.8]],
 [[0,62,1],[1,66,.5],[1.5,69,1.2],[3,71,.75],[4,69,1.4],[5.5,64,.5],[6,62,1.3]],
 [[0,66,.8],[1,69,1.3],[2.5,71,.43],[3,74,1.68],[5.25,71,.45],[5.75,69,1.4]],
 [[0,66,1.5],[1.5,64,.45],[2,62,1.3],[4,59,.7],[5,62,.5],[5.5,66,.75],[6.5,69,1.1]],
 [[0,74,1.4],[1.5,76,.33],[2,78,.85],[3,76,.47],[3.5,74,1.6],[5.5,69,.5],[6,71,.8],[7,69,.4]],
 [[0,66,1.8],[2,69,.8],[3,71,1.6],[5,69,.6],[6,64,1.4]],
 [[0,71,1.5],[1.5,74,.4],[2,76,1.2],[3.5,78,.44],[4,81,1.3],[5.5,78,.47],[6,74,1.42]],
 [[0,76,.9],[1,74,.8],[2,69,1.63],[4,64,1.41],[5.5,66,.44],[6,69,1.55]],
 [[0,71,1.4],[1.5,69,.4],[2,66,1.37],[4,64,1.36],[5.5,62,.4],[6,64,1.32]],
 [[0,62,2.84],[3,57,.8],[4,62,1.4],[5.5,69,.65]]
];
phrases.forEach((bar,i)=>bar.forEach(([a,n,d])=>{
 const t=i*8+a;
 if([0,3,5,9].includes(i)){silk(n,t,.35,.28);if(d>1.2)silk(n-12,t+.06,.13,-.32);}
 else flute(t,n,d,d<.55?.124:.177);
}));
tune.space(.47);tune.save('gio-qua-cau-ngoc',.84);
for(const [name,notes] of [['meet',[66,69,74]],['seal',[74,81,86,88]],['end',[62,69,74,78,81,86]]]){
 const m=studio(3.8);
 notes.forEach((n,i)=>m.bell(i*.142,n,.83**i,.38*sin(i*4)));
 m.space(.41);m.save(name,.71);
}
for(const name of ['step','splash','leap','land']){
 const air=name==='leap', water=name==='splash', duration=air?1.1:water?.52:.27;
 const fx=studio(duration);
 for(let j=0;j<2;j++){
   let low=0,body=0;
   fx.add(j*.014,duration-.015,1,j===0?-.51:.51,t=>{
     low+=(noise()-low)*(air?.031+.088*sin(3*t)**2:water?.33:.15);
     body+=.017*(low-body);
     if(air) return (low-body)*sin(Math.PI*t/duration)**2*exp(-2.5*t)+.006*sin(tau*(193*t+260*t*t))*sin(3*t)**2;
     let punch=sin(tau*(91*t+.83*(1-exp(-46*t))))*exp(-32*t);
     return water?low*exp(-10*t):.34*punch+low*exp(-24*t)+.19*noise()*exp(-85*t);
   });
 }
 if(water)for(let i=0;i<20;i++){
   let f=520+noise()*360;
   fx.add(.14+.11*noise(),.12,.095,.6*noise(),t=>exp(-31*t)*sin(tau*f*t*(1+4*t)));
 }
 fx.save(name,air?.64:.69);
}
