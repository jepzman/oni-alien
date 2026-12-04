{
 const KEY='saa-fm-v1';
 let st={done:{},quiz:{}};
 try{const raw=localStorage.getItem(KEY);if(raw){const o=JSON.parse(raw);st.done=o.done||{};st.quiz=o.quiz||{};}}catch(e){}
 const save=()=>{try{localStorage.setItem(KEY,JSON.stringify(st));}catch(e){}};
 const boxes=[...document.querySelectorAll('[data-done]')];
 const quizzes=[...document.querySelectorAll('.quiz')];
 const prog=document.getElementById('prog');
 const render=()=>{
  const n=boxes.filter(b=>st.done[b.dataset.done]).length;
  const ans=Object.keys(st.quiz).length;
  const ok=Object.values(st.quiz).filter(Boolean).length;
  prog.textContent=n+' of '+boxes.length+' studied · quiz '+ok+'/'+ans;
  document.querySelectorAll('.score').forEach(s=>{
   const mx=quizzes.filter(q=>q.dataset.id.startsWith(s.dataset.p));
   const ma=mx.filter(q=>q.dataset.id in st.quiz);
   s.textContent='Score: '+ma.filter(q=>st.quiz[q.dataset.id]).length+' right of '+ma.length+' answered ('+mx.length+' total).';
  });
 };
 const show=(q,pick)=>{
  const btns=[...q.querySelectorAll('button:not(.retry)')];
  btns.forEach(b=>{b.disabled=true;if(b.hasAttribute('data-ok'))b.classList.add('ok');});
  if(pick&&!pick.hasAttribute('data-ok'))pick.classList.add('no');
  q.classList.add('done');
 };
 boxes.forEach(b=>{b.checked=!!st.done[b.dataset.done];b.addEventListener('change',()=>{if(b.checked)st.done[b.dataset.done]=1;else delete st.done[b.dataset.done];save();render();});});
 quizzes.forEach(q=>{
  const id=q.dataset.id;
  if(id in st.quiz)show(q,null);
  q.querySelectorAll('button').forEach(b=>{b.type='button';b.addEventListener('click',()=>{if(q.classList.contains('done'))return;st.quiz[id]=b.hasAttribute('data-ok');save();show(q,b);render();});});
  const r=document.createElement('button');r.type='button';r.textContent='Try again';r.className='retry';
  r.style.cssText='width:auto;display:inline-block;margin-top:8px;font-size:14px;min-height:40px';
  r.addEventListener('click',()=>{delete st.quiz[id];save();q.classList.remove('done');q.querySelectorAll('button:not(.retry)').forEach(x=>{x.disabled=false;x.classList.remove('ok','no');});render();});
  q.appendChild(r);
 });
 const style=document.createElement('style');style.textContent='.quiz .retry{display:none!important}.quiz.done .retry{display:inline-block!important}';document.head.appendChild(style);
 const input=document.getElementById('q');const topics=[...document.querySelectorAll('.topic')];const nohit=document.getElementById('nohit');
 input.addEventListener('input',()=>{
  const t=input.value.trim().toLowerCase();let hits=0;
  topics.forEach(a=>{const m=!t||(a.dataset.k+' '+a.textContent).toLowerCase().includes(t);a.classList.toggle('hide',!m);if(m)hits++;});
  nohit.style.display=hits?'none':'block';
  if(t&&hits){const f=topics.find(a=>!a.classList.contains('hide'));f&&f.scrollIntoView({block:'start'});}
 });
 render();
}
