{
 const BK='dop-fm-bank-v1';
 const P=window.POOL||[];
 const byId={};P.forEach(q=>byId[q.id]=q);
 const DOMS=[1,2,3,4,5,6];
 const DN={1:'SDLC automation',2:'Config + IaC',3:'Resilience',4:'Monitoring',5:'Incident response',6:'Security'};
 const QUOTA={1:17,2:13,3:11,4:11,5:10,6:13};const HQ={1:7,2:5,3:5,4:4,5:4,6:5};
 let B={q:{},mocks:[],run:null};
 try{const r=localStorage.getItem(BK);if(r){const o=JSON.parse(r);B.q=o.q||{};B.mocks=o.mocks||[];B.run=o.run||null;}}catch(e){}
 const saveB=()=>{try{localStorage.setItem(BK,JSON.stringify(B));}catch(e){}};
 const rnd=n=>Math.floor(Math.random()*n);
 const shuffle=a=>{a=a.slice();for(let i=a.length-1;i>0;i--){const j=rnd(i+1);const t=a[i];a[i]=a[j];a[j]=t;}return a;};
 const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
 const $=id=>document.getElementById(id);
 const cardName=id=>{const el=document.querySelector('#'+id+' .rx');const h=document.querySelector('#'+id+' h3')||document.querySelector('#'+id+' h2');return (el?el.textContent+' ':'')+(h?h.textContent:id);};
 const mmss=s=>{s=Math.max(0,Math.round(s));const h=Math.floor(s/3600),m=Math.floor(s%3600/60),x=s%60;return (h?h+':'+String(m).padStart(2,'0'):m)+':'+String(x).padStart(2,'0');};
 const kind=q=>q.t||'mc';
 const domBlank=()=>{const d={};DOMS.forEach(k=>d[k]=[0,0]);return d;};

 /* ---------- building sessions ---------- */
 const makeItem=q=>{
  let vi=0;
  if(q.v.length>1){const last=B.q[q.id]&&B.q[q.id].lv;do{vi=rnd(q.v.length);}while(vi===last);}
  return {id:q.id,vi:vi,order:shuffle(q.o.map((_,i)=>i)),pick:[],flag:false,conf:null,done:false};
 };
 const weight=(q,focus)=>{
  const s=B.q[q.id];const seen=s?s.s:0;const wrong=s&&s.w;
  let w=Math.random();
  if(focus==='new')w+=seen?0:2;
  else if(focus==='missed')w+=wrong?3:(seen&&s.c<s.s?1.5:0);
  else w+=(seen?0:0.4)+(wrong?0.6:0);
  return w;
 };
 const draw=(list,n,focus)=>list.map(q=>[weight(q,focus),q]).sort((a,b)=>b[0]-a[0]).slice(0,n).map(x=>x[1]);
 const typeOk=q=>cfg.diff==='all'||(cfg.diff==='hard'?q.h:cfg.diff==='seq'?!!q.t:!q.h&&!q.t);

 /* ---------- answer logic ---------- */
 const need=q=>kind(q)==='mc'?(q.n||1):q.o.length;
 const answered=it=>{const q=byId[it.id];if(kind(q)==='match')return it.pick.filter(x=>x!=null&&x>=0).length===q.o.length;if(kind(q)==='order')return it.pick.length===q.o.length;return it.pick.length===(q.n||1);};
 const touched=it=>it.pick.some(x=>x!=null&&x>=0);
 const isRight=it=>{const q=byId[it.id];const k=kind(q);
  if(k==='order')return it.pick.length===q.o.length&&it.pick.every((p,i)=>p===i);
  if(k==='match')return q.o.every((_,i)=>it.pick[i]===i);
  const v=q.v[it.vi];return it.pick.length===v.a.length&&it.pick.every(p=>v.a.includes(p));};

 /* ---------- runner state ---------- */
 let R=null,tick=null;
 const runner=$('runner');
 const open=()=>{runner.classList.add('open');document.body.style.overflow='hidden';runner.focus();};
 const closeRunner=()=>{runner.classList.remove('open');document.body.style.overflow='';clearInterval(tick);tick=null;
  if(R&&R.mode==='mock'&&!R.submitted){B.run=R;saveB();}R=null;renderPractice();};

 const startQuiz=(n,dom,focus,cards)=>{
  let list=P.filter(q=>(!dom||q.d===dom)&&(!cards||cards.includes(q.c))&&(cards||typeOk(q)));
  if(!list.length)list=P.slice();
  const picks=draw(list,Math.min(n,list.length),focus);
  R={mode:'quiz',items:shuffle(picks).map(makeItem),i:0,submitted:false,t0:Date.now(),limit:0};
  open();render();
 };
 const startMock=timed=>{
  let items=[];
  for(const d of DOMS){const hs=draw(P.filter(q=>q.d===d&&q.h),HQ[d],'mix');items=items.concat(hs,draw(P.filter(q=>q.d===d&&!q.h),QUOTA[d]-hs.length,'mix'));}
  R={mode:'mock',items:shuffle(items).map(makeItem),i:0,submitted:false,t0:Date.now(),limit:timed?180*60:0,showGrid:false};
  B.run=R;saveB();open();render();startTick();
 };
 const resumeMock=()=>{if(!B.run)return;R=B.run;R.showGrid=false;open();render();startTick();};
 const startTick=()=>{clearInterval(tick);tick=setInterval(()=>{if(!R)return;updTime();
  if(R.mode==='mock'&&R.limit&&!R.submitted&&left()<=0){submit();}},1000);};
 const left=()=>R.limit-(Date.now()-R.t0)/1000;
 const updTime=()=>{const t=$('rTime');if(!R||R.mode!=='mock'||R.submitted){t.textContent='';return;}
  t.textContent=R.limit?mmss(left())+' left':mmss((Date.now()-R.t0)/1000)+' elapsed';
  t.classList.toggle('low',!!R.limit&&left()<300);};

 const record=it=>{const s=B.q[it.id]||{s:0,c:0};const ok=isRight(it);s.s++;if(ok)s.c++;s.w=!ok;s.lv=it.vi;B.q[it.id]=s;};

 /* ---------- rendering a question ---------- */
 const metaHTML=(q,reveal,num,total)=>'<div class="qmeta">'+(num?'Question '+num+(total?' of '+total:''):'')+(reveal?' · <span class="dtag">Domain '+q.d+' · '+DN[q.d]+(q.h?' · exam-hard':'')+(q.t?' · '+q.t+'ing':'')+'</span>':'')+'</div>';
 const footHTML=(q,it,reveal)=>{if(!reveal)return '';const v=q.v[it.vi],right=isRight(it);
  return '<div class="verdict '+(right?'good':'bad')+'"><b>'+(right?'Right.':'Not this time.')+'</b> '+esc(v.w)+(it.conf==='sure'&&!right?' <i>You marked this "sure": worth re-reading the card.</i>':'')+'</div><p class="revlink"><a href="#'+q.c+'" data-goto="'+q.c+'">Review: '+esc(cardName(q.c))+'</a></p>';};
 const qHTML=(it,reveal,num,total)=>{
  const q=byId[it.id],v=q.v[it.vi],k=kind(q);
  let h=metaHTML(q,reveal,num,total)+'<p class="stem">'+esc(v.s)+'</p>';
  if(k==='order'){
   h+='<p class="choose">Tap the steps in order, first to last. Tap again to undo.</p><div class="opts">';
   it.order.forEach(oi=>{const pos=it.pick.indexOf(oi);let cls='opt'+(pos>-1?' sel':'');
    if(reveal)cls+=(pos===oi?' ok':' no');
    const lab=reveal?String(oi+1):(pos>-1?String(pos+1):'·');
    h+='<button type="button" class="'+cls+'" data-oi="'+oi+'"'+(reveal?' disabled':'')+'><span class="L">'+lab+'</span><span class="T">'+esc(q.o[oi][0])+(reveal&&pos!==oi?'<span class="E">You placed this '+(pos>-1?'at '+(pos+1):'nowhere')+'.</span>':'')+'</span></button>';});
   h+='</div>';
  }else if(k==='match'){
   h+='<p class="choose">Match every item. All pairs must be right.</p><div class="mlist">';
   q.o.forEach((o,i)=>{const p=it.pick[i];const good=p===i;
    h+='<div class="mrow'+(reveal?(good?' ok':' no'):'')+'"><span>'+esc(o[0])+'</span><select data-mi="'+i+'" aria-label="Answer for: '+esc(o[0])+'"'+(reveal?' disabled':'')+'><option value="-1">Choose…</option>'+it.order.map(ai=>'<option value="'+ai+'"'+(p===ai?' selected':'')+'>'+esc(q.o[ai][1])+'</option>').join('')+'</select>'+(reveal&&!good?'<span class="E">Answer: '+esc(o[1])+'</span>':'')+'</div>';});
   h+='</div>';
  }else{
   const n=q.n||1;
   if(n>1)h+='<p class="choose">Choose '+n+'.</p>';
   h+='<div class="opts">';
   it.order.forEach((oi,kk)=>{
    const o=q.o[oi],sel=it.pick.includes(oi),ok=v.a.includes(oi);
    let cls='opt'+(sel?' sel':'');
    if(reveal)cls+=ok?' ok':(sel?' no':' dim');
    const W=o[2]?esc(o[2].replace(/[.\s]+$/,'')):'';
    const ex=reveal?'<span class="E"><b>'+(ok?'Correct. ':(sel?'Your pick. ':''))+'</b>'+esc(o[1])+'</span>'+(W?'<span class="W">'+(ok?'<b>Pick this when</b> ':'<b>When it fits:</b> ')+W+'.</span>':''):'';
    h+='<button type="button" class="'+cls+'" data-oi="'+oi+'"'+(reveal?' disabled':'')+' aria-pressed="'+sel+'"><span class="L">'+String.fromCharCode(65+kk)+'</span><span class="T">'+esc(o[0])+ex+'</span></button>';
   });
   h+='</div>';
  }
  return h+footHTML(q,it,reveal);
 };
 const confHTML=it=>'<div class="conf" role="group" aria-label="Confidence"><span>How sure?</span><button type="button" class="chip'+(it.conf==='sure'?' on':'')+'" data-conf="sure">Sure</button><button type="button" class="chip'+(it.conf==='unsure'?' on':'')+'" data-conf="unsure">Not sure</button></div>';

 const render=()=>{
  if(!R)return;
  const it=R.items[R.i],N=R.items.length;
  $('rMode').textContent=R.mode==='mock'?'Mock exam':'Quick quiz';
  $('rGrid').style.display=R.mode==='mock'&&!R.submitted?'':'none';
  updTime();
  if(R.submitted){renderResults();return;}
  $('rPos').textContent=(R.i+1)+' / '+N+(R.mode==='mock'?' · '+R.items.filter(answered).length+' done':'');
  let body='';
  if(R.mode==='mock'&&R.showGrid){
   body='<h3 class="rh">Questions</h3><div class="pal">'+R.items.map((x,k)=>'<button type="button" class="pb'+(answered(x)?' a':'')+(x.flag?' f':'')+(k===R.i?' cur':'')+'" data-jump="'+k+'">'+(k+1)+'</button>').join('')+'</div><p class="note">Filled = answered · coral = flagged.</p>';
  }else if(R.confirm){
   const un=R.items.filter(x=>!answered(x)).length,fl=R.items.filter(x=>x.flag).length;
   body='<h3 class="rh">Submit the exam?</h3><p>'+un+' unanswered (scored as wrong) · '+fl+' flagged.</p>';
  }else{
   body=qHTML(it,R.mode==='quiz'&&it.done,R.i+1,N)+(R.mode==='quiz'&&it.done?'':confHTML(it));
  }
  $('rBody').innerHTML=body;
  let f='';
  if(R.confirm){f='<button type="button" class="btn ghost" data-act="back">Keep going</button><button type="button" class="btn" data-act="submit">Submit</button>';}
  else if(R.mode==='quiz'){
   if(!it.done)f='<button type="button" class="btn" data-act="check"'+(answered(it)?'':' disabled')+'>Check answer</button>';
   else f='<button type="button" class="btn" data-act="next">'+(R.i<N-1?'Next question':'See summary')+'</button>';
  }else{
   f='<button type="button" class="btn ghost" data-act="prev"'+(R.i?'':' disabled')+'>Back</button><button type="button" class="btn ghost'+(it.flag?' flagged':'')+'" data-act="flag">'+(it.flag?'Flagged':'Flag')+'</button>'+(R.i<N-1?'<button type="button" class="btn" data-act="next">Next</button>':'')+'<button type="button" class="btn'+(R.i<N-1?' ghost':'')+'" data-act="ask">Submit</button>';
  }
  $('rFoot').innerHTML=f;
  $('rBody').parentElement.scrollTop=0;
 };
 const tally=()=>{const dom=domBlank();let c=0;R.items.forEach(x=>{const d=byId[x.id].d;dom[d][1]++;if(isRight(x)){dom[d][0]++;c++;}});return {c:c,n:R.items.length,dom:dom};};
 const submit=()=>{R.submitted=true;R.confirm=false;R.t1=Date.now();R.items.forEach(x=>{if(touched(x))record(x);});
  R.result=tally();
  if(R.mode==='mock'){const r=R.result;B.mocks.unshift({t:Date.now(),c:r.c,n:r.n,dom:r.dom,timed:!!R.limit,secs:Math.round((R.t1-R.t0)/1000)});B.mocks=B.mocks.slice(0,20);B.run=null;}
  saveB();R.filter='wrong';R.showGrid=false;render();};
 const submitQuiz=()=>{R.submitted=true;R.t1=Date.now();R.result=tally();R.filter='all';render();};

 const renderResults=()=>{
  const res=R.result,pct=Math.round(100*res.c/res.n);
  $('rPos').textContent='Results';
  const sureWrong=R.items.filter(x=>x.conf==='sure'&&!isRight(x)).length;
  let h='<div class="score-big"><b>'+pct+'%</b><span>'+res.c+' of '+res.n+' correct'+(R.mode==='mock'?' · '+mmss((R.t1-R.t0)/1000)+' used':'')+'</span></div>';
  h+='<div class="dom">'+DOMS.filter(d=>res.dom[d][1]).map(d=>{const p=Math.round(100*res.dom[d][0]/res.dom[d][1]);return '<div class="drow"><span>'+d+' · '+DN[d]+' <b>'+res.dom[d][0]+'/'+res.dom[d][1]+'</b></span><div class="bar"><i style="width:'+p+'%"></i></div></div>';}).join('')+'</div>';
  if(sureWrong)h+='<p class="note"><b>'+sureWrong+'</b> answered "sure" but wrong. These are your blind spots, so review them first.</p>';
  h+='<div class="seg" role="group" aria-label="Review filter">'+[['wrong','Wrong'],['flag','Flagged'],['all','All']].map(f=>'<button type="button" class="chip'+(R.filter===f[0]?' on':'')+'" data-filter="'+f[0]+'">'+f[1]+'</button>').join('')+'</div>';
  const list=R.items.map((x,k)=>[x,k]).filter(([x])=>R.filter==='all'||(R.filter==='wrong'&&!isRight(x))||(R.filter==='flag'&&x.flag));
  h+=list.length?list.map(([x,k])=>'<div class="revq">'+qHTML(x,true,k+1,res.n)+'</div>').join(''):'<p class="note">Nothing here.</p>';
  $('rBody').innerHTML=h;
  $('rFoot').innerHTML='<button type="button" class="btn ghost" data-act="close">Close</button><button type="button" class="btn" data-act="again">'+(R.mode==='mock'?'New mock exam':'Another quiz')+'</button>';
 };

 /* ---------- events ---------- */
 runner.addEventListener('change',e=>{
  const s=e.target.closest('select[data-mi]');if(!s||!R)return;const it=R.items[R.i];
  it.pick[+s.dataset.mi]=+s.value;if(R.mode==='mock')saveB();
  const keep=s.dataset.mi;render();const again=runner.querySelector('select[data-mi="'+keep+'"]');if(again)again.focus();
 });
 runner.addEventListener('click',e=>{
  if(!R)return;const t=e.target.closest('button,a');if(!t)return;const it=R.items[R.i];
  if(t.dataset.goto){e.preventDefault();const id=t.dataset.goto;closeRunner();const el=document.getElementById(id);if(el){const s=document.getElementById('q');if(s&&s.value){s.value='';s.dispatchEvent(new Event('input'));}el.scrollIntoView({block:'start'});}return;}
  if(t.dataset.oi!==undefined&&!t.disabled){
   const oi=+t.dataset.oi,q=byId[it.id],k=kind(q);
   if(k==='order'){const p=it.pick.indexOf(oi);if(p>=0)it.pick.splice(p,1);else it.pick.push(oi);}
   else{const n=q.n||1;if(n===1)it.pick=[oi];else{const p=it.pick.indexOf(oi);if(p>=0)it.pick.splice(p,1);else if(it.pick.length<n)it.pick.push(oi);}}
   if(R.mode==='mock')saveB();render();return;}
  if(t.dataset.conf){it.conf=it.conf===t.dataset.conf?null:t.dataset.conf;if(R.mode==='mock')saveB();render();return;}
  if(t.dataset.jump!==undefined){R.i=+t.dataset.jump;R.showGrid=false;render();return;}
  if(t.dataset.filter){R.filter=t.dataset.filter;render();return;}
  const a=t.dataset.act;if(!a)return;
  if(a==='check'){it.done=true;record(it);saveB();render();}
  else if(a==='next'){if(R.mode==='quiz'&&R.i===R.items.length-1){submitQuiz();}else{R.i++;if(R.mode==='mock')saveB();render();}}
  else if(a==='prev'){R.i--;render();}
  else if(a==='flag'){it.flag=!it.flag;saveB();render();}
  else if(a==='ask'){R.confirm=true;R.showGrid=false;render();}
  else if(a==='back'){R.confirm=false;render();}
  else if(a==='submit')submit();
  else if(a==='close')closeRunner();
  else if(a==='again'){const m=R.mode;closeRunner();if(m==='mock')startMock(cfg.timed);else startQuiz(cfg.n,cfg.dom,cfg.focus,cfg.cards);}
 });
 $('rClose').addEventListener('click',closeRunner);
 $('rGrid').addEventListener('click',()=>{if(R){R.showGrid=!R.showGrid;R.confirm=false;render();}});
 document.addEventListener('keydown',e=>{
  if(!R||!runner.classList.contains('open'))return;
  if(e.key==='Escape'){closeRunner();return;}
  if(R.submitted||R.showGrid||R.confirm)return;
  if(e.target.tagName==='SELECT')return;
  const it=R.items[R.i];const k=e.key.toUpperCase();
  if(kind(byId[it.id])==='mc'){const idx='ABCDE'.indexOf(k)>=0?'ABCDE'.indexOf(k):'12345'.indexOf(k);
   if(idx>=0&&idx<it.order.length&&!(R.mode==='quiz'&&it.done)){const b=runner.querySelector('.opt[data-oi="'+it.order[idx]+'"]');if(b)b.click();return;}}
  if(e.key==='Enter'){e.preventDefault();const b=runner.querySelector('[data-act="check"]:not([disabled]),[data-act="next"]');if(b)b.click();}
 });

 /* ---------- practice panel ---------- */
 const cfg={n:5,dom:0,focus:'mix',cards:null,timed:true,diff:'all'};
 const seg=(id,opts,key)=>{const el=$(id);el.innerHTML=opts.map(o=>'<button type="button" class="chip'+(cfg[key]===o[0]?' on':'')+'" data-v="'+o[0]+'">'+o[1]+'</button>').join('');
  el.onclick=e=>{const b=e.target.closest('button');if(!b)return;const v=b.dataset.v;cfg[key]=(key==='focus'||key==='diff')?v:(key==='timed'?v==='true':+v);seg(id,opts,key);};};
 seg('qqCount',[1,2,3,4,5,6,7,8,9,10].map(n=>[n,String(n)]),'n');
 seg('qqDom',[[0,'All']].concat(DOMS.map(d=>[d,d+' '+DN[d]])),'dom');
 seg('qqFocus',[['mix','Mixed'],['new','Not seen yet'],['missed','Missed before']],'focus');
 seg('qqDiff',[['all','All'],['hard','Exam-hard only'],['seq','Ordering + matching'],['core','Core only']],'diff');
 seg('mxTimer',[[true,'180 min, like the exam'],[false,'Untimed practice']],'timed');
 $('qqStart').addEventListener('click',()=>{cfg.cards=null;startQuiz(cfg.n,cfg.dom,cfg.focus,null);});
 $('mxStart').addEventListener('click',()=>{if(B.run){B.run=null;saveB();}startMock(cfg.timed);});
 document.addEventListener('click',e=>{const b=e.target.closest('[data-quiz-cards]');if(!b)return;cfg.cards=b.dataset.quizCards.split(',');startQuiz(5,0,'mix',cfg.cards);});

 const renderPractice=()=>{
  const cnt={};DOMS.forEach(d=>cnt[d]=0);let stems=0,fam=0,multi=0,hard=0,seq=0;P.forEach(q=>{cnt[q.d]++;stems+=q.v.length;if(q.v.length>1)fam++;if((q.n||1)>1)multi++;if(q.h)hard++;if(q.t)seq++;});
  const seen=Object.keys(B.q).filter(k=>byId[k]).length;
  $('bankSum').innerHTML='<div class="facts bank"><div><b>'+P.length+'</b><small>questions in the bank</small></div><div><b>'+stems+'</b><small>versions incl. '+fam+' changing families</small></div><div><b>'+hard+'</b><small>exam-hard questions</small></div><div><b>'+seen+'</b><small>you have seen</small></div></div><p class="note">By domain: '+DOMS.map(d=>d+' · '+DN[d]+' '+cnt[d]).join(' · ')+' · '+multi+' choose-two · '+seq+' ordering or matching</p>';
  const rb=$('resumeBox');
  if(B.run&&!B.run.submitted){const r=B.run;const ans=r.items.filter(answered).length;const l=r.limit?r.limit-(Date.now()-r.t0)/1000:0;
   rb.innerHTML='<div class="cell res"><b>Mock exam in progress</b> · '+ans+' of '+r.items.length+' answered'+(r.limit?' · '+(l>0?mmss(l)+' left':'time is up'):'')+' <button type="button" class="btn" id="rsGo">Resume</button><button type="button" class="btn ghost" id="rsDrop">Discard</button></div>';
   $('rsGo').onclick=()=>{if(r.limit&&l<=0){R=B.run;open();submit();startTick();}else resumeMock();};$('rsDrop').onclick=()=>{B.run=null;saveB();renderPractice();};
  }else rb.innerHTML='';
  const dom=domBlank(),card={};
  Object.keys(B.q).forEach(k=>{const q=byId[k];if(!q)return;const s=B.q[k];dom[q.d][0]+=s.c;dom[q.d][1]+=s.s;card[q.c]=card[q.c]||[0,0];card[q.c][0]+=s.c;card[q.c][1]+=s.s;});
  const anyW=DOMS.some(d=>dom[d][1]);
  let w=anyW?'<div class="dom">'+DOMS.map(d=>{const p=dom[d][1]?Math.round(100*dom[d][0]/dom[d][1]):0;return '<div class="drow"><span>'+d+' · '+DN[d]+' <b>'+(dom[d][1]?p+'%':'–')+'</b></span><div class="bar"><i style="width:'+p+'%"></i></div></div>';}).join('')+'</div>':'<p class="note">Answer a few questions and your accuracy by domain and topic shows here.</p>';
  const weakCards=Object.keys(card).filter(c=>card[c][1]>=2).map(c=>[c,card[c][0]/card[c][1]]).sort((a,b)=>a[1]-b[1]).slice(0,5).filter(x=>x[1]<0.8);
  if(weakCards.length)w+='<p class="lbl">Topics to review</p><ul class="refs">'+weakCards.map(([c,p])=>'<li><a href="#'+c+'">'+esc(cardName(c))+'</a> · '+Math.round(p*100)+'%</li>').join('')+'</ul><button type="button" class="btn ghost" data-quiz-cards="'+weakCards.map(x=>x[0]).join(',')+'">Quick quiz on these topics</button>';
  $('weak').innerHTML=w;
  $('hist').innerHTML=B.mocks.length?'<table><thead><tr><th>Date</th><th>Score</th><th>Mode</th></tr></thead><tbody>'+B.mocks.map(m=>'<tr><td>'+new Date(m.t).toLocaleDateString()+'</td><td><b>'+Math.round(100*m.c/m.n)+'%</b> ('+m.c+'/'+m.n+')</td><td>'+(m.timed?'Timed':'Untimed')+'</td></tr>').join('')+'</tbody></table>':'<p class="note">No mock exams yet.</p>';
 };
 renderPractice();
}
