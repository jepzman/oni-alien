{
 const KEY='scs-fm-v1';
 let st={done:{},quiz:{}};
 try{const raw=localStorage.getItem(KEY);if(raw){const o=JSON.parse(raw);st.done=o.done||{};st.quiz=o.quiz||{};}}catch(e){}
 const save=()=>{try{localStorage.setItem(KEY,JSON.stringify(st));}catch(e){}};
 const boxes=[...document.querySelectorAll('[data-done]')];
 const items=[...document.querySelectorAll('.quiz,.drill')];
 const prog=document.getElementById('prog');
 const shuffle=a=>{a=a.slice();for(let i=a.length-1;i>0;i--){const j=Math.floor(Math.random()*(i+1));[a[i],a[j]]=[a[j],a[i]];}return a;};
 const render=()=>{
  const n=boxes.filter(b=>st.done[b.dataset.done]).length;
  const ans=Object.keys(st.quiz).length;
  const ok=Object.values(st.quiz).filter(Boolean).length;
  prog.textContent=n+' of '+boxes.length+' studied · quiz '+ok+'/'+ans;
  document.querySelectorAll('.score').forEach(s=>{
   const mx=items.filter(q=>q.dataset.id.startsWith(s.dataset.p));
   const ma=mx.filter(q=>q.dataset.id in st.quiz);
   s.textContent='Score: '+ma.filter(q=>st.quiz[q.dataset.id]).length+' right of '+ma.length+' answered ('+mx.length+' total).';
  });
 };
 const retry=(el,reset)=>{const r=document.createElement('button');r.type='button';r.textContent='Try again';r.className='retry';
  r.addEventListener('click',()=>{delete st.quiz[el.dataset.id];save();el.classList.remove('done');reset();render();});return r;};
 const why=el=>el.querySelector('.why');

 /* multiple choice */
 document.querySelectorAll('.quiz').forEach(q=>{
  const id=q.dataset.id;const btns=[...q.querySelectorAll('button')];
  const show=pick=>{btns.forEach(b=>{b.disabled=true;if(b.hasAttribute('data-ok'))b.classList.add('ok');});if(pick&&!pick.hasAttribute('data-ok'))pick.classList.add('no');q.classList.add('done');};
  btns.forEach(b=>{b.type='button';b.addEventListener('click',()=>{if(q.classList.contains('done'))return;st.quiz[id]=b.hasAttribute('data-ok');save();show(b);render();});});
  q.appendChild(retry(q,()=>btns.forEach(x=>{x.disabled=false;x.classList.remove('ok','no');})));
  if(id in st.quiz)show(null);
 });

 /* ordering: tap items in sequence */
 document.querySelectorAll('.drill[data-type=order]').forEach(d=>{
  const id=d.dataset.id;const its=[...d.querySelectorAll('.it')];let seq=[];
  its.forEach(b=>{b.type='button';const s=document.createElement('span');s.className='n';s.textContent='·';b.prepend(s);});
  const ctl=document.createElement('div');ctl.className='ctl';
  const reset=document.createElement('button');reset.type='button';reset.textContent='Reset';
  const check=document.createElement('button');check.type='button';check.className='go';check.textContent='Check order';check.disabled=true;
  ctl.append(reset,check);why(d).before(ctl);
  const verdict=document.createElement('p');verdict.className='verdict hide';why(d).before(verdict);
  const paint=()=>{its.forEach(b=>{const i=seq.indexOf(b);b.classList.toggle('on',i>-1);b.querySelector('.n').textContent=i>-1?i+1:'·';});check.disabled=seq.length!==its.length;};
  const showAnswer=right=>{its.forEach(b=>{b.disabled=true;b.classList.remove('on');b.querySelector('.n').textContent=+b.dataset.k+1;b.classList.add(seq.length&&seq.indexOf(b)!==+b.dataset.k?'no':'ok');});
   const sorted=its.slice().sort((a,b)=>a.dataset.k-b.dataset.k);sorted.forEach(b=>b.parentNode.insertBefore(b,ctl));
   verdict.textContent=right?'Correct order.':'Not quite. The correct order is shown; coral steps were in the wrong place.';verdict.classList.remove('hide');reset.disabled=check.disabled=true;d.classList.add('done');};
  its.forEach(b=>b.addEventListener('click',()=>{if(d.classList.contains('done'))return;const i=seq.indexOf(b);if(i>-1)seq.splice(i,1);else seq.push(b);paint();}));
  reset.addEventListener('click',()=>{seq=[];paint();});
  check.addEventListener('click',()=>{const right=seq.every((b,i)=>+b.dataset.k===i);st.quiz[id]=right;save();showAnswer(right);render();});
  const orig=its.slice();
  d.appendChild(retry(d,()=>{seq=[];orig.forEach(b=>{b.disabled=false;b.classList.remove('ok','no');b.parentNode.insertBefore(b,ctl);});shuffle(orig).forEach(b=>b.parentNode.insertBefore(b,ctl));reset.disabled=false;verdict.classList.add('hide');paint();}));
  if(id in st.quiz){seq=[];showAnswer(st.quiz[id]);if(!st.quiz[id])its.forEach(b=>b.classList.remove('ok','no'));}
 });

 /* matching: one select per prompt */
 document.querySelectorAll('.drill[data-type=match]').forEach(d=>{
  const id=d.dataset.id;const rows=[...d.querySelectorAll('.pr')];const sels=rows.map(r=>r.querySelector('select'));
  const answers=shuffle(sels.map(s=>s.dataset.a));
  sels.forEach(s=>{s.setAttribute('aria-label','Answer for: '+s.previousElementSibling.textContent);
   s.append(new Option('Choose…',''));answers.forEach(a=>s.append(new Option(a,a)));});
  const ctl=document.createElement('div');ctl.className='ctl';
  const check=document.createElement('button');check.type='button';check.className='go';check.textContent='Check matches';check.disabled=true;
  ctl.append(check);why(d).before(ctl);
  const verdict=document.createElement('p');verdict.className='verdict hide';why(d).before(verdict);
  sels.forEach(s=>s.addEventListener('change',()=>{check.disabled=sels.some(x=>!x.value);}));
  const showAnswer=right=>{rows.forEach((r,i)=>{const s=sels[i];const good=s.value===s.dataset.a;r.classList.add(good?'ok':'no');if(!good){s.value=s.dataset.a;}s.disabled=true;});
   verdict.textContent=right?'All matched.':'Not quite. Coral rows were wrong and now show the right answer.';verdict.classList.remove('hide');check.disabled=true;d.classList.add('done');};
  check.addEventListener('click',()=>{const right=sels.every(s=>s.value===s.dataset.a);st.quiz[id]=right;save();showAnswer(right);render();});
  d.appendChild(retry(d,()=>{rows.forEach((r,i)=>{r.classList.remove('ok','no');sels[i].disabled=false;sels[i].value='';});check.disabled=true;verdict.classList.add('hide');}));
  if(id in st.quiz){if(st.quiz[id])sels.forEach(s=>s.value=s.dataset.a);showAnswer(st.quiz[id]);}
 });

 boxes.forEach(b=>{b.checked=!!st.done[b.dataset.done];b.addEventListener('change',()=>{if(b.checked)st.done[b.dataset.done]=1;else delete st.done[b.dataset.done];save();render();});});

 const input=document.getElementById('q');const topics=[...document.querySelectorAll('.topic')];const nohit=document.getElementById('nohit');
 input.addEventListener('input',()=>{
  const t=input.value.trim().toLowerCase();let hits=0;
  topics.forEach(a=>{const m=!t||(a.dataset.k+' '+a.textContent).toLowerCase().includes(t);a.classList.toggle('hide',!m);if(m)hits++;});
  nohit.style.display=hits?'none':'block';
  if(t&&hits){const f=topics.find(a=>!a.classList.contains('hide'));f&&f.scrollIntoView({block:'start'});}
 });
 render();
}
