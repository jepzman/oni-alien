(function(){
 const K='dva03:';
 const store={get(k,d){try{const v=localStorage.getItem(K+k);return v==null?d:JSON.parse(v)}catch(e){return d}},set(k,v){try{localStorage.setItem(K+k,JSON.stringify(v))}catch(e){}}};

 // progress
 const boxes=[...document.querySelectorAll('[data-done]')];
 const done=store.get('done',{});
 const prog=document.getElementById('prog');
 function upd(){prog.textContent=boxes.filter(b=>b.checked).length+' of '+boxes.length+' studied'}
 boxes.forEach(b=>{b.checked=!!done[b.dataset.done];b.addEventListener('change',()=>{done[b.dataset.done]=b.checked;store.set('done',done);upd()})});
 upd();

 // quizzes
 const qa=store.get('quiz',{});
 document.querySelectorAll('.quiz').forEach(q=>{
  const id=q.dataset.id,btns=[...q.querySelectorAll('button')];
  const r=document.createElement('button');r.type='button';r.className='retry';r.textContent='Try again';q.appendChild(r);
  function show(i){btns.forEach((b,j)=>{b.disabled=true;if(b.hasAttribute('data-ok'))b.classList.add('ok');else if(j===i)b.classList.add('no')});q.classList.add('done')}
  btns.forEach((b,i)=>{b.type='button';b.addEventListener('click',()=>{if(q.classList.contains('done'))return;show(i);qa[id]=i;store.set('quiz',qa)})});
  r.addEventListener('click',()=>{btns.forEach(b=>{b.disabled=false;b.classList.remove('ok','no')});q.classList.remove('done');delete qa[id];store.set('quiz',qa);btns[0].focus()});
  if(typeof qa[id]==='number'&&btns[qa[id]])show(qa[id]);
 });

 function controls(d,onCheck,onReset){
  const c=document.createElement('div');c.className='ctl';
  const go=document.createElement('button');go.type='button';go.className='go';go.textContent='Check';
  const rs=document.createElement('button');rs.type='button';rs.textContent='Reset';
  const v=document.createElement('p');v.className='verdict';v.setAttribute('aria-live','polite');
  c.append(go,rs);d.querySelector('.why').before(c,v);
  go.addEventListener('click',()=>{v.textContent=onCheck();d.classList.add('done')});
  rs.addEventListener('click',()=>{v.textContent='';d.classList.remove('done');onReset()});
  return go;
 }

 // match drills
 document.querySelectorAll('.drill[data-type=match]').forEach(d=>{
  const rows=[...d.querySelectorAll('.pr')],sels=rows.map(r=>r.querySelector('select'));
  const opts=[...new Set(sels.map(s=>s.dataset.a))].sort();
  sels.forEach(s=>{const o0=document.createElement('option');o0.value='';o0.textContent='Choose…';s.append(o0);opts.forEach(t=>{const o=document.createElement('option');o.value=t;o.textContent=t;s.append(o)});s.setAttribute('aria-label',s.parentElement.querySelector('span').textContent)});
  controls(d,()=>{let n=0;rows.forEach((r,i)=>{const ok=sels[i].value===sels[i].dataset.a;r.classList.toggle('ok',ok);r.classList.toggle('no',!ok);if(ok)n++});return n+' of '+rows.length+' right'+(n===rows.length?'. All correct.':'. Wrong ones are highlighted.')},
   ()=>{rows.forEach((r,i)=>{r.classList.remove('ok','no');sels[i].value=''})});
 });

 // order drills
 document.querySelectorAll('.drill[data-type=order]').forEach(d=>{
  const its=[...d.querySelectorAll('.it')];let seq=[];
  const go=controls(d,()=>{let n=0;its.forEach(it=>{const ok=String(seq.indexOf(it)+1)===it.dataset.n;it.classList.add(ok?'ok':'no');if(ok)n++});return n+' of '+its.length+' in the right place'+(n===its.length?'. All correct.':'.')},
   ()=>{seq=[];its.forEach(it=>{it.classList.remove('on','ok','no');it.querySelector('.n').textContent=''});go.disabled=true});
  go.disabled=true;
  function paint(){its.forEach(it=>{const p=seq.indexOf(it);it.classList.toggle('on',p>=0);it.querySelector('.n').textContent=p>=0?p+1:''});go.disabled=seq.length!==its.length}
  its.forEach(it=>{it.type='button';it.addEventListener('click',()=>{if(d.classList.contains('done'))return;const p=seq.indexOf(it);if(p>=0)seq.splice(p,1);else seq.push(it);paint()})});
 });

 // search
 const q=document.getElementById('q'),nohit=document.getElementById('nohit'),arts=[...document.querySelectorAll('article.topic')];
 q.addEventListener('input',()=>{const t=q.value.trim().toLowerCase();let hits=0;
  arts.forEach(a=>{const m=!t||((a.dataset.k||'')+' '+a.textContent).toLowerCase().includes(t);a.classList.toggle('hide',!m);if(m)hits++});
  nohit.style.display=t&&!hits?'block':'none';
  if(t&&hits){const f=arts.find(a=>!a.classList.contains('hide'));if(f&&f.getBoundingClientRect().top>innerHeight)f.scrollIntoView({block:'start'})}});
})();
