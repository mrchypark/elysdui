import {register,emit} from './ely-api.js';
import {mountProjectCharts} from './ely-project-charts.js';
import {mountMathML} from './ely-math.js';

const status=(root,message)=>{const out=root.querySelector('[data-ely-status]');if(out)out.textContent=message};
const changed=(root,name,value,extra={})=>root.dispatchEvent(new CustomEvent('ely:change',{bubbles:true,detail:{id:root.id,component:root.dataset.elyComponent,name,value,...extra}}));
const detail=(root,element={})=>({value:element.value||element.dataset.value||element.dataset.elyValue||'',itemId:element.dataset.cardId||element.dataset.messageId||element.dataset.attachmentId||'',laneId:element.closest('[data-lane-id]')?.dataset.laneId||'',date:element.closest('[data-ely-date]')?.dataset.elyDate||''});

const messagingMatches=(label,pack,selected,query)=>{const words=query.trim().toLocaleLowerCase();return (!words&&!selected||!!words||pack===selected)&&label.toLocaleLowerCase().includes(words);};
const messagingColumns=(count,width)=>Math.max(1,Math.min(Math.ceil(Math.sqrt(count)),Math.floor(width/168)||1));
const messagingStatusText=(emoji,text,clear)=>text.trim()?[emoji.trim(),text.trim()].filter(Boolean).join(' ')+' · '+clear:'No status set.';
const filterMessagingMedia=picker=>{
  const query=picker.querySelector('[data-ely-media-query]').value,selected=picker.querySelector('[data-ely-sticker-pack][aria-pressed="true"]')?.value||'';
  const rows=[...picker.querySelectorAll('[data-ely-media-item]')];
  if(picker.dataset.elyMediaPicker==='sticker'||picker.dataset.localResults==='true')rows.forEach(row=>row.hidden=!messagingMatches(row.dataset.label||'',row.dataset.pack||'',selected,query));
  const empty=picker.querySelector('[data-ely-media-empty]');if(empty)empty.hidden=rows.some(row=>!row.hidden);
  const categories=picker.querySelector('[data-ely-gif-categories]');if(categories)categories.hidden=!!query;
};
const selectMessagingMember=(root,member)=>{
  root.querySelectorAll('[data-ely-member]').forEach(row=>row.setAttribute('aria-selected',String(row===member)));
  root.querySelectorAll('[data-ely-profile]').forEach(card=>card.hidden=card.dataset.elyProfile!==member.value);
  changed(root,'member',member.value);emit(root,'select',{value:member.value});
};

const mailAddresses=value=>value.split(/[,;]/).map(part=>part.trim()).filter(Boolean);
const mailAddressValid=value=>/^[^\s@,;]+@[^\s@,;]+\.[^\s@,;]+$/.test(value);
const mailReady=values=>{const addresses=values.flatMap(mailAddresses);return addresses.length>0&&addresses.every(mailAddressValid);};
const mailSelection=(count,index,anchor,current,shift,toggle)=>shift&&anchor>=0?Array.from({length:Math.abs(index-anchor)+1},(_,i)=>Math.min(index,anchor)+i):toggle?(current.includes(index)?current.filter(i=>i!==index):[...current,index].sort((a,b)=>a-b)):[index];
const mailLocalDate=date=>[date.getFullYear(),String(date.getMonth()+1).padStart(2,'0'),String(date.getDate()).padStart(2,'0')].join('-')+'T'+String(date.getHours()).padStart(2,'0')+':'+String(date.getMinutes()).padStart(2,'0');
const mailInstant=(value,now)=>{if(!value)return null;const date=new Date(value);if(!Number.isFinite(date.getTime())||date<=now)return null;if(/^\d{4}-\d\d-\d\dT\d\d:\d\d$/.test(value)&&mailLocalDate(date)!==value)return null;return date.toISOString();};
const mailPresets=(kind,now)=>{
  const at=(days,hour)=>{const value=new Date(now);value.setDate(value.getDate()+days);value.setHours(hour,0,0,0);return value;};
  const monday=(8-now.getDay())%7||7,items=kind==='snooze'?[...(now.getHours()<17?[['Later today',at(0,18)]]:[]),['Tomorrow',at(1,8)],...([0,6].includes(now.getDay())?[]:[['This weekend',at(6-now.getDay(),8)]]),['Next week',at(monday,8)]]:[['Tomorrow morning',at(1,8)],['Tomorrow afternoon',at(1,13)],['Monday morning',at(monday,8)]];
  return items.filter((item,index)=>items.findIndex(other=>other[1].getTime()===item[1].getTime())===index).map(([label,date])=>({label:label+' · '+date.toLocaleString(undefined,{weekday:'short',hour:'2-digit',minute:'2-digit',hour12:false}),value:mailLocalDate(date)}));
};
const selectMailRow=(root,element,event)=>{
  const allRows=[...root.querySelectorAll('[data-ely-mail-open]')],rows=allRows.filter(row=>!row.closest('[data-ely-mail-row]').hidden),index=rows.indexOf(element);if(index<0)return;
  let anchor=rows.findIndex(row=>row.value===root.dataset.mailAnchor);if(anchor<0)anchor=rows.findIndex(row=>row.getAttribute('aria-selected')==='true');
  const selected=mailSelection(rows.length,index,anchor,rows.flatMap((row,i)=>row.getAttribute('aria-selected')==='true'?[i]:[]),event.shiftKey,event.metaKey||event.ctrlKey);
  if(event.shiftKey||!(event.metaKey||event.ctrlKey))allRows.forEach(row=>row.setAttribute('aria-selected','false'));
  rows.forEach((row,i)=>row.setAttribute('aria-selected',String(selected.includes(i))));if(!event.shiftKey)root.dataset.mailAnchor=element.value;
  const values=allRows.filter(row=>row.getAttribute('aria-selected')==='true').map(row=>row.dataset.elyValue);changed(root,'mail-selection',element.dataset.elyValue,{selected:values});emit(root,'select-mail',{value:element.dataset.elyValue,selected:values});
};
const mountMail=(root,lifecycle)=>{
  const options={signal:lifecycle.signal},composer=root.querySelector('[data-ely-mail-compose]');
  const updateDraft=()=>{
    if(!composer)return;const fields=[...composer.querySelectorAll('[data-ely-mail-address]')],ready=mailReady(fields.map(field=>field.value));
    fields.forEach(field=>{field.setAttribute('aria-invalid',String(mailAddresses(field.value).some(value=>!mailAddressValid(value))));const chips=composer.querySelector('[data-ely-mail-chips="'+field.name+'"]');chips.replaceChildren();mailAddresses(field.value).forEach(address=>{const chip=document.createElement('button');chip.type='button';chip.dataset.elyMailRemoveAddress=field.name;chip.value=address;chip.textContent=address+' ×';chip.setAttribute('aria-label','Remove '+address);chip.dataset.invalid=String(!mailAddressValid(address));chips.append(chip);});});
    composer.querySelector('[data-ely-mail-send]').disabled=!ready||root.dataset.elyDisabled==='true';composer.querySelector('[data-ely-mail-compose-schedule]').disabled=!ready||root.dataset.elyDisabled==='true';return ready;
  };
  const updateLabels=()=>{
    const panel=root.querySelector('.ely-mail-labels');if(!panel)return;const query=panel.querySelector('[data-ely-mail-label-query]').value.trim().toLocaleLowerCase(),buttons=[...panel.querySelectorAll('[data-ely-mail-label]')],create=panel.querySelector('[data-ely-mail-label-create]');
    buttons.forEach(button=>button.closest('li').hidden=!button.querySelector('[data-ely-mail-label-name]').textContent.toLocaleLowerCase().includes(query));
    create.hidden=!query||buttons.some(button=>button.querySelector('[data-ely-mail-label-name]').textContent.trim().toLocaleLowerCase()===query);create.textContent='Create “'+panel.querySelector('input').value.trim()+'”';
    const selected=buttons.filter(button=>button.getAttribute('aria-pressed')==='true');panel.querySelector('[data-ely-mail-label-summary]').textContent=selected.length?'On: '+selected.map(button=>button.querySelector('[data-ely-mail-label-name]').textContent).join(', ')+'.':'No labels on.';
    return selected.map(button=>button.value);
  };
  const nowFor=owner=>owner.dataset.referenceNow?new Date(owner.dataset.referenceNow):new Date();
  const closeMenu=owner=>{owner.querySelector('[data-ely-mail-time-options]').hidden=true;owner.querySelector('[data-ely-mail-time-menu]').setAttribute('aria-expanded','false');};
  const openMenu=owner=>{
    const menu=owner.querySelector('[data-ely-mail-time-options]');if(!menu.querySelector('[data-ely-mail-preset]:not([data-generated])')){menu.querySelectorAll('[data-generated]').forEach(node=>node.remove());mailPresets(owner.dataset.elyMailTime,nowFor(owner)).forEach(item=>{const button=document.createElement('button');button.type='button';button.dataset.elyMailPreset='';button.dataset.generated='';button.value=item.value;button.textContent=item.label;menu.insertBefore(button,menu.querySelector('[data-ely-mail-custom]'));});}
    menu.hidden=false;owner.querySelector('[data-ely-mail-time-menu]').setAttribute('aria-expanded','true');menu.querySelector('button')?.focus();
  };
  const requestTime=(owner,value,form)=>{
    const instant=mailInstant(value,nowFor(owner));if(!instant)return false;if(composer&&(!updateDraft()||!composer.reportValidity()))return false;
    const kind=owner.dataset.elyMailTime,field=kind==='snooze'?'until':'send_at',zone=Intl.DateTimeFormat().resolvedOptions().timeZone;
    if(form){form.elements.instant.value=instant;form.elements.time_zone.value=zone;}
    else{const data=composer?new FormData(composer):new FormData();if(!composer)data.set('value',owner.querySelector('[data-ely-mail-time-form]').elements.value.value);data.set(field,value);data.set('instant',instant);data.set('time_zone',zone);emit(root,kind,{value,instant,timeZone:zone,formData:data,values:[...data]});}
    owner.querySelector('[data-ely-mail-time-result]').textContent='Requested for '+value.replace('T',' ');closeMenu(owner);const dialog=owner.querySelector('dialog');if(dialog.open)dialog.close();changed(root,kind,value,{instant,timeZone:zone});return true;
  };
  updateDraft();updateLabels();
  const timeOwners=[...root.querySelectorAll('[data-ely-mail-time]')];
  timeOwners.forEach(owner=>owner.querySelector('dialog').addEventListener('close',()=>{(composer?.querySelector('[data-ely-mail-compose-schedule]')||owner.querySelector('[data-ely-mail-time-menu]')).focus();},options));
  document.addEventListener('pointerdown',event=>timeOwners.forEach(owner=>{if(!owner.contains(event.target))closeMenu(owner);}),options);
  root.addEventListener('focusout',event=>{const field=event.target;if(field.matches('[data-ely-mail-address]')){field.value=mailAddresses(field.value).join(', ');updateDraft();}},options);
  root.addEventListener('click',event=>{
    const button=event.target.closest('button');if(!button||button.disabled||!root.contains(button))return;
    if(button.matches('[data-ely-mailbox]')){root.querySelectorAll('[data-ely-mailbox]').forEach(item=>item.setAttribute('aria-selected',String(item===button)));changed(root,'mailbox',button.value);emit(root,'select',{value:button.value});emit(root,'open-mailbox',{value:button.value});}
    if(button.matches('[data-ely-mail-download]'))emit(root,'download-file',{value:button.value,fileId:button.dataset.fileId});
    if(button.matches('[data-ely-mail-thread-close]')){const thread=button.closest('details');thread.open=false;thread.querySelector('summary').focus();}
    if(button.matches('[data-ely-mail-copies]')){const panel=composer.querySelector('[data-ely-mail-copy-fields]');panel.hidden=!panel.hidden;button.setAttribute('aria-expanded',String(!panel.hidden));if(!panel.hidden)panel.querySelector('input').focus();}
    if(button.matches('[data-ely-mail-remove-address]')){const field=composer.elements[button.dataset.elyMailRemoveAddress];field.value=mailAddresses(field.value).filter(value=>value!==button.value).join(', ');updateDraft();changed(root,field.name,field.value);}
    if(button.matches('[data-ely-mail-remove-file]')){button.closest('[data-ely-mail-file]').remove();changed(root,'attachment',button.value,{removed:true});emit(root,'remove-attachment',{value:button.value});}
    if(button.matches('[data-ely-mail-discard]')){composer.querySelectorAll('input:not([type=hidden]),textarea').forEach(field=>field.value='');composer.querySelectorAll('[data-ely-mail-file]').forEach(file=>file.remove());composer.querySelector('[data-ely-mail-copy-fields]').hidden=true;composer.querySelector('[data-ely-mail-copies]').setAttribute('aria-expanded','false');updateDraft();composer.querySelector('[data-ely-status]').textContent='Discarded.';changed(root,'draft','');}
    if(button.matches('[data-ely-mail-label]')){button.setAttribute('aria-pressed',String(button.getAttribute('aria-pressed')!=='true'));const selected=updateLabels();changed(root,'labels',selected);emit(root,'select',{value:button.value});emit(root,'set-labels',{selected});}
    if(button.matches('[data-ely-mail-label-create]')){const panel=button.closest('.ely-mail-labels'),input=panel.querySelector('input'),name=input.value.trim();if(!name)return;const item=document.createElement('li'),choice=document.createElement('button'),check=document.createElement('span'),label=document.createElement('span');choice.type='button';choice.dataset.elyMailLabel='';choice.value=root.id+'-local-'+(Number(root.dataset.mailLabelsCreated||0)+1);root.dataset.mailLabelsCreated=String(Number(root.dataset.mailLabelsCreated||0)+1);choice.setAttribute('aria-pressed','true');check.className='ely-mail-label-check';check.textContent='✓';label.dataset.elyMailLabelName='';label.textContent=name;choice.append(check,label);item.append(choice);panel.querySelector('ul').append(item);input.value='';const selected=updateLabels();changed(root,'labels',selected);emit(root,'create-label',{value:choice.value,name,selected});}
    if(button.matches('[data-ely-mail-compose-schedule]'))openMenu(root.querySelector('[data-ely-mail-time]'));
    const owner=button.closest('[data-ely-mail-time]');if(!owner)return;
    if(button.matches('[data-ely-mail-time-menu]')){if(owner.querySelector('[data-ely-mail-time-options]').hidden)openMenu(owner);else closeMenu(owner);}
    if(button.matches('[data-ely-mail-custom]')){closeMenu(owner);owner.querySelector('dialog').showModal();owner.querySelector('[data-ely-mail-when]').focus();}
    if(button.matches('[data-ely-mail-time-cancel]')){owner.querySelector('dialog').close();(composer?.querySelector('[data-ely-mail-compose-schedule]')||owner.querySelector('[data-ely-mail-time-menu]')).focus();}
    if(button.matches('[data-ely-mail-preset]'))requestTime(owner,button.value);
  },options);
  root.addEventListener('input',event=>{const field=event.target;if(field.matches('[data-ely-mail-address]'))updateDraft();if(field.matches('[data-ely-mail-label-query]'))updateLabels();if(field.matches('[data-ely-mail-when]')){const owner=field.closest('[data-ely-mail-time]'),valid=!!mailInstant(field.value,nowFor(owner));field.setCustomValidity(valid?'':'Choose a time in the future.');owner.querySelector('[data-ely-mail-time-error]').textContent=valid?'':'That time has passed or is not valid.';}},options);
  root.addEventListener('submit',event=>{
    const form=event.target;
    if(form.matches('[data-ely-mail-compose]')){if(!updateDraft()||!form.reportValidity()){event.preventDefault();event.stopImmediatePropagation();return;}form.querySelector('[data-ely-status]').textContent='Send requested.';}
    if(form.matches('[data-ely-mail-time-form]')){const owner=form.closest('[data-ely-mail-time]'),field=form.querySelector('[data-ely-mail-when]');if(!requestTime(owner,field.value,form)){event.preventDefault();event.stopImmediatePropagation();field.setCustomValidity('Choose a time in the future.');field.reportValidity();return;}if(composer){event.preventDefault();event.stopImmediatePropagation();const data=new FormData(composer);for(const [key,value] of new FormData(form))if(key!=='value')data.set(key,value);emit(root,'schedule-send',{formData:data,values:[...data]});}}
  },{...options,capture:true});
  root.addEventListener('keydown',event=>{
    const target=event.target;if(event.isComposing)return;
    if(target.matches('[data-ely-mail-address]')&&event.key==='Enter'){event.preventDefault();updateDraft();return;}
    if(target.matches('[data-ely-mail-label-query]')&&event.key==='Enter'){event.preventDefault();const panel=target.closest('.ely-mail-labels'),choice=[...panel.querySelectorAll('[data-ely-mail-label]')].find(button=>!button.disabled&&!button.closest('li').hidden),create=panel.querySelector('[data-ely-mail-label-create]');if(choice)choice.click();else if(!create.hidden)create.click();return;}
    if(event.key==='Escape'){const owner=target.closest('[data-ely-mail-time]');if(owner&&!owner.querySelector('dialog').open){closeMenu(owner);(composer?.querySelector('[data-ely-mail-compose-schedule]')||owner.querySelector('[data-ely-mail-time-menu]')).focus();}return;}
    if(!['ArrowDown','ArrowUp'].includes(event.key))return;if(target.matches('[data-ely-mail-time-menu]')){event.preventDefault();const owner=target.closest('[data-ely-mail-time]');openMenu(owner);if(event.key==='ArrowUp')owner.querySelector('[data-ely-mail-time-options]').lastElementChild.focus();return;}let choices=[];
    if(target.matches('[data-ely-mail-open]'))choices=[...root.querySelectorAll('[data-ely-mail-row]:not([hidden]) [data-ely-mail-open]:not(:disabled)')];
    else if(target.matches('[data-ely-mailbox]'))choices=[...root.querySelectorAll('[data-ely-mailbox]:not(:disabled)')];
    else if(target.closest('.ely-mail-labels'))choices=[...root.querySelectorAll('[data-ely-mail-label],[data-ely-mail-label-create]')].filter(button=>!button.disabled&&!button.hidden&&!button.closest('li')?.hidden);
    else if(target.closest('[data-ely-mail-time-options]'))choices=[...target.closest('[data-ely-mail-time-options]').querySelectorAll('button:not(:disabled)')];
    if(!choices.length)return;const index=choices.indexOf(target),next=choices[index<0?(event.key==='ArrowDown'?0:choices.length-1):Math.max(0,Math.min(choices.length-1,index+(event.key==='ArrowDown'?1:-1)))];event.preventDefault();next.focus();if(next.matches('[data-ely-mail-open]'))selectMailRow(root,next,event);else if(next.matches('[data-ely-mailbox]'))next.click();
  },options);
};

// Calendar values are civil dates/times in the caller's zone. Hosts resolve
// these values to instants; the runtime does not guess a service time zone.
const calendarDate=value=>{if(!/^\d{4}-\d{2}-\d{2}$/.test(value||''))return null;const date=new Date(value+'T12:00:00Z');return Number.isFinite(+date)&&date.toISOString().slice(0,10)===value?date:null;};
const calendarISO=date=>date.toISOString().slice(0,10);
const calendarAdd=(value,days)=>{const date=calendarDate(value);if(!date)return '';date.setUTCDate(date.getUTCDate()+days);return calendarISO(date);};
const calendarShift=(value,months)=>{const date=calendarDate(value);if(!date)return '';const day=date.getUTCDate();date.setUTCDate(1);date.setUTCMonth(date.getUTCMonth()+months);const last=new Date(Date.UTC(date.getUTCFullYear(),date.getUTCMonth()+1,0)).getUTCDate();date.setUTCDate(Math.min(day,last));return calendarISO(date);};
const calendarMonthDays=(value,full=false)=>{const first=value.slice(0,7)+'-01',date=calendarDate(first);if(!date)return [];const offset=(date.getUTCDay()+6)%7,start=calendarAdd(first,-offset),last=new Date(Date.UTC(date.getUTCFullYear(),date.getUTCMonth()+1,0)).getUTCDate(),count=full?42:Math.ceil((offset+last)/7)*7;return Array.from({length:count},(_,i)=>calendarAdd(start,i));};
const calendarFault=(title,start,end,allDay)=>!title.trim()?'Give it a title.':!start||!end?'Choose a start and end.':(allDay?end<start:end<=start)?'End must be after start.':'';
const calendarRepeats=(first,frequency,interval,weekdays,until,count,limit=4)=>{
  if(!calendarDate(first)||frequency==='Never')return [];interval=Math.max(1,Math.trunc(Number(interval)||1));const result=[],origin=calendarDate(first),weekday=(origin.getUTCDay()+6)%7,selected=weekdays.length?weekdays:[weekday];
  for(let i=0;i<366*100&&result.length<limit&&result.length<count;i++){const day=calendarAdd(first,i),date=calendarDate(day);if(until&&day>until)break;let matches=false;
    if(frequency==='Daily')matches=i%interval===0;
    if(frequency==='Weekly')matches=Math.floor((i+weekday)/7)%interval===0&&selected.includes((date.getUTCDay()+6)%7);
    if(frequency==='Monthly')matches=((date.getUTCFullYear()-origin.getUTCFullYear())*12+date.getUTCMonth()-origin.getUTCMonth())%interval===0&&date.getUTCDate()===origin.getUTCDate();
    if(frequency==='Yearly')matches=(date.getUTCFullYear()-origin.getUTCFullYear())%interval===0&&date.getUTCMonth()===origin.getUTCMonth()&&date.getUTCDate()===origin.getUTCDate();
    if(matches)result.push(day);
  }return result;
};
const calendarReminderOptions=[[0,'At the time'],[5,'5 minutes before'],[10,'10 minutes before'],[15,'15 minutes before'],[30,'30 minutes before'],[60,'1 hour before'],[120,'2 hours before'],[1440,'1 day before'],[10080,'1 week before']];
const calendarPack=events=>{
  const sorted=events.map((event,index)=>({...event,index})).filter(event=>event.end>event.start).sort((a,b)=>a.start-b.start||a.end-b.end),result=[];let group=[],until=-Infinity;
  const flush=()=>{const lanes=[];for(const event of group){let lane=lanes.findIndex(end=>end<=event.start);if(lane<0)lane=lanes.length;lanes[lane]=event.end;event.lane=lane;}group.forEach(event=>result.push({...event,columns:lanes.length}));group=[];};
  for(const event of sorted){if(event.start>=until){flush();until=-Infinity;}group.push(event);until=Math.max(until,event.end);}flush();return result;
};
// Month bars reserve the same lanes across a week; one row remains for overflow.
const calendarMonthRows=cells=>{
  const bars=cells.flatMap((events,column)=>events.filter(event=>!event.timed).map(event=>({event,column,span:Math.min(7-column,Math.max(1,Number(event.span)||1))}))).sort((a,b)=>a.column-b.column||b.span-a.span),ends=[];
  for(const bar of bars){let lane=ends.findIndex(end=>end<=bar.column);if(lane<0)lane=ends.length;bar.lane=lane;ends[lane]=bar.column+bar.span;}
  const lanes=Math.min(2,ends.length),room=3-lanes;
  return {bars,lanes,days:cells.map((events,column)=>{const singles=events.filter(event=>event.timed),hidden=bars.filter(bar=>bar.lane>=lanes&&bar.column<=column&&column<bar.column+bar.span).map(bar=>bar.event),count=hidden.length||singles.length>room?Math.min(singles.length,room-1):singles.length;return {visible:singles.slice(0,count),more:[...hidden,...singles.slice(count)]};})};
};
const calendarPointerTime=(slot,y)=>{const [hour,minute]=slot.dataset.elyTime.split(':').map(Number),rect=slot.getBoundingClientRect?.(),offset=rect?.height?Math.max(0,Math.min(30,(y-rect.top)/rect.height*30)):0,total=Math.min(1439,hour*60+minute+Math.round(offset/15)*15);return String(Math.floor(total/60)).padStart(2,'0')+':'+String(total%60).padStart(2,'0');};
const mountCalendar=(root,lifecycle)=>{
  const options={signal:lifecycle.signal},view=root.querySelector('[data-ely-calendar]'),form=root.querySelector('[data-ely-event-editor]');
  const make=(tag,text)=>{const node=document.createElement(tag);if(text!==undefined)node.textContent=text;return node;};
  const civilToday=()=>{const now=new Date();return `${now.getFullYear()}-${String(now.getMonth()+1).padStart(2,'0')}-${String(now.getDate()).padStart(2,'0')}`;};
  const today=view?.dataset.calendarToday||civilToday();
  let shown=view?.dataset.calendarDate||[...root.querySelectorAll('[data-ely-calendar-day]')].find(node=>node.value.endsWith('-15'))?.value||root.querySelector('[data-ely-calendar-day]')?.value||root.querySelector('[data-ely-date]')?.dataset.elyDate||today;
  const cachedDays=new Map([...root.querySelectorAll('.ely-calendar-grid article')].map(node=>[node.dataset.elyDate,node.cloneNode(true)]));
  const marked=new Map([...root.querySelectorAll('.ely-calendar-mini-grid button:has(i)')].map(node=>[node.value,node.querySelector('i').dataset.calendarHue]));
  const selectDay=day=>{root.querySelectorAll('[data-ely-calendar-day]').forEach(button=>button.setAttribute('aria-pressed',String(button.value===day)));changed(root,'date',day);};
  const decorate=()=>{const cells=[...root.querySelectorAll('.ely-calendar-grid article')];for(let week=0;week<cells.length;week+=7){const row=cells.slice(week,week+7),items=row.map(cell=>{cell.querySelector('details[data-calendar-overflow]')?.remove();return [...cell.querySelectorAll(':scope > .ely-calendar-chip')].map(node=>{node.hidden=true;return {node,timed:!!node.querySelector('time'),span:node.dataset.calendarSpan};});}),layout=calendarMonthRows(items);const place=(node,line)=>{node.hidden=false;node.style.position='absolute';node.style.top=(4+22*(line+1))+'px';node.style.left='4px';};for(const bar of layout.bars){bar.event.node.dataset.calendarSpan=String(bar.span);if(bar.lane<layout.lanes)place(bar.event.node,bar.lane);}layout.days.forEach((day,column)=>{day.visible.forEach((event,index)=>place(event.node,layout.lanes+index));if(day.more.length){const more=make('details'),summary=make('summary',day.more.length+' more');more.dataset.calendarOverflow='';more.style.top=(4+22*(layout.lanes+day.visible.length+1))+'px';more.append(summary);for(const event of day.more){const copy=event.node.cloneNode(true);copy.hidden=false;copy.removeAttribute('style');copy.removeAttribute('data-calendar-span');more.append(copy);}row[column].append(more);}});}root.querySelectorAll('[data-calendar-span]').forEach(node=>{const span=Math.max(1,Number(node.dataset.calendarSpan)||1);node.style.setProperty('--calendar-span',String(span));if(node.dataset.calendarColumnStart)node.style.gridColumn=`${Number(node.dataset.calendarColumnStart)+1} / span ${span}`;});root.querySelectorAll('[data-ely-calendar-event]').forEach(node=>{const minutes=Number(node.dataset.calendarMinutes)||30,offset=Number(node.dataset.calendarOffset)||0;node.style.setProperty('--calendar-minutes',String(minutes));node.style.setProperty('--calendar-offset',String(offset));if(node.dataset.calendarCaption&&!node.querySelector('small'))node.append(make('small',node.dataset.calendarCaption));});const days=new Map();root.querySelectorAll('[data-ely-calendar-event]').forEach(node=>{const date=node.closest('[data-ely-calendar-time-slot]').dataset.elyDate,list=days.get(date)||[];list.push(node);days.set(date,list);});days.forEach(nodes=>calendarPack(nodes.map(node=>({start:Date.parse(node.dataset.eventStart+'Z'),end:Date.parse(node.dataset.eventEnd+'Z')}))).forEach(({index,lane,columns})=>{nodes[index].style.left=`calc(${lane/columns*100}% + 2px)`;nodes[index].style.width=`calc(${100/columns}% - 4px)`;}));};
  const dayButton=day=>{const button=make('button',String(Number(day.slice(8))));button.type='button';button.value=day;button.disabled=root.dataset.elyDisabled==='true';button.dataset.elyCalendarDay='';button.setAttribute('aria-label',day);if(day===today)button.dataset.today='';if(view?.dataset.elyCalendar==='year'&&marked.has(day)){const dot=make('i');if(marked.get(day)!==undefined)dot.dataset.calendarHue=marked.get(day);dot.setAttribute('aria-label','Has event');button.append(dot);}return button;};
  const drawMonth=(grid,date,mini=false,year=false)=>{grid.replaceChildren();calendarMonthDays(date,mini&&!year).forEach(day=>{if(year&&day.slice(0,7)!==date.slice(0,7)){grid.append(make('span'));return;}if(mini){const button=dayButton(day);if(day.slice(0,7)!==date.slice(0,7))button.dataset.outside='';grid.append(button);return;}const cell=cachedDays.get(day)?.cloneNode(true)||make('article');cell.dataset.elyDate=day;if(!cell.querySelector('[data-ely-calendar-day]'))cell.prepend(dayButton(day));if(day.slice(0,7)!==date.slice(0,7))cell.dataset.outside='';else delete cell.dataset.outside;grid.append(cell);});decorate();};
  const initialSlots=[...root.querySelectorAll('[data-ely-calendar-time-slot]')].map(node=>({node,date:node.dataset.elyDate,children:[...node.childNodes].map(child=>child.cloneNode(true))}));
  const initialColumns=[...root.querySelectorAll('[data-calendar-column]')].map(node=>({node,date:node.dataset.calendarColumn}));
  const initialShown=shown;
  const navigate=(direction,targetDate)=>{if(!view)return;const kind=view.dataset.elyCalendar,delta=direction==='previous'?-1:1;shown=targetDate||(direction==='today'?today:kind==='year'?calendarShift(shown,delta*12):kind==='week'?calendarAdd(shown,delta*7):kind==='day'?calendarAdd(shown,delta):calendarShift(shown,delta));const date=calendarDate(shown);if(!date)return;
    if(kind==='month'||kind==='mini')drawMonth(view.querySelector(kind==='month'?'.ely-calendar-grid':'.ely-calendar-mini-grid'),shown,kind==='mini');
    if(kind==='year')view.querySelectorAll('.ely-calendar-mini-month').forEach((month,index)=>drawMonth(month.querySelector('.ely-calendar-mini-grid'),`${date.getUTCFullYear()}-${String(index+1).padStart(2,'0')}-01`,true,true));
    if(kind==='week'||kind==='day'){const shift=Math.round((date-calendarDate(initialShown))/86400000);initialSlots.forEach(({node,date:was,children})=>{node.dataset.elyDate=calendarAdd(was,shift);node.replaceChildren();if(!shift)node.append(...children.map(child=>child.cloneNode(true)));else{const button=make('button','');button.type='button';button.className='ely-calendar-create';button.dataset.elyAction='create-event';button.value=node.dataset.elyDate+'T'+node.dataset.elyTime;button.setAttribute('aria-label','Create event at '+button.value);node.append(button);}});initialColumns.forEach(({node,date:was})=>{node.dataset.calendarColumn=calendarAdd(was,shift);const date=calendarDate(node.dataset.calendarColumn),weekday=make('small',new Intl.DateTimeFormat('en',{weekday:'short',timeZone:'UTC'}).format(date)),number=make('strong',String(date.getUTCDate()));if(node.dataset.calendarColumn===today)number.dataset.today='';node.replaceChildren(weekday,number);node.setAttribute('aria-label',weekday.textContent+' '+number.textContent);});view.querySelectorAll('.ely-calendar-allday button').forEach(node=>node.hidden=!!shift);decorate();}
    const title=view.querySelector('[data-ely-calendar-title]');title.textContent=kind==='year'?String(date.getUTCFullYear()):new Intl.DateTimeFormat('en',{month:'long',year:'numeric',...(kind==='day'||kind==='week'?{day:'numeric'}:{}),timeZone:'UTC'}).format(date);if(kind==='week'){const first=calendarAdd(shown,-(date.getUTCDay()+6)%7),last=calendarAdd(first,6);title.textContent=new Intl.DateTimeFormat('en',{month:'short',day:'numeric',timeZone:'UTC'}).formatRange(calendarDate(first),calendarDate(last))+', '+date.getUTCFullYear();}view.dataset.calendarDate=shown;selectDay(shown);drawNow();emit(root,'calendar-navigation',{direction,view:kind,date:shown});changed(root,'calendar-navigation',shown,{direction});
  };
  if(view?.dataset.elyCalendar==='mini')drawMonth(view.querySelector('.ely-calendar-mini-grid'),shown,true);
  if(view){view.querySelector('.ely-calendar-time-grid')?.style.setProperty('--ely-calendar-columns',String(initialColumns.length||1));view.querySelector('.ely-calendar-allday')?.style.setProperty('--ely-calendar-columns',String(initialColumns.length||1));view.querySelector('.ely-calendar-time-head')?.style.setProperty('--ely-calendar-columns',String(initialColumns.length||1));selectDay(shown);decorate();}
  const drawNow=()=>{if(!view?.querySelector('.ely-calendar-time-grid'))return;root.querySelector('[data-calendar-now-line]')?.remove();const now=new Date(),value=view.dataset.calendarNow||`${civilToday()}T${String(now.getHours()).padStart(2,'0')}:${String(now.getMinutes()).padStart(2,'0')}`,date=value.slice(0,10),minute=Number(value.slice(11,13))*60+Number(value.slice(14,16));const slot=[...view.querySelectorAll('[data-ely-calendar-time-slot]')].find(node=>{const [hour,min]=node.dataset.elyTime.split(':').map(Number);return node.dataset.elyDate===date&&minute>=hour*60+min&&minute<hour*60+min+30;});if(!slot)return;const [hour,min]=slot.dataset.elyTime.split(':').map(Number),line=make('span');line.dataset.calendarNowLine='';line.setAttribute('aria-label','Current time '+value.slice(11));line.style.top=((minute-hour*60-min)*.8)+'px';slot.append(line);};
  const timeGrid=view?.querySelector('.ely-calendar-time-grid');if(timeGrid){for(const label of timeGrid.querySelectorAll('time[data-calendar-hour]'))if(!label.dataset.calendarHour.endsWith(':00'))label.textContent='';const clock=view.dataset.calendarScrollTime||'07:30',first=timeGrid.querySelector('[data-ely-calendar-time-slot]')?.dataset.elyTime;const minutes=value=>Number(value.slice(0,2))*60+Number(value.slice(3,5));if(first&&/^\d\d:\d\d$/.test(clock))timeGrid.scrollTop=Math.max(0,minutes(clock)-minutes(first))*.8;}
  drawNow();if(view?.querySelector('.ely-calendar-time-grid')){const clock=setInterval(drawNow,60000);lifecycle.signal.addEventListener('abort',()=>clearInterval(clock),{once:true});}
  const recurrence=()=>{if(!form)return;const frequency=form.elements.frequency.value,repeat=form.querySelector('[data-calendar-repeat]');repeat.hidden=frequency==='Never';repeat.querySelectorAll('input').forEach(input=>input.disabled=repeat.hidden);form.querySelector('[data-calendar-weekdays]').hidden=frequency!=='Weekly';form.querySelector('[data-calendar-unit]').textContent=({Daily:'day',Weekly:'week',Monthly:'month',Yearly:'year'})[frequency]||'';const end=form.querySelector('[name=repeat_end]:checked')?.value;form.elements.repeat_until.disabled=repeat.hidden||end!=='on';form.elements.repeat_count.disabled=repeat.hidden||end!=='after';const days=[...form.querySelectorAll('[name=weekday]:checked')].map(input=>Number(input.value));const dates=calendarRepeats(form.elements.start.value.slice(0,10),frequency,form.elements.interval.value,days,end==='on'?form.elements.repeat_until.value:'',end==='after'?Number(form.elements.repeat_count.value):Infinity);form.querySelector('[data-calendar-recurrence]').textContent=dates.length?'Next: '+dates.join(', '):'No next dates.';};
  const validate=()=>{if(!form)return true;const {title,start,end,all_day:whole}=form.elements,fault=calendarFault(title.value,start.value,end.value,whole.checked);title.setCustomValidity(title.value.trim()?'':'Give it a title.');end.setCustomValidity(fault==='End must be after start.'?fault:'');form.querySelector('button[type=submit]').disabled=!!fault;return !fault;};
  const reminders=()=>{if(!form)return;const rows=[...form.querySelectorAll('[data-calendar-reminder]')],values=rows.map(row=>Number(row.querySelector('select').value));rows.forEach((row,index)=>{const select=row.querySelector('select'),value=values[index];select.replaceChildren();calendarReminderOptions.filter(([n])=>n===value||!values.includes(n)).forEach(([n,label])=>{const option=make('option',label);option.value=String(n);option.selected=n===value;select.append(option);});});form.querySelector('[data-calendar-reminder-add]').disabled=values.length>=calendarReminderOptions.length;};
  if(form){recurrence();reminders();validate();}
  root.addEventListener('click',event=>{const button=event.target.closest('button');if(!button||button.disabled)return;
    if(button.matches('[data-ely-calendar-nav]'))navigate(button.dataset.elyCalendarNav);
    if(button.matches('[data-ely-calendar-day]')){selectDay(button.value);if(view?.dataset.elyCalendar==='mini')emit(root,'open-day',{value:button.value,date:button.value});}
    if(button.matches('[data-calendar-popover-open],[data-calendar-popover-close]')){const open=button.matches('[data-calendar-popover-open]');root.querySelector('[data-calendar-popover]').hidden=!open;root.querySelector('[data-calendar-popover-open]').setAttribute('aria-expanded',String(open));if(open)root.querySelector('[data-calendar-popover] button')?.focus();else root.querySelector('[data-calendar-popover-open]').focus();}
    if(button.matches('[data-calendar-availability-day]')){root.querySelectorAll('[data-calendar-availability-day]').forEach(node=>node.setAttribute('aria-pressed',String(node===button)));root.querySelectorAll('[data-calendar-slots]').forEach(node=>node.hidden=node.dataset.calendarSlots!==button.value);changed(root,'availability-day',button.value);}
    if(button.matches('[data-calendar-slot]')){root.querySelectorAll('[data-calendar-slot]').forEach(node=>node.setAttribute('aria-pressed',String(node===button)));status(root,'Meet '+button.value.replace('T',' '));changed(root,'availability',button.value);emit(root,'pick-time',{value:button.value,start:button.value});}
    if(button.matches('[data-calendar-agenda]'))root.querySelectorAll('[data-calendar-agenda]').forEach(node=>node.setAttribute('aria-selected',String(node===button)));
    if(button.matches('[data-calendar-reminder-remove]')){button.closest('[data-calendar-reminder]').remove();reminders();}
    if(button.matches('[data-calendar-reminder-add]')){const values=[...form.querySelectorAll('[name=reminders]')].map(input=>Number(input.value)),spare=calendarReminderOptions.find(([n])=>!values.includes(n));if(!spare)return;const row=make('div'),select=make('select'),option=make('option',spare[1]),remove=make('button','×');row.dataset.calendarReminder='';select.name='reminders';select.setAttribute('aria-label','Reminder');option.value=String(spare[0]);select.append(option);remove.type='button';remove.dataset.calendarReminderRemove='';remove.setAttribute('aria-label','Remove reminder');row.append(select,remove);form.querySelector('[data-calendar-reminders]').append(row);reminders();}
  },options);
  root.addEventListener('keydown',event=>{const day=event.target.closest('[data-ely-calendar-day]');if(day&&event.key==='Enter'){event.preventDefault();event.stopImmediatePropagation();if(!day.disabled)emit(root,'open-day',{value:day.value,date:day.value});return;}if(day&&['ArrowLeft','ArrowRight','ArrowUp','ArrowDown','PageUp','PageDown'].includes(event.key)){event.preventDefault();event.stopImmediatePropagation();if(day.disabled)return;const page=event.key.startsWith('Page'),delta=({ArrowLeft:-1,ArrowRight:1,ArrowUp:-7,ArrowDown:7,PageUp:-1,PageDown:1})[event.key],date=page?calendarShift(day.value,delta):calendarAdd(day.value,delta);let next=[...view.querySelectorAll('[data-ely-calendar-day]')].find(button=>button.value===date);if(page||!next||view.dataset.elyCalendar!=='year'&&date.slice(0,7)!==shown.slice(0,7)){navigate(delta<0?'previous':'next',date);next=[...view.querySelectorAll('[data-ely-calendar-day]')].find(button=>button.value===date);}selectDay(date);next?.focus();return;}if(event.key==='Escape'&&root.querySelector('[data-calendar-popover]')){root.querySelector('[data-calendar-popover]').hidden=true;root.querySelector('[data-calendar-popover-open]').setAttribute('aria-expanded','false');root.querySelector('[data-calendar-popover-open]').focus();}const row=event.target.closest('[data-calendar-agenda]');if(row&&event.key==='Enter'){event.preventDefault();if(!row.disabled)emit(root,'open-event',{value:row.value});}if(row&&['ArrowUp','ArrowDown'].includes(event.key)){event.preventDefault();const rows=[...root.querySelectorAll('[data-calendar-agenda]')],next=rows[rows.indexOf(row)+(event.key==='ArrowUp'?-1:1)];if(next){next.focus();rows.forEach(node=>node.setAttribute('aria-selected',String(node===next)));}}},options);
  root.addEventListener('input',()=>{if(form){validate();recurrence();}},{...options,capture:true});
  root.addEventListener('change',event=>{if(!form)return;if(event.target.matches('[data-ely-event-all-day]')){const {start,end}=form.elements,first=start.value.slice(0,10),last=end.value.slice(0,10),whole=event.target.checked;start.type=end.type=whole?'date':'datetime-local';start.value=whole?first:first+'T09:00';end.value=whole?last:first+'T10:00';}validate();recurrence();reminders();},options);
  root.addEventListener('submit',event=>{if(event.target===form&&!validate()){event.preventDefault();event.stopImmediatePropagation();form.reportValidity();}},{...options,capture:true});
};

const projectStatuses=['Backlog','Todo','In progress','In review','Done','Canceled'];
const projectSpent=seconds=>{const minutes=Math.floor(Math.max(0,Number(seconds)||0)/60);return minutes>=60?`${Math.floor(minutes/60)}h ${minutes%60}m`:`${minutes}m`;};
const projectClock=seconds=>{seconds=Math.max(0,Math.ceil(seconds));return `${Math.floor(seconds/60).toString().padStart(2,'0')}:${(seconds%60).toString().padStart(2,'0')}`;};
const projectSeconds=value=>{const parts=String(value||'').split(':').map(Number);return parts.every(Number.isFinite)?parts.reduce((total,n)=>total*60+n,0):0;};
const projectLabelFault=(name,labels,except)=>!name.trim()?'A label needs a name.':labels.some(label=>label.key!==except&&label.name.trim().toLocaleLowerCase()===name.trim().toLocaleLowerCase())?'That name is taken.':'';
const projectStep=(lengths,column,index,key)=>{if(key==='ArrowUp')return index>0?[column,index-1]:null;if(key==='ArrowDown')return index+1<lengths[column]?[column,index+1]:null;const next=column+(key==='ArrowLeft'?-1:key==='ArrowRight'?1:0);return next!==column&&next>=0&&next<lengths.length?[next,Math.min(index,lengths[next])]:null;};
const projectStanding=(start,end,today,done,total)=>{done=Math.min(done,total);if(total>0&&done===total)return 'Done';if(today>end)return 'Late';const gone=Math.max(0,Date.parse(today)-Date.parse(start))/Math.max(86400000,Date.parse(end)-Date.parse(start));return done/total+.1<gone?'At risk':'On track';};
const projectNextPhase=(phase,round,rounds)=>phase==='Focus'?{phase:round>=rounds?'Long break':'Short break',round}:{phase:'Focus',round:phase==='Long break'?1:round+1};
const projectTimer=(lengths,phase='Focus',round=1,left)=>{
  let running=false,since=0,banked=0;const length=()=>lengths[phase]||lengths.Focus;
  if(Number.isFinite(left))banked=Math.max(0,length()-left);
  const elapsed=now=>banked+(running?Math.max(0,now-since)/1000:0);
  return {snapshot(now){return {phase,round,running,left:Math.max(0,length()-elapsed(now)),progress:Math.min(100,elapsed(now)/length()*100)}},toggle(now){if(running){banked=elapsed(now);running=false;}else{since=now;running=true;}},next(){({phase,round}=projectNextPhase(phase,round,lengths.rounds));running=false;banked=0;},reset(){phase='Focus';round=1;running=false;banked=0;},tick(now){if(running&&elapsed(now)>=length()){this.next();return true;}return false;}};
};
const projectMove=(root,card,lane,index)=>{
  if(!card||!lane||!root.contains(card)||!root.contains(lane))return;
  const cards=[...lane.querySelectorAll(':scope > [data-card-id]')].filter(node=>node!==card);index=Math.max(0,Math.min(cards.length,index));lane.insertBefore(card,cards[index]||lane.querySelector('[data-project-lane-empty]'));
  root.querySelectorAll('[data-lane-id]').forEach(column=>{const count=column.querySelectorAll(':scope > [data-card-id]').length;const output=column.querySelector(':scope > header output');if(output)output.textContent=String(count);const empty=column.querySelector('[data-project-lane-empty]');if(empty)empty.hidden=count>0;});
  card.focus();const faceStatus=card.querySelector(':scope > header > span');if(faceStatus&&lane.dataset.laneStatus)faceStatus.textContent=lane.dataset.laneStatus;const payload={taskId:card.dataset.cardId,laneId:lane.dataset.laneId,index};changed(root,'task-position',payload.taskId,payload);emit(root,'move-task',payload);
};
const mountProject=(root,lifecycle)=>{
  const options={signal:lifecycle.signal},make=(tag,text)=>{const node=document.createElement(tag);if(text!==undefined)node.textContent=text;if(['button','input','select'].includes(tag)&&root.dataset.elyDisabled==='true')node.disabled=true;return node;},taskRows=()=>[...root.querySelectorAll('[data-project-row]')];
  const taskButton=row=>row.querySelector('[data-project-task-select]'),selectTask=row=>taskRows().forEach(node=>taskButton(node).setAttribute('aria-pressed',String(node===row)));
  const updateSubtasks=section=>{const boxes=[...section.querySelectorAll('[data-ely-task-done]')],count=boxes.filter(box=>box.checked).length;section.querySelector('[data-project-subtask-count]').textContent=`${count} of ${boxes.length}`;const progress=section.querySelector('progress');progress.max=Math.max(1,boxes.length);progress.value=count;};
  root.querySelectorAll('.ely-project-subtasks').forEach(updateSubtasks);
  const labels=()=>[...root.querySelectorAll('[data-project-label]')].map(row=>({key:row.dataset.projectLabel,name:row.querySelector('[data-project-label-name]').dataset.savedName}));
  root.querySelectorAll('[data-project-label-name]').forEach(input=>input.dataset.savedName=input.value);
  const addLabel=name=>{const list=root.querySelector('.ely-project-labels ul'),row=make('li'),color=make('select'),input=make('input'),remove=make('button','×');root.dataset.projectLabelsCreated=String(Number(root.dataset.projectLabelsCreated||0)+1);const key=root.id+'-label-'+root.dataset.projectLabelsCreated;row.dataset.projectLabel=key;color.dataset.projectLabelHue='';color.dataset.calendarHue='0';color.setAttribute('aria-label','Color for '+name);['Blue','Teal','Amber','Rose','Violet','Green','Orange','Cyan'].forEach((label,i)=>{const option=make('option',label);option.value=String(i);color.append(option);});input.dataset.projectLabelName='';input.dataset.savedName=name;input.value=name;input.setAttribute('aria-label','Label name');remove.type='button';remove.dataset.projectLabelDelete='';remove.setAttribute('aria-label','Delete '+name);row.append(color,input,remove);list.append(row);changed(root,'labels',key,{name});emit(root,'create-label',{value:key,name,hue:0});return row;};
  root.querySelectorAll('[data-project-milestone]').forEach(node=>{const {start,end,today,done,total}=node.dataset;if(!start||!end||!today||!(Number(total)>0))return;const standing=projectStanding(start,end,today,Number(done),Number(total));node.dataset.standing=standing;node.querySelector('[data-project-standing]').textContent=standing;node.querySelector('progress').value=Math.max(0,Math.min(100,Number(done)/Number(total)*100));const days=Math.round((Date.parse(end)-Date.parse(today))/86400000);node.querySelector('[data-project-due]').textContent=standing==='Done'?'Due '+new Intl.DateTimeFormat('en',{month:'short',day:'numeric',timeZone:'UTC'}).format(new Date(end+'T12:00Z')):days===0?'Due today':days===1?'Due tomorrow':days>1?`${days} days left`:days===-1?'A day late':`${-days} days late`;});
  root.querySelectorAll('[data-project-load]').forEach(node=>node.dataset.overload=String(Number(node.dataset.assigned)>Number(node.dataset.capacity)));
  const tracker=root.querySelector('[data-project-tracker]'),pomodoro=root.querySelector('[data-project-pomodoro]');let started=null,trackedTask='',trackedSeconds=0;
  const trackerTotal=()=>{if(tracker)tracker.querySelector('[data-project-time-total]').textContent=projectSpent([...tracker.querySelectorAll('[data-seconds]')].reduce((total,node)=>total+Number(node.dataset.seconds||0),0));};trackerTotal();
  const track=()=>{const form=tracker.querySelector('form'),input=form.elements.task,control=form.querySelector('button');if(started===null){const name=input.value.trim();if(!name){input.setCustomValidity('Name the task to time.');input.reportValidity();return;}input.setCustomValidity('');trackedTask=name;trackedSeconds=0;started=performance.now();input.readOnly=true;control.textContent='Stop';control.setAttribute('aria-pressed','true');emit(root,'start-timer',{task:name});}
    else{trackedSeconds=Math.max(0,(performance.now()-started)/1000);started=null;const row=make('li');row.dataset.seconds=String(trackedSeconds);row.append(make('span',trackedTask),make('time',projectSpent(trackedSeconds)));tracker.querySelector('ul').prepend(row);trackerTotal();input.value='';input.readOnly=false;control.textContent='Start';control.setAttribute('aria-pressed','false');tracker.querySelector('[data-ely-timer]').textContent='00:00';emit(root,'log-time',{task:trackedTask,seconds:trackedSeconds});input.focus();}changed(root,'timer',started!==null,{task:trackedTask,seconds:trackedSeconds});};
  let cycle;
  if(pomodoro){const d=pomodoro.dataset;cycle=projectTimer({Focus:Math.max(1,Number(d.focus)||25)*60,'Short break':Math.max(1,Number(d.short)||5)*60,'Long break':Math.max(1,Number(d.long)||15)*60,rounds:Math.max(1,Number(d.rounds)||4)},pomodoro.querySelector('[data-project-phase]').textContent,1,projectSeconds(pomodoro.querySelector('[data-ely-timer]').textContent));}
  const renderCycle=()=>{if(!cycle)return;const state=cycle.snapshot(performance.now());pomodoro.querySelector('[data-ely-timer]').textContent=projectClock(state.left);pomodoro.querySelector('[data-project-phase]').textContent=state.phase;pomodoro.querySelector('[data-ely-timer-circle]').setAttribute('stroke-dasharray',`${state.progress} 100`);const control=pomodoro.querySelector('[data-ely-toggle=timer]');control.setAttribute('aria-pressed',String(state.running));control.textContent=state.running?'Pause':'Start';const dots=pomodoro.querySelector('[data-project-rounds]');dots.replaceChildren();for(let i=1;i<=Number(pomodoro.dataset.rounds);i++){const dot=make('span','●');dot.dataset.done=String(i<state.round||i===state.round&&state.phase!=='Focus');dots.append(dot);}return state;};
  // Keep caller Progress on the first static render; subsequent controls use elapsed time.
  if(cycle){const progress=pomodoro.dataset.elyTimerProgress;renderCycle();pomodoro.querySelector('[data-ely-timer-circle]').setAttribute('stroke-dasharray',`${Math.max(0,Math.min(100,Number(progress)||0))} 100`);}
  if(tracker||cycle){const interval=setInterval(()=>{if(tracker&&started!==null)tracker.querySelector('[data-ely-timer]').textContent=projectClock((performance.now()-started)/1000);if(cycle){if(cycle.tick(performance.now())){const state=renderCycle();emit(root,'phase-change',{phase:state.phase,round:state.round});}else if(cycle.snapshot(performance.now()).running)renderCycle();}},250);lifecycle.signal.addEventListener('abort',()=>clearInterval(interval),{once:true});}
  const database=root.querySelector('[data-project-database]'),records=database?[...database.querySelectorAll('[data-project-record]')].map(row=>({value:row.dataset.projectRecord,title:row.querySelector('button').textContent,status:row.dataset.status,priority:row.dataset.priority,assignee:row.dataset.assignee,start:row.dataset.start,due:row.dataset.due,row})):[];
  const recordButton=record=>{const button=make('button',record.title);button.type='button';button.dataset.elyAction='open-task';button.value=record.value;return button;};
  const databaseBody=database?.querySelector('[data-project-database-view]'),savedTable=databaseBody?.querySelector('table');let databaseMonth=records.map(record=>record.due).filter(value=>calendarDate(value)).sort()[0]||database?.dataset.today||calendarISO(new Date());
  const renderDatabase=layout=>{if(!database)return;database.dataset.layout=layout;database.querySelectorAll('[data-project-layout]').forEach(button=>{button.setAttribute('aria-selected',String(button.value===layout));button.tabIndex=button.value===layout?0:-1;});databaseBody.replaceChildren();databaseBody.className='ely-project-database-'+layout.toLowerCase();
    if(layout==='Table'){databaseBody.append(savedTable);records.forEach(record=>record.row.querySelector('[data-project-status]').textContent=record.status);}
    if(layout==='Gallery'){records.forEach(record=>{const card=make('article');card.append(make('small',record.status),recordButton(record),make('small',[record.priority,record.assignee,record.due].filter(Boolean).join(' · ')));databaseBody.append(card);});}
    if(layout==='Board'){databaseBody.classList.add('ely-kanban');projectStatuses.forEach(status=>{const lane=make('section');lane.className='ely-kanban-lane';lane.dataset.laneId=status;lane.dataset.laneStatus=status;const header=make('header');header.append(make('h2',status),make('output',String(records.filter(record=>record.status===status).length)));lane.append(header);records.filter(record=>record.status===status).forEach(record=>{const card=make('article');card.dataset.cardId=record.value;card.tabIndex=0;card.draggable=root.dataset.elyDisabled!=='true';card.append(recordButton(record),make('small',record.priority+' · '+record.assignee));lane.append(card);});databaseBody.append(lane);});}
    if(layout==='Calendar'){const head=make('header'),prev=make('button','‹'),next=make('button','›');prev.type=next.type='button';prev.dataset.projectMonth='-1';next.dataset.projectMonth='1';prev.setAttribute('aria-label','Previous month');next.setAttribute('aria-label','Next month');head.append(prev,make('h3',databaseMonth.slice(0,7)),next);const grid=make('div');grid.className='ely-project-database-month';calendarMonthDays(databaseMonth).forEach(date=>{const cell=make('article');cell.append(make('time',String(Number(date.slice(8)))));records.filter(record=>record.due===date).forEach(record=>cell.append(recordButton(record)));grid.append(cell);});databaseBody.append(head,grid);}
    if(layout==='Timeline'){const dated=records.filter(record=>calendarDate(record.start)&&calendarDate(record.due)&&record.start<=record.due),first=dated.map(record=>record.start).sort()[0],last=dated.map(record=>record.due).sort().at(-1),span=first?Math.max(1,(Date.parse(last)-Date.parse(first))/86400000+1):1;databaseBody.append(make('p',first?`${first} – ${last}`:'No dated tasks.'));dated.forEach(record=>{const row=make('article'),track=make('div'),button=recordButton(record);row.append(make('span',record.status));track.className='ely-project-timeline-track';button.style.marginLeft=((Date.parse(record.start)-Date.parse(first))/86400000/span*100)+'%';button.style.width=(((Date.parse(record.due)-Date.parse(record.start))/86400000+1)/span*100)+'%';button.title=record.start+' – '+record.due;track.append(button);row.append(track);databaseBody.append(row);});const undated=records.filter(record=>!record.start||!record.due).length,backward=records.filter(record=>record.start&&record.due&&record.start>record.due).length;if(undated)databaseBody.append(make('small',`${undated} without a start and a due day`));if(backward)databaseBody.append(make('small',`${backward} due before their start`));}
    changed(root,'layout',layout);
  };if(database)renderDatabase(database.dataset.layout);
  const move=(card,lane,index)=>{projectMove(root,card,lane,index);if(database){const record=records.find(record=>record.value===card.dataset.cardId);if(record){record.status=lane.dataset.laneStatus;emit(root,'set-status',{taskId:record.value,status:record.status});}}};
  root.addEventListener('click',event=>{const button=event.target.closest('button');if(!button||button.disabled)return;
    if(button.matches('[data-ely-kanban-move]')){const card=button.closest('[data-card-id]'),lanes=[...root.querySelectorAll('[data-lane-id]')],lane=card?.closest('[data-lane-id]');if(lane){const next=lanes[(lanes.indexOf(lane)+1)%lanes.length];move(card,next,next.querySelectorAll(':scope > [data-card-id]').length);}else emit(root,'move-task',{taskId:card?.dataset.cardId||button.value,laneId:'',index:0});}
    if(button.dataset.elyAction==='edit'){const title=root.querySelector('[data-project-properties] input[name=title]');title?.focus();title?.select();}
    if(button.matches('[data-project-close],[data-project-reopen]')){const closed=button.matches('[data-project-close]');root.querySelector('[data-project-detail]').hidden=closed;root.querySelector('[data-project-reopen]').hidden=!closed;(closed?root.querySelector('[data-project-reopen]'):root.querySelector('[data-project-close]')).focus();emit(root,closed?'close-task':'open-task',{value:root.querySelector('[data-project-properties]').dataset.taskId});}
    if(button.matches('[data-project-label-delete]')){const row=button.closest('[data-project-label]'),value=row.dataset.projectLabel;row.remove();emit(root,'delete-label',{value});changed(root,'labels',value,{removed:true});}
    if(pomodoro&&button.matches('[data-ely-toggle=timer]')){cycle.toggle(performance.now());const state=renderCycle();changed(root,'timer',state.running);}
    if(pomodoro&&button.matches('[data-project-skip]')){cycle.next();const state=renderCycle();emit(root,'phase-change',{phase:state.phase,round:state.round});}
    if(pomodoro&&button.matches('[data-project-reset]')){cycle.reset();renderCycle();}
    if(button.matches('[data-project-layout]'))renderDatabase(button.value);
    if(button.matches('[data-project-month]')){databaseMonth=calendarShift(databaseMonth,Number(button.dataset.projectMonth));renderDatabase('Calendar');}
  },options);
  root.addEventListener('click',event=>{const card=event.target.closest('[data-card-id]'),row=event.target.closest('[data-project-row]');if(row&&!taskButton(row).disabled&&!event.target.closest('input'))selectTask(row);if(card&&!event.target.closest('button,input,select'))emit(root,'open-task',{value:card.dataset.cardId});},options);
  root.addEventListener('dblclick',event=>{const row=event.target.closest('[data-project-row]');if(row&&!taskButton(row).disabled&&!event.target.closest('input'))emit(root,'open-task',{value:row.dataset.taskId});},options);
  root.addEventListener('change',event=>{const input=event.target;if(input.matches('[data-ely-task-done]')){const section=input.closest('.ely-project-subtasks');if(section)updateSubtasks(section);const row=input.closest('[data-project-row]');if(row){const output=row.querySelector('output');if(output)output.textContent=input.checked?'Done':'Todo';}emit(root,'toggle-task',{taskId:input.value,done:input.checked});}
    if(input.matches('[data-project-property]')){const form=input.closest('form');if(input.name==='title'){input.value=input.value.trim();input.setCustomValidity(input.value?'':'Give the task a title.');}if(!form.reportValidity())return;const data=new FormData(form);changed(root,input.name,input.value,{taskId:form.dataset.taskId});emit(root,'update-task',{taskId:form.dataset.taskId,field:input.name,value:input.value,formData:data,values:[...data]});}
    if(input.matches('[data-project-label-name]')){const row=input.closest('[data-project-label]'),name=input.value.trim(),fault=projectLabelFault(name,labels(),row.dataset.projectLabel);input.setCustomValidity(fault);if(fault){status(root,fault);input.reportValidity();return;}input.value=name;input.dataset.savedName=name;status(root,'');emit(root,'rename-label',{value:row.dataset.projectLabel,name});}
    if(input.matches('[data-project-label-hue]')){input.dataset.calendarHue=input.value;emit(root,'recolor-label',{value:input.closest('[data-project-label]').dataset.projectLabel,hue:Number(input.value)});}
  },options);
  root.addEventListener('input',event=>{if(event.target.matches('[data-project-label-name],[name=label],[name=task],[name=subtask],[name=title]'))event.target.setCustomValidity('');},options);
  root.addEventListener('submit',event=>{const form=event.target;
    if(form.matches('[data-project-track-form]')){event.preventDefault();event.stopImmediatePropagation();track();return;}
    if(form.matches('[data-project-label-create]')){event.preventDefault();event.stopImmediatePropagation();const input=form.elements.label,name=input.value.trim(),fault=projectLabelFault(name,labels());input.setCustomValidity(fault);status(root,fault);if(fault){input.reportValidity();return;}addLabel(name);input.value='';return;}
    if(form.dataset.elySubmit==='add-subtask'){event.preventDefault();event.stopImmediatePropagation();const input=form.elements.subtask,name=input.value.trim();if(!name){input.setCustomValidity('Name the subtask.');input.reportValidity();return;}const section=form.closest('.ely-project-subtasks'),row=make('li'),label=make('label'),box=make('input');root.dataset.projectSubtasksCreated=String(Number(root.dataset.projectSubtasksCreated||0)+1);box.type='checkbox';box.value=root.id+'-step-'+root.dataset.projectSubtasksCreated;box.dataset.elyTaskDone='';label.append(box,make('span',name));row.append(label);section.querySelector('ul').append(row);updateSubtasks(section);const data=new FormData(form);emit(root,'add-subtask',{value:box.value,title:name,formData:data,values:[...data]});input.value='';input.setCustomValidity('');}
  },{...options,capture:true});
  root.addEventListener('keydown',event=>{const row=event.target.closest('[data-project-row]'),card=event.target.closest('[data-card-id]');if(event.target.matches('input,textarea,select')){if(event.key==='Escape'&&event.target.matches('[data-project-label-name]')){event.target.value=event.target.dataset.savedName;event.target.setCustomValidity('');}if(event.key==='Enter'&&event.target.matches('[data-project-label-name]')){event.preventDefault();event.target.dispatchEvent(new Event('change',{bubbles:true}));}return;}
    if(card&&event.altKey){const lanes=[...root.querySelectorAll('[data-lane-id]')],lane=card.closest('[data-lane-id]'),cards=[...lane.querySelectorAll(':scope > [data-card-id]')],next=projectStep(lanes.map(node=>node.querySelectorAll(':scope > [data-card-id]').length),lanes.indexOf(lane),cards.indexOf(card),event.key);if(next){event.preventDefault();move(card,lanes[next[0]],next[1]);}return;}
    if(row&&taskButton(row).disabled)return;
    if((row||card)&&event.key==='Enter'){event.preventDefault();if(row)selectTask(row);emit(root,'open-task',{value:row?.dataset.taskId||card.dataset.cardId});}
    if(row&&['ArrowUp','ArrowDown'].includes(event.key)){event.preventDefault();const rows=taskRows().filter(node=>!taskButton(node).disabled),next=rows[rows.indexOf(row)+(event.key==='ArrowUp'?-1:1)];if(next){taskButton(next).focus();selectTask(next);}}
    if(event.target.matches('[data-project-layout]')&&['ArrowLeft','ArrowRight','Home','End'].includes(event.key)){event.preventDefault();const tabs=[...database.querySelectorAll('[data-project-layout]')],index=tabs.indexOf(event.target),next=event.key==='Home'?0:event.key==='End'?tabs.length-1:(index+(event.key==='ArrowLeft'?-1:1)+tabs.length)%tabs.length;tabs[next].click();tabs[next].focus();}
  },options);
  let dragged;
  root.addEventListener('dragstart',event=>{dragged=event.target.closest('[data-card-id]');if(dragged)event.dataTransfer?.setData('text/plain',dragged.dataset.cardId);},options);
  root.addEventListener('dragover',event=>{if(dragged&&event.target.closest('[data-lane-id]'))event.preventDefault();},options);
  root.addEventListener('drop',event=>{const lane=event.target.closest('[data-lane-id]');if(!dragged||!lane)return;event.preventDefault();const cards=[...lane.querySelectorAll(':scope > [data-card-id]')].filter(card=>card!==dragged),index=cards.filter(card=>{const rect=card.getBoundingClientRect();return event.clientY>rect.top+rect.height/2;}).length;move(dragged,lane,index);dragged=null;},options);
  root.addEventListener('dragend',()=>{dragged=null;},options);
};

// Trace 418: millisecond ranges stay independent of caller span IDs and track labels.
const traceValidRange=range=>range.every(Number.isFinite)&&range[1]>range[0]&&Number.isFinite(range[1]-range[0]);
const traceZoom=(range,at,factor)=>{const pivot=range[0]+(range[1]-range[0])*Math.max(0,Math.min(1,at));return [pivot-(pivot-range[0])*factor,pivot+(range[1]-pivot)*factor];};
const traceRuler=(range,width,room=64)=>{if(!traceValidRange(range)||width<=0)return [];const length=range[1]-range[0],nice=count=>{const raw=length/count,power=10**Math.floor(Math.log10(raw)),fraction=raw/power;return (fraction<=1?1:fraction<=2?2:fraction<=5?5:10)*power;};let step=nice(1);for(let count=6;count>=2;count--){const candidate=nice(count);if(candidate/length*width>=room){step=candidate;break;}}const ticks=[];for(let n=Math.ceil(range[0]/step);ticks.length<6;n++){const time=n*step;if(!Number.isFinite(time)||(range[1]-time)/length*width<room)break;ticks.push({time,left:(time-range[0])/length*100,label:`${Number(time.toFixed(Math.min(12,Math.max(0,-Math.floor(Math.log10(step))))))} ms`});}return ticks;};
const traceGeometry=(start,end,range)=>{if(!Number.isFinite(start)||!Number.isFinite(end)||end<=start||!traceValidRange(range)||end<=range[0]||start>=range[1])return null;const length=range[1]-range[0],left=Math.max(0,(start-range[0])/length),right=Math.min(1,(end-range[0])/length);return {left:left*100,width:(right-left)*100};};
const traceSummary=span=>`${span.dataset.traceLabel||span.value} · ${(Number(span.dataset.traceEnd)-Number(span.dataset.traceStart)).toFixed(1)} ms · from ${Number(span.dataset.traceStart).toFixed(1)} to ${Number(span.dataset.traceEnd).toFixed(1)} ms`;
const traceTint=label=>{let hash=0;for(const byte of new TextEncoder().encode(label))hash=(Math.imul(hash,31)+byte)>>>0;return hash%8;};
const traceSelect=(root,trace,span,notify=true)=>{const spans=[...trace.querySelectorAll('[data-ely-trace-span]')];spans.forEach(item=>item.setAttribute('aria-pressed',String(item===span)));root.dataset.elyTraceSelection=span.value;const output=trace.querySelector('[data-ely-trace-selection]');if(output)output.textContent=traceSummary(span);if(notify){const payload={value:span.value,start:span.dataset.traceStart,end:span.dataset.traceEnd,index:spans.indexOf(span),duration:Number(span.dataset.traceEnd)-Number(span.dataset.traceStart),track:span.closest('[role="listitem"]')?.querySelector('h3')?.textContent||''};changed(root,'trace-span',span.value,payload);emit(root,'select-trace-span',payload);}};
const traceCellNumber=cell=>{if(cell?.dataset?.evalNumber!==undefined)return Number(cell.dataset.evalNumber);const text=cell?.textContent.trim()||'';return /^[-+]?\d[\d,]*(?:\.\d+)?\s*(?:%|ms|s)?$/.test(text)?Number(text.replace(/[,\s%]|ms|s/g,'')):null;};
const traceSort=(table,button)=>{const headers=[...table.querySelectorAll('[data-ely-eval-sort]')],column=headers.indexOf(button),heading=button.closest('th'),descending=heading.getAttribute('aria-sort')==='ascending',rows=[...(table.tBodies[0]?.rows||[])];headers.forEach(item=>item.closest('th').setAttribute('aria-sort',item===button?(descending?'descending':'ascending'):'none'));rows.sort((a,b)=>{const x=a.cells[column],y=b.cells[column],xn=traceCellNumber(x),yn=traceCellNumber(y),comparison=xn!==null&&yn!==null?xn-yn:(x?.textContent||'').localeCompare(y?.textContent||'',undefined,{numeric:true});return descending?-comparison:comparison;});rows.forEach(row=>table.tBodies[0].append(row));return {column:button.value,direction:descending?'descending':'ascending'};};
const mountTrace=(root,lifecycle)=>{
  const options={signal:lifecycle.signal};
  root.querySelectorAll('[data-ely-trace]').forEach(trace=>{
    const duration=Number(trace.dataset.elyTraceDuration),fallback=Number.isFinite(duration)&&duration>0?duration:1,initial=[Number(trace.dataset.traceRangeStart),Number(trace.dataset.traceRangeEnd)];let range=traceValidRange(initial)?initial:[0,fallback];const baseLength=range[1]-range[0],spans=[...trace.querySelectorAll('[data-ely-trace-span]')],ruler=trace.querySelector('[data-ely-trace-ruler]'),track=trace.querySelector('.ely-agent-trace-track'),slider=trace.querySelector('[data-ely-trace-zoom]');
    const draw=()=>{trace.dataset.traceRangeStart=String(range[0]);trace.dataset.traceRangeEnd=String(range[1]);trace.style.setProperty('--ely-trace-zoom',String(baseLength/(range[1]-range[0])));trace.style.setProperty('--ely-trace-duration',String(range[1]-range[0]));spans.forEach(span=>{const geometry=traceGeometry(Number(span.dataset.traceStart),Number(span.dataset.traceEnd),range);span.hidden=!geometry;if(geometry){span.style.left=`${geometry.left}%`;span.style.width=`${geometry.width}%`;}span.dataset.traceTint=String(traceTint(span.dataset.traceLabel||span.value));span.title=traceSummary(span);});if(ruler){ruler.replaceChildren();traceRuler(range,track?.getBoundingClientRect().width||0).forEach(tick=>{const label=document.createElement('span');label.style.left=`${tick.left}%`;label.textContent=tick.label;ruler.append(label);});}};
    const update=(next,type)=>{if(!traceValidRange(next))return;range=next;draw();if(slider)slider.value=String(baseLength/(range[1]-range[0]));const payload={start:range[0],end:range[1],range:[...range],type};changed(root,'trace-zoom',baseLength/(range[1]-range[0]),payload);emit(root,'change-trace-range',payload);};
    draw();const selected=spans.find(span=>span.getAttribute('aria-pressed')==='true');if(selected)traceSelect(root,trace,selected,false);
    trace.addEventListener('click',event=>{const span=event.target.closest('[data-ely-trace-span]');if(span&&!span.disabled&&trace.dataset.traceDisabled!=='true')traceSelect(root,trace,span);},options);
    slider?.addEventListener('input',()=>{if(!slider.disabled&&trace.dataset.traceDisabled!=='true'){const zoom=Number(slider.value);if(Number.isFinite(zoom)&&zoom>0)update([range[0],range[0]+baseLength/zoom],'range');}},options);
    trace.addEventListener('wheel',event=>{if(trace.dataset.traceDisabled==='true'||!track)return;const bounds=track.getBoundingClientRect();if(bounds.width<=0)return;const unit=event.deltaMode===1?16:event.deltaMode===2?bounds.width:1,x=event.deltaX*unit,y=event.deltaY*unit;event.preventDefault();if(Math.abs(x)>Math.abs(y)){const shift=x/bounds.width*(range[1]-range[0]);update(range.map(value=>value+shift),'pan');}else if(y)update(traceZoom(range,(event.clientX-bounds.left)/bounds.width,Math.exp(y/400)),'wheel');},{...options,passive:false});
    if(typeof ResizeObserver!=='undefined'&&track){const observer=new ResizeObserver(draw);observer.observe(track);lifecycle.signal.addEventListener('abort',()=>observer.disconnect(),{once:true});}
  });
  root.querySelectorAll('.ely-agent-evals table').forEach(table=>{
    const headers=[...table.querySelectorAll('[data-ely-eval-sort]')];headers.forEach((button,column)=>{button.closest('th').dataset.evalColumn=button.value;[...(table.tBodies[0]?.rows||[])].forEach(row=>{const cell=row.cells[column];if(!cell)return;cell.dataset.evalColumn=button.value;if(button.value==='result'&&/^(Pass|Fail)$/.test(cell.textContent)){cell.dataset.evalResult=cell.textContent.toLowerCase();const tag=document.createElement('span');tag.textContent=cell.textContent;cell.replaceChildren(tag);}if(button.value==='score'){const number=traceCellNumber(cell);if(number===null)return;const score=cell.textContent.includes('%')?number/100:number;if(score<0||score>1)return;cell.dataset.evalNumber=String(score);const progress=document.createElement('progress'),label=document.createElement('span');progress.max=1;progress.value=score;progress.setAttribute('aria-label','Score');label.textContent=`${Math.round(score*100)}%`;cell.replaceChildren(progress,label);}});});
    table.addEventListener('click',event=>{const button=event.target.closest('[data-ely-eval-sort]');if(!button||button.disabled)return;const payload=traceSort(table,button);changed(root,'eval-sort',button.value,payload);emit(root,'sort-evaluations',payload);},options);
  });
};

register('communication',root=>{
  const lifecycle=new AbortController();
  root.querySelectorAll('.ely-communication-avatar').forEach(avatar=>{avatar.dataset.traceTint=String(traceTint(avatar.dataset.avatarName||avatar.title||avatar.textContent));});
  mountTrace(root,lifecycle);
  if(root.dataset.elyComponent?.startsWith('mail/'))mountMail(root,lifecycle);
  if(root.dataset.elyComponent?.startsWith('calendar/'))mountCalendar(root,lifecycle);
  if(root.dataset.elyComponent?.startsWith('project/')){mountProject(root,lifecycle);mountProjectCharts(root,lifecycle);}
  const mathCleanups=[...root.querySelectorAll('math[data-ely-math]')].map(mountMathML);
  root.querySelectorAll('[data-ely-media-picker]').forEach(filterMessagingMedia);
  root.querySelectorAll('[data-ely-ratio]').forEach(node=>{const ratio=Number(node.dataset.elyRatio);if(Number.isFinite(ratio)&&ratio>0)node.style.setProperty('--ely-media-ratio',String(ratio));});
  root.querySelectorAll('[data-ely-local-time]').forEach(node=>{try{node.textContent=new Intl.DateTimeFormat(undefined,{timeZone:node.dataset.zone,hour:'2-digit',minute:'2-digit',hour12:false}).format(new Date());}catch{/* Keep the caller fallback for an unknown zone. */}});
  root.querySelectorAll('[data-ely-members]').forEach(list=>{
    const rows=[...list.querySelectorAll('[data-ely-member]')].sort((a,b)=>(a.querySelector('strong')?.textContent||'').localeCompare(b.querySelector('strong')?.textContent||''));
    for(const [label,offline] of [['Online',false],['Offline',true]]){const group=rows.filter(row=>(row.dataset.presence==='offline')===offline);if(!group.length)continue;const heading=document.createElement('h3');heading.textContent=label+' '+group.length;list.append(heading,...group);}
    const selected=rows.find(row=>row.getAttribute('aria-selected')==='true')||rows[0];if(selected){selected.setAttribute('aria-selected','true');root.querySelectorAll('[data-ely-profile]').forEach(card=>card.hidden=card.dataset.elyProfile!==selected.value);}
  });
  const gridObservers=[...root.querySelectorAll('[data-ely-video-grid]')].map(grid=>{const resize=()=>grid.style.setProperty('--ely-video-columns',String(messagingColumns(grid.children.length,grid.clientWidth)));const observer=new ResizeObserver(resize);observer.observe(grid);resize();return observer;});
  const profiles=[...root.querySelectorAll('[data-ely-profile]')];if(profiles.length&&profiles.every(profile=>profile.hidden))profiles[0].hidden=false;
  const onMessagingClick=event=>{
    const button=event.target.closest('button');if(!button||!root.contains(button)||button.disabled)return;
    if(button.matches('[data-ely-member]')){selectMessagingMember(root,button);return;}
    if(button.matches('[data-ely-status-suggestion]')){const form=button.closest('form');form.querySelector('[data-ely-status-text]').value=button.value;form.elements.emoji.value=button.dataset.emoji||'';form.elements.clear_after.value=button.dataset.clear;form.querySelector('[data-ely-save-status]').disabled=!button.value.trim();changed(root,'status-draft',button.value);return;}
    if(button.matches('[data-ely-clear-status]')){const form=button.closest('form');form.querySelector('[data-ely-status-text]').value='';form.elements.emoji.value='';form.querySelector('[data-ely-save-status]').disabled=true;button.hidden=true;root.querySelector('[data-ely-saved-status]').textContent='No status set.';changed(root,'status','');return;}
    if(button.matches('[data-ely-call-toggle]')){const control=button.dataset.elyCallToggle,on=button.getAttribute('aria-pressed')!=='true';root.querySelectorAll('[data-ely-call-toggle="'+control+'"]').forEach(item=>item.setAttribute('aria-pressed',String(on)));changed(root,control,on);emit(root,'set-'+control,{value:root.querySelector('[data-ely-call-join]')?.value||'',enabled:on});return;}
    if(button.matches('[data-ely-call-join],[data-ely-call-leave]')){const joined=button.matches('[data-ely-call-join]');root.querySelector('[data-ely-call-active]').hidden=!joined;root.querySelector('[data-ely-call-left]').hidden=joined;changed(root,'joined',joined);return;}
    if(button.matches('[data-ely-call-answer-choice]')){root.querySelector('[data-ely-call-answer]').textContent='You '+button.dataset.elyCallAnswerChoice+' the call.';return;}
    if(button.matches('[data-ely-sticker-pack]')){const picker=button.closest('[data-ely-media-picker]');picker.querySelectorAll('[data-ely-sticker-pack]').forEach(item=>item.setAttribute('aria-pressed',String(item===button)));filterMessagingMedia(picker);return;}
    if(button.matches('[data-ely-gif-category]')){const query=button.closest('[data-ely-media-picker]').querySelector('[data-ely-media-query]');query.value=button.value;query.dispatchEvent(new Event('input',{bubbles:true}));return;}
    if(button.matches('[data-ely-media-pick]')){const picker=button.closest('[data-ely-media-picker]'),preview=picker.parentElement.querySelector('[data-ely-media-preview]'),img=button.querySelector('img');picker.querySelectorAll('[data-ely-media-pick]').forEach(item=>item.setAttribute('aria-selected',String(item===button)));preview.replaceChildren(document.createTextNode([preview.dataset.label||'Selected',preview.dataset.time].filter(Boolean).join(' · ')+' '));if(img)preview.append(img.cloneNode(true));else preview.append(document.createTextNode(button.textContent));changed(root,'media',button.value);emit(root,'select',{value:button.value});emit(root,'pick-'+picker.dataset.elyMediaPicker,{value:button.value,url:img?.getAttribute('src')||''});return;}
  };
  const onMessagingInput=event=>{const input=event.target;if(input.matches('[data-ely-media-query]')){const picker=input.closest('[data-ely-media-picker]');filterMessagingMedia(picker);changed(root,'query',input.value);if(picker.dataset.elyMediaPicker==='gif')emit(root,'query-gifs',{query:input.value});}if(input.matches('[data-ely-status-text]'))input.form.querySelector('[data-ely-save-status]').disabled=!input.value.trim();};
  const onMessagingSubmit=event=>{const form=event.target;if(!form.matches('[data-ely-status-form]')||!form.reportValidity())return;const text=form.querySelector('[data-ely-status-text]').value,emoji=form.elements.emoji.value,clear=form.elements.clear_after.value;if(!text.trim())return;root.querySelector('[data-ely-saved-status]').textContent=messagingStatusText(emoji,text,clear);form.querySelector('[data-ely-clear-status]').hidden=false;changed(root,'status',text,{emoji,clearAfter:clear});};
  const onMessagingKey=event=>{const member=event.target.closest('[data-ely-member]'),sticker=event.target.closest('[data-ely-media-picker="sticker"]');if(member&&event.key==='Enter'){emit(root,'message-member',{value:member.value});return;}if(!member&&!sticker)return;const choices=member?[...root.querySelectorAll('[data-ely-member]:not(:disabled)')]:[...sticker.querySelectorAll('[data-ely-media-item]:not([hidden]) button:not(:disabled)')];const index=choices.indexOf(event.target),delta={ArrowLeft:-1,ArrowRight:1,ArrowUp:member?-1:-4,ArrowDown:member?1:4}[event.key];if(sticker&&index<0&&event.key==='ArrowDown'&&choices.length){event.preventDefault();choices[0].focus();return;}if(delta===undefined||index<0)return;const next=choices[index+delta];if(next){event.preventDefault();next.focus();if(member)selectMessagingMember(root,next);}};
  const onIncomingCancel=event=>{const dialog=event.target;if(!dialog.matches?.('[data-ely-incoming]'))return;root.querySelector('[data-ely-call-answer]').textContent='You declined the call.';emit(root,'decline-call',{value:dialog.querySelector('[data-ely-action="decline-call"]').value});};
  root.addEventListener('click',onMessagingClick);root.addEventListener('input',onMessagingInput);root.addEventListener('submit',onMessagingSubmit);root.addEventListener('keydown',onMessagingKey);
  const incomingDialogs=[...root.querySelectorAll('[data-ely-incoming]')];incomingDialogs.forEach(dialog=>dialog.addEventListener('cancel',onIncomingCancel));
  lifecycle.signal.addEventListener('abort',()=>{gridObservers.forEach(observer=>observer.disconnect());incomingDialogs.forEach(dialog=>dialog.removeEventListener('cancel',onIncomingCancel));root.removeEventListener('click',onMessagingClick);root.removeEventListener('input',onMessagingInput);root.removeEventListener('submit',onMessagingSubmit);root.removeEventListener('keydown',onMessagingKey);});
  root.querySelectorAll('[data-ely-timer-progress]').forEach(timer=>{const progress=Math.max(0,Math.min(100,Number(timer.dataset.elyTimerProgress)||0));timer.querySelector('[data-ely-timer-circle]')?.setAttribute('stroke-dasharray',`${progress} 100`);});
  root.querySelectorAll('[data-ely-pointer-x][data-ely-pointer-y]').forEach(pointer=>{pointer.style.setProperty('--ely-pointer-x',`${pointer.dataset.elyPointerX}%`);pointer.style.setProperty('--ely-pointer-y',`${pointer.dataset.elyPointerY}%`);});
  root.querySelectorAll('[data-ely-media-width][data-ely-media-height]').forEach(media=>{const width=Number(media.dataset.elyMediaWidth),height=Number(media.dataset.elyMediaHeight);if(width>0&&height>0)media.style.setProperty('--ely-media-ratio',`${width} / ${height}`);});
  const onStream=event=>{
    if(event.target!==root||typeof event.detail?.text!=='string')return;
    const target=root.querySelector('[data-ely-stream]');if(target){target.replaceChildren(document.createTextNode(event.detail.text));target.dataset.elyStreamValue=event.detail.text;}
    const out=root.querySelector('[data-ely-stream-status]');if(out)out.textContent=event.detail.status||'';
    const caret=root.querySelector('[data-ely-stream-caret]');if(caret)caret.hidden=['done','complete','failed','stopped'].includes(event.detail.status);
  };
  let calendarPointer;
  root.addEventListener('pointercancel',()=>{calendarPointer=undefined;},{signal:lifecycle.signal});
  const onClick=event=>{
    const element=event.target.closest('button,a[data-ely-attachment]');if(!element||!root.contains(element)||element.disabled)return;
    if(element.matches('[data-ely-member],[data-ely-call-toggle],[data-ely-media-pick],[data-ely-mailbox],[data-ely-mail-label]'))return;
    if(element.matches('[data-ely-thread-open],[data-ely-thread-close]')){const thread=element.closest('.ely-messaging-thread'),open=element.matches('[data-ely-thread-open]'),panel=thread.querySelector('[data-ely-thread-panel]'),trigger=thread.querySelector('[data-ely-thread-open]');panel.hidden=!open;trigger.setAttribute('aria-expanded',String(open));if(!open)trigger.focus();changed(root,'thread-open',open);return;}
    if(element.matches('.ely-messaging-pins [data-ely-action="open"]')){const val=element.dataset.elyValue||element.value||'',doc=root.ownerDocument,win=doc.defaultView,esc=win.CSS?.escape?win.CSS.escape(val):val,sel=element.dataset.elyPinTarget;let target=null;if(sel)target=sel.startsWith('#')?doc.getElementById(sel.slice(1)):doc.querySelector(sel);if(!target&&val)target=doc.getElementById(val)||doc.getElementById(`msg-${val}`)||doc.querySelector(`[data-message-id="${esc}"]`);target?.scrollIntoView?.({behavior:'smooth',block:'center'});const pop=element.closest('[popover]');if(pop&&typeof pop.hidePopover==='function'){try{pop.hidePopover();}catch{}}return;}
    if(element.matches('[data-ely-unpin]')){const pins=element.closest('.ely-messaging-pins'),val=element.value||element.dataset.elyValue||'',rawUrl=element.dataset.elyUnpinUrl||pins?.dataset.elyUnpinUrl||'';element.closest('[data-ely-pin]')?.remove();const count=pins.querySelectorAll('[data-ely-pin]').length;pins.querySelector('[data-ely-pin-count]').textContent=String(count);pins.querySelector('[data-ely-pins-empty]').hidden=count>0;if(rawUrl){const win=root.ownerDocument.defaultView,hasParam=/\{(?:id|value)\}/.test(rawUrl),resolved=rawUrl.replace(/\{(?:id|value)\}/g,encodeURIComponent(val)),method=(element.dataset.elyUnpinMethod||pins?.dataset.elyUnpinMethod||(hasParam?'DELETE':'POST')).toUpperCase();try{const url=new URL(resolved,win.location.href);if(url.origin===win.location.origin){if(win.htmx?.ajax)win.htmx.ajax(method,url.toString(),{swap:'none',values:{id:val,value:val}});else if(typeof win.fetch==='function'){const body=method==='DELETE'?undefined:new URLSearchParams({id:val,value:val});win.fetch(url.toString(),{method,body}).catch(()=>{});}}}catch{}}changed(root,'pinned',val,{removed:true});return;}
    if(element.matches('[data-ely-channel]')){root.querySelectorAll('[data-ely-channel]').forEach(row=>row.setAttribute('aria-selected',String(row===element)));element.querySelector('[data-ely-unread]')?.remove();changed(root,'selection',element.value);emit(root,'select',detail(root,element));return;}
    if(element.dataset.elyDialogOpen||element.hasAttribute('data-ely-dialog-close'))return;
    if(element.matches('[data-ely-scroll-bottom]')){const log=root.querySelector('[data-ely-chat-log]');log?.lastElementChild?.scrollIntoView({block:'end'});emit(root,'scroll-bottom',{});return;}
    if(element.matches('[data-ely-agent-complete]')){const step=[...root.querySelectorAll('[data-agent-step]')].find(item=>!['complete','done'].includes(item.dataset.agentState));if(!step)return;step.dataset.agentState='complete';const output=step.querySelector('output');if(output)output.textContent='complete';emit(root,'complete-step',{stepId:step.dataset.agentStep});return;}
    if(element.matches('[data-ely-mail-star]')){const starred=element.getAttribute('aria-pressed')!=='true';element.setAttribute('aria-pressed',String(starred));changed(root,'starred',element.value,{checked:starred});emit(root,'star-mail',{value:element.value,starred});return;}
    if(element.matches('[data-ely-mail-open]')){selectMailRow(root,element,event);return;}
    if(element.matches('[data-ely-welcome-suggestion]')){const input=root.querySelector('textarea[name="message"]');if(!input||input.disabled)return;input.value=element.value;input.focus();changed(root,input.name,input.value,{type:'textarea',source:element.dataset.elyAction||'suggestion'});return;}
    if(element.matches('[data-ely-action="remove-quote"]')){const quote=element.closest('.ely-chat-quote');quote?.remove();changed(root,'quote',element.value,{removed:true});return;}
    if(element.matches('[data-ely-permission-choice]')){const status=root.querySelector('[data-ely-approval-status]');if(status)status.textContent=element.dataset.elyPermissionChoice||'';changed(root,'permission',element.dataset.elyPermissionChoice||'',{value:element.value});return;}
    if(element.matches('[data-ely-interrupt]')){const panel=element.closest('[data-agent-run-state]');if(panel){panel.dataset.agentRunState='waiting';root.dataset.agentRunState='waiting';const output=panel.querySelector('[data-ely-agent-run-status]');if(output)output.textContent='waiting';panel.querySelector('[data-ely-interrupt]')?.setAttribute('aria-hidden','true');panel.querySelector('[data-ely-continue-agent]')?.setAttribute('aria-hidden','false');}changed(root,'agent-run','waiting',{value:element.value});return;}
    if(element.matches('[data-ely-continue-agent]')){const panel=element.closest('[data-agent-run-state]');if(panel){panel.dataset.agentRunState='working';root.dataset.agentRunState='working';const output=panel.querySelector('[data-ely-agent-run-status]');if(output)output.textContent='working';panel.querySelector('[data-ely-interrupt]')?.setAttribute('aria-hidden','false');panel.querySelector('[data-ely-continue-agent]')?.setAttribute('aria-hidden','true');}changed(root,'agent-run','working',{value:element.value});return;}
    if(element.matches('[data-ely-answer-choice]')){const request=element.closest('[data-ely-human-input]');if(request){const ask=request.querySelector('[data-ely-human-ask]');if(ask){ask.hidden=true;const answer=document.createElement('output');answer.dataset.elyHumanAnswer='';answer.textContent=element.value;request.append(answer);}}changed(root,'human-answer',element.value,{source:'choice'});return;}
    if(element.matches('[data-ely-artifact-view]')){root.querySelectorAll('[data-ely-artifact-view]').forEach(tab=>tab.setAttribute('aria-pressed','false'));element.setAttribute('aria-pressed','true');const preview=root.querySelector('[data-ely-artifact-content]'),source=root.querySelector('[data-ely-artifact-source]'),showSource=element.dataset.elyArtifactView==='source';if(preview)preview.hidden=showSource;if(source)source.hidden=!showSource;changed(root,'artifact-view',element.dataset.elyArtifactView);return;}
    if(element.matches('[data-ely-checkpoint]')){const section=element.closest('.ely-agent-checkpoints'),old=section?.querySelector('output[aria-current="true"]');if(old){const row=old.closest('[data-ely-checkpoint-row]'),rewind=document.createElement('button');rewind.type='button';rewind.value=row?.dataset.checkpointValue||'';rewind.textContent='Rewind to here';rewind.dataset.elyCheckpoint='true';old.replaceWith(rewind);}const row=element.closest('[data-ely-checkpoint-row]'),current=document.createElement('output');current.setAttribute('aria-current','true');current.textContent='Here now';element.replaceWith(current);changed(root,'checkpoint',row?.dataset.checkpointValue||'');emit(root,'rewind',{value:row?.dataset.checkpointValue||''});return;}
    if(element.matches('[data-ely-change-decision]')){const card=element.closest('.ely-agent-file-change');if(card)card.dataset.changeState=element.dataset.elyChangeDecision;changed(root,'change-decision',element.value,{decision:element.dataset.elyChangeDecision});return;}
    if(element.matches('[data-ely-action="forget-memory"]')){const value=element.value;element.closest('[data-memory-id]')?.remove();const count=root.querySelectorAll('[data-memory-id]').length,output=root.querySelector('[data-ely-memory-count]');if(output)output.textContent=`${count} ${count===1?'memory':'memories'}`;changed(root,'memory',value,{removed:true});return;}
    if(element.matches('[data-ely-attachment-open]')){root.querySelector('[data-ely-attachment-input]')?.click();return;}
    if(element.matches('[data-ely-attachment-remove]')){const chip=element.closest('.ely-communication-attachment'),value=element.value;chip?.remove();changed(root,'attachment',value,{removed:true});emit(root,'remove-attachment',{value});return;}
    if(element.matches('[data-ely-template-category]')){const library=element.closest('[data-ely-template-library]'),category=element.value,query=library?.querySelector('[data-ely-template-filter]')?.value.toLowerCase()||'';library?.querySelectorAll('[data-ely-template-category]').forEach(item=>item.setAttribute('aria-pressed',String(item===element)));library?.querySelectorAll('[data-ely-template]').forEach(item=>item.hidden=!!(category&&item.dataset.category!==category)||!item.textContent.toLowerCase().includes(query));changed(root,'template-category',category);return;}
    if(element.matches('[data-ely-template-select]')){const library=element.closest('[data-ely-template-library]');library?.querySelectorAll('[data-ely-template-select][aria-selected="true"]').forEach(item=>item.setAttribute('aria-selected','false'));element.setAttribute('aria-selected','true');const title=library?.querySelector('[data-ely-template-title]'),content=library?.querySelector('[data-ely-template-content]'),use=library?.querySelector('[data-ely-template-use]');if(title)title.textContent=element.dataset.templateTitle||element.textContent.trim();if(content)content.textContent=element.dataset.templateContent||'';if(use)use.value=element.value;changed(root,'template',element.value,{content:element.dataset.templateContent||''});emit(root,'select-template',{value:element.value,content:element.dataset.templateContent||''});return;}
    if(element.matches('[data-ely-template-insert]')){const menu=element.closest('.ely-chat-template-menu'),select=menu?.querySelector('[data-ely-template-menu]'),option=select?.selectedOptions[0];element.value=select?.value||'';changed(root,'template',element.value,{content:option?.dataset.templateContent||''});emit(root,'insert-template',{value:element.value,content:option?.dataset.templateContent||''});return;}
    if(element.matches('[data-ely-select]')){const tree=element.closest('.ely-agent-tree');if(tree){tree.querySelectorAll('[data-ely-select][aria-current="true"]').forEach(item=>item.setAttribute('aria-current','false'));element.setAttribute('aria-current','true');}else{root.querySelectorAll('[data-ely-select][aria-selected="true"]').forEach(item=>item.setAttribute('aria-selected','false'));element.setAttribute('aria-selected','true');}changed(root,'selection',element.dataset.elyValue||element.textContent.trim(),detail(root,element));emit(root,'select',detail(root,element));return;}
    if(element.matches('[data-ely-react]')){const selected=element.getAttribute('aria-pressed')!=='true';element.setAttribute('aria-pressed',String(selected));const count=element.querySelector('span');if(count)count.textContent=String(Math.max(0,Number(count.textContent)||0)+(selected?1:-1));emit(root,'reaction',{...detail(root,element),reaction:element.dataset.reaction,selected});return;}
    if(element.dataset.elyToggle==='timer'&&root.dataset.elyComponent?.startsWith('project/'))return;
    if(element.dataset.elyToggle){const active=element.getAttribute('aria-pressed')!=='true';element.setAttribute('aria-pressed',String(active));element.textContent=element.dataset.elyToggle==='timer'?(active?'Pause':'Start'):(active?'Unmute':'Mute');if(element.dataset.elyToggle==='timer')status(root,active?'Timer runs locally until the host logs it.':'Timer paused locally.');changed(root,element.dataset.elyToggle,active,{checked:active,type:'button'});return;}
    if(element.matches('[data-ely-feedback-tag]')){const pressed=element.getAttribute('aria-pressed')!=='true';element.setAttribute('aria-pressed',String(pressed));const form=element.closest('form'),send=form?.querySelector('[data-ely-feedback-send]'),note=form?.querySelector('textarea[name="feedback"]'),reasons=[...form.querySelectorAll('[data-ely-feedback-tag][aria-pressed="true"]')].map(tag=>tag.value),field=form?.querySelector('[data-ely-feedback-reasons]');if(field)field.value=reasons.join(',');if(send)send.disabled=!reasons.length&&!note?.value.trim();changed(root,'feedback-reasons',reasons);return;}
    if(element.matches('[data-ely-thinking-toggle]')){const panel=element.closest('.ely-chat-thinking'),body=panel?.querySelector('.ely-chat-thinking-body'),open=element.getAttribute('aria-expanded')!=='true';if(body)body.hidden=!open;element.setAttribute('aria-expanded',String(open));changed(root,'thinking-open',open,{checked:open});return;}
    if(element.matches('[data-ely-composer-menu]')){const menu=element.dataset.elyComposerMenu,panel=root.querySelector(`[data-ely-composer-menu-panel="${CSS.escape(menu)}"]`),open=panel?.hidden;if(panel){root.querySelectorAll('[data-ely-composer-menu-panel]').forEach(item=>item.hidden=true);root.querySelectorAll('[data-ely-composer-menu]').forEach(item=>item.setAttribute('aria-expanded','false'));panel.hidden=!open;element.setAttribute('aria-expanded',String(open));}return;}
    if(element.matches('[data-ely-model-menu]')){const panel=element.closest('[data-ely-model-selector]')?.querySelector('[data-ely-model-panel]'),open=panel?.hidden;if(panel){panel.hidden=!open;element.setAttribute('aria-expanded',String(open));}return;}
    if(element.matches('[data-ely-model-choice]')){const selector=element.closest('[data-ely-model-selector]');selector?.querySelectorAll('[data-ely-model-choice]').forEach(item=>item.setAttribute('aria-pressed','false'));element.setAttribute('aria-pressed','true');const current=selector?.querySelector('[data-ely-model-current]'),note=selector?.querySelector('[data-ely-model-note]');if(current)current.textContent=element.querySelector('strong')?.textContent||element.value;if(note)note.textContent=element.dataset.modelNote||'';const panel=selector?.querySelector('[data-ely-model-panel]'),trigger=selector?.querySelector('[data-ely-model-menu]');if(panel)panel.hidden=true;trigger?.setAttribute('aria-expanded','false');trigger?.focus();changed(root,'model',element.value,{note:element.dataset.modelNote||''});emit(root,'select-model',{value:element.value,note:element.dataset.modelNote||''});return;}
    if(element.matches('[data-ely-model-mode]')){const selector=element.closest('[data-ely-model-selector]');selector?.querySelectorAll('[data-ely-model-mode]').forEach(item=>item.setAttribute('aria-pressed','false'));element.setAttribute('aria-pressed','true');changed(root,'mode',element.value);emit(root,'select-mode',{value:element.value});return;}
    if(element.matches('[data-ely-template-choice]')){const selector=element.closest('[data-ely-model-selector]');const note=selector?.querySelector('[data-ely-model-note]');if(note)note.textContent=element.dataset.templateContent||'';changed(root,'template',element.value,{content:element.dataset.templateContent||''});emit(root,'insert-template',{value:element.value,content:element.dataset.templateContent||''});return;}
    if(element.matches('[data-ely-sources]')){const panel=root.querySelector(`#${CSS.escape(element.dataset.elySources)}`);if(panel){const open=panel.hidden;if(open)root.querySelectorAll('[data-ely-sources][aria-expanded="true"]').forEach(other=>{const sibling=root.querySelector(`#${CSS.escape(other.dataset.elySources)}`);if(sibling)sibling.hidden=true;other.setAttribute('aria-expanded','false');});panel.hidden=!open;element.setAttribute('aria-expanded',String(open));if(open)emit(root,'open-source',{value:element.value});}return;}
    if(element.matches('[data-ely-command]')){const input=root.querySelector('textarea[name="message"]');if(input&&!input.disabled){input.value=`${element.dataset.elyCommand} ${input.value}`.trim();input.focus();changed(root,'message',input.value,{type:'textarea'});}root.querySelectorAll('[data-ely-composer-menu-panel]').forEach(item=>item.hidden=true);root.querySelectorAll('[data-ely-composer-menu]').forEach(item=>item.setAttribute('aria-expanded','false'));emit(root,'command',{command:element.dataset.elyCommand});return;}
    if(element.matches('[data-ely-context]')){element.remove();changed(root,'context',element.value||element.textContent.trim());return;}
    if(element.matches('[data-ely-kanban-move]')&&root.dataset.elyComponent?.startsWith('project/'))return;
    if(element.matches('[data-ely-kanban-move]')){const card=element.closest('[data-card-id]'),lane=card?.closest('[data-lane-id]'),cards=lane?[...lane.querySelectorAll(':scope > [data-card-id]')]:[];emit(root,'move-task',{taskId:card?.dataset.cardId||element.value,laneId:lane?.dataset.laneId||'',index:cards.indexOf(card)});return;}
    if(element.matches('[data-ely-browser-frame]')){root.querySelectorAll('[data-ely-browser-frame]').forEach(frame=>frame.setAttribute('aria-pressed','false'));element.setAttribute('aria-pressed','true');const screen=root.querySelector('[data-ely-browser-screen]'),caption=root.querySelector('[data-ely-browser-caption]');if(screen){screen.src=element.dataset.src||screen.src;screen.alt=element.dataset.alt||screen.alt;}if(caption)caption.textContent=element.dataset.caption||'';emit(root,'show-frame',{value:element.value,src:element.dataset.src||''});return;}
    if(element.matches('[data-ely-code-more]')){const expanded=element.getAttribute('aria-expanded')!=='true';root.querySelectorAll('[data-ely-code-extra]').forEach(line=>line.hidden=!expanded);element.setAttribute('aria-expanded',String(expanded));element.textContent=expanded?'Show less':'Show more';emit(root,'toggle-code-lines',{expanded});return;}
    if(element.matches('[data-ely-calendar-nav]'))return;
    if(element.matches('[data-ely-attachment]'))emit(root,'open-attachment',detail(root,element));
  };
  const onKeyDown=event=>{const prompt=event.target.closest('textarea[data-ely-prompt-editor]');if(prompt&&event.key==='Enter'&&!event.shiftKey&&!event.isComposing&&event.keyCode!==229){event.preventDefault();prompt.form?.requestSubmit();return;}if(event.isComposing||event.keyCode===229)return;if(event.key==='Escape'){const selector=event.target.closest('[data-ely-model-selector]');if(selector){const menu=selector.querySelector('[data-ely-model-menu]'),panel=selector.querySelector('[data-ely-model-panel]');if(panel&&!panel.hidden){event.preventDefault();panel.hidden=true;menu?.setAttribute('aria-expanded','false');menu?.focus();return;}const disclosure=event.target.closest('details[open]');if(disclosure){event.preventDefault();disclosure.open=false;disclosure.querySelector('summary')?.focus();return;}}const trigger=root.querySelector('[data-ely-sources][aria-expanded="true"]');if(!trigger)return;const panel=root.querySelector(`#${CSS.escape(trigger.dataset.elySources)}`);if(panel){panel.hidden=true;trigger.setAttribute('aria-expanded','false');trigger.focus();}return;}const calendarDay=event.target.closest('[data-ely-calendar-day]');if(calendarDay&&root.contains(calendarDay)){const days=[...root.querySelectorAll('[data-ely-calendar-day]')],index=days.indexOf(calendarDay);if(['ArrowLeft','ArrowRight','ArrowUp','ArrowDown'].includes(event.key)){event.preventDefault();days[index+({ArrowLeft:-1,ArrowRight:1,ArrowUp:-7,ArrowDown:7}[event.key])]?.focus();return;}if(['PageUp','PageDown'].includes(event.key)){event.preventDefault();const direction=event.key==='PageUp'?'previous':'next';changed(root,'calendar-navigation',direction);emit(root,'calendar-navigation',{direction,view:'month'});return;}}const roving=event.target.closest('[data-ely-roving-list] [data-ely-select]');if(roving&&['ArrowUp','ArrowDown'].includes(event.key)){const choices=[...(root.dataset.elyComponent?.startsWith('messaging/')?roving.closest('[data-ely-roving-list]'):root).querySelectorAll('[data-ely-select]:not(:disabled)')],next=choices[choices.indexOf(roving)+(event.key==='ArrowUp'?-1:1)];if(next){event.preventDefault();next.focus();next.click();}return;}if(root.dataset.elyComponent?.startsWith('project/')||!event.altKey||!['ArrowLeft','ArrowRight'].includes(event.key))return;const card=event.target.closest('[data-card-id]'),lane=card?.closest('[data-lane-id]');if(!card||!lane||!root.contains(card))return;const lanes=[...root.querySelectorAll('[data-lane-id]')],next=lanes[lanes.indexOf(lane)+(event.key==='ArrowLeft'?-1:1)];if(!next)return;event.preventDefault();emit(root,'move-task',{taskId:card.dataset.cardId,laneId:next.dataset.laneId,index:next.querySelectorAll(':scope > [data-card-id]').length});};
  const onDoubleClick=event=>{const agenda=event.target.closest('[data-calendar-agenda]');if(agenda&&!agenda.disabled&&root.contains(agenda)){emit(root,'open-event',{value:agenda.value});return;}const member=event.target.closest('[data-ely-member]');if(member&&!member.disabled&&root.contains(member)){emit(root,'message-member',{value:member.value});return;}const day=event.target.closest('[data-ely-calendar-day]');if(day&&!day.disabled&&root.contains(day)&&root.querySelector('[data-ely-calendar]')?.dataset.elyCalendar!=='mini')emit(root,'open-day',{value:day.value,date:day.value});};
  const onPointerDown=event=>{const slot=event.target.closest('[data-ely-calendar-time-slot]');if(!slot||!root.contains(slot))return;const calendarEvent=event.target.closest('[data-ely-calendar-event]');if(calendarEvent&&event.clientY<calendarEvent.getBoundingClientRect().bottom-8)return;calendarPointer={slot,calendarEvent,startY:event.clientY,time:calendarPointerTime(slot,event.clientY)};};
  const onPointerUp=event=>{
    if(!calendarPointer)return;const pending=calendarPointer;calendarPointer=undefined;const start=pending.slot,end=event.target.closest?.('[data-ely-calendar-time-slot]');if(!end||!root.contains(end)||Math.abs(event.clientY-pending.startY)<8)return;
    const from=pending.calendarEvent?.dataset.eventStart||`${start.dataset.elyDate}T${pending.time||start.dataset.elyTime}`,to=`${start.dataset.elyDate}T${calendarPointerTime(end,event.clientY)}`;
    if(pending.calendarEvent){if(to<=from)return;pending.calendarEvent.dataset.eventEnd=to;pending.calendarEvent.style.setProperty('--calendar-minutes',String((Date.parse(to+'Z')-Date.parse(from+'Z'))/60000));changed(root,'event-end',to,{value:pending.calendarEvent.value});emit(root,'resize-event',{value:pending.calendarEvent.value,start:from,end:to});}
    else{const values=[from,to].sort();if(values[0]===values[1])return;const output=document.createElement('output');output.dataset.calendarDraft='';output.textContent='New event · '+values[0].slice(11)+' – '+values[1].slice(11);root.querySelector('[data-calendar-draft]')?.remove();start.append(output);changed(root,'event-draft',values[0],{end:values[1]});emit(root,'create-event',{start:values[0],end:values[1]});}
  };
  const onCancel=event=>{const dialog=event.target;if(dialog.matches?.('dialog[id$="-approval"]')){const deny=dialog.querySelector('[data-ely-action="deny"]');emit(root,'deny',{value:deny?.value||''});}};
  const onInput=event=>{const input=event.target;if(!root.contains(input))return;if(input.matches('textarea[name="feedback"]')){const form=input.closest('form'),send=form?.querySelector('[data-ely-feedback-send]');if(send)send.disabled=!input.value.trim()&&!form.querySelector('[data-ely-feedback-tag][aria-pressed="true"]');changed(root,'feedback',input.value,{type:'textarea'});}if(input.matches('[data-ely-range]')){const output=input.parentElement.querySelector('[data-ely-value]');if(output)output.textContent=input.value;changed(root,input.name,input.value,{type:input.type});}if(input.matches('[data-ely-filter],[data-ely-tool-filter]')){const query=input.value.toLowerCase();root.querySelectorAll('.ely-communication-list li,.ely-communication-mail-list li,[data-conversation],.ely-communication-conversations li,.ely-chat-folders li,[data-ely-tool]').forEach(row=>row.hidden=!row.textContent.toLowerCase().includes(query));changed(root,input.matches('[data-ely-tool-filter]')?'tool-filter':'filter',input.value,{type:input.type});}if(input.matches('[data-ely-template-filter]')){const query=input.value.toLowerCase(),category=root.querySelector('[data-ely-template-category]')?.value||'';root.querySelectorAll('[data-ely-template]').forEach(item=>item.hidden=!item.textContent.toLowerCase().includes(query)||(category&&item.dataset.category!==category));changed(root,'template-filter',input.value,{type:'search'});}if(input.matches('[data-ely-signature]')){const preview=root.querySelector('[data-ely-preview]');if(preview)preview.textContent=input.value;changed(root,input.name,input.value,{type:'textarea'});}};
  const onChange=event=>{const input=event.target;if(!root.contains(input))return;if(input.matches('[data-ely-composer-model]')){changed(root,'model',input.value,{type:'select'});emit(root,'select-model',{value:input.value});}if(input.matches('[data-ely-model-tool]')){changed(root,'tool',input.value,{checked:input.checked});emit(root,'set-tool',{value:input.value,checked:input.checked});}if(input.matches('[data-ely-template-category]')){const query=root.querySelector('[data-ely-template-filter]')?.value.toLowerCase()||'';root.querySelectorAll('[data-ely-template]').forEach(item=>item.hidden=!!(input.value&&item.dataset.category!==input.value)||!item.textContent.toLowerCase().includes(query));changed(root,'template-category',input.value);}if(input.matches('[data-ely-attachment-input]')){const files=[...input.files].map(file=>({name:file.name,size:file.size,type:file.type}));if(files.length){changed(root,'attachments',files,{files});emit(root,'add-attachment',{files});}}if(input.matches('[data-ely-artifact-version]')){const option=input.selectedOptions[0];const article=root.querySelector('[data-ely-artifact-content]');if(article)article.textContent=option?.dataset.content??option?.textContent??'';const source=root.querySelector('[data-ely-artifact-source]');if(source)source.textContent=option?.dataset.source??option?.dataset.content??'';const copy=root.querySelector('[data-ely-action="copy-artifact"]'),download=root.querySelector('[data-ely-action="download-artifact"]');if(copy)copy.value=option?.dataset.source??option?.dataset.content??'';if(download)download.value=input.value;changed(root,'version',input.value,{label:option?.textContent||''});}if(input.matches('[data-ely-task-done]'))changed(root,'done',input.checked,{checked:input.checked,taskId:input.value});if(input.matches('[data-ely-change-select]')){changed(root,'change-selection',input.value,{checked:input.checked});emit(root,'select-change',{value:input.value,checked:input.checked});}if(input.matches('[data-ely-server-toggle]'))changed(root,'server-enabled',input.value,{checked:input.checked});if(input.matches('[data-ely-tool-access]')){changed(root,'tool-access',input.dataset.toolId||'',{access:input.value});emit(root,'set-tool-access',{toolId:input.dataset.toolId||'',access:input.value});}};
  const onSubmit=event=>{const form=event.target;if(!root.contains(form))return;if(form.closest('[data-ely-human-input]')){const answer=String(new FormData(form).get('answer')||'').trim();if(answer){const request=form.closest('[data-ely-human-input]'),ask=request?.querySelector('[data-ely-human-ask]');if(ask){ask.hidden=true;const output=document.createElement('output');output.dataset.elyHumanAnswer='';output.textContent=answer;request.append(output);}changed(root,'human-answer',answer,{source:'text'});}return;}};
  const onDragStart=event=>{if(root.dataset.elyComponent?.startsWith('project/'))return;const card=event.target.closest('[data-card-id]');if(!card||!root.contains(card))return;event.dataTransfer?.setData('text/plain',card.dataset.cardId);root.dataset.elyDragging=card.dataset.cardId;};
  const onDragOver=event=>{if(root.dataset.elyComponent?.startsWith('project/'))return;if(event.target.closest('[data-lane-id]'))event.preventDefault();};
  const onDrop=event=>{if(root.dataset.elyComponent?.startsWith('project/'))return;const lane=event.target.closest('[data-lane-id]');if(!lane||!root.contains(lane))return;event.preventDefault();const taskId=event.dataTransfer?.getData('text/plain')||root.dataset.elyDragging;if(taskId)emit(root,'move-task',{taskId,laneId:lane.dataset.laneId,index:lane.querySelectorAll(':scope > [data-card-id]').length});delete root.dataset.elyDragging;};
  const approvals=[...root.querySelectorAll('dialog[id$="-approval"]')];approvals.forEach(dialog=>dialog.addEventListener('cancel',onCancel));
  const onImageError=event=>{
    const img=event.target;
    if(!(img instanceof HTMLImageElement)||!root.contains(img))return;
    img.hidden=true;
    img.setAttribute('aria-hidden','true');
    const tile=img.closest('.ely-messaging-tile');
    if(tile&&!tile.querySelector('.ely-communication-avatar')){
      const avatar=document.createElement('span');
      avatar.className='ely-communication-avatar';
      const name=(img.alt||tile.querySelector('p')?.textContent||'').trim();
      avatar.dataset.avatarName=name;
      avatar.textContent=name.slice(0,2).toUpperCase()||'?';
      tile.insertBefore(avatar,tile.firstChild);
    }
    const pick=img.closest('[data-ely-media-pick]');
    if(pick&&!pick.textContent.trim()){
      pick.textContent=img.alt||pick.getAttribute('aria-label')||pick.value||'Media';
    }
  };
  const mountNativeMessaging=(root,lifecycle)=>{
    const opts={signal:lifecycle.signal},win=root.ownerDocument.defaultView,viewport=win.visualViewport;
    const sameOrigin=value=>{if(!value)return null;try{const url=new URL(value,win.location.href);return url.origin===win.location.origin?url:null;}catch{return null;}};
    const usableField=field=>field instanceof win.HTMLTextAreaElement||(field instanceof win.HTMLInputElement&&!['button','submit','reset','checkbox','radio','file','hidden','range','color'].includes(field.type));
    const composerField=(scope=root)=>scope.matches?.('textarea,input')&&usableField(scope)?scope:[...scope.querySelectorAll('[data-ely-prompt-editor],textarea,input')].find(usableField);
    const composerFor=scope=>{
      const targeting=scope?.closest?.('[data-ely-composer-target]')||root.querySelector('[data-ely-composer-target]'),targetID=targeting?.dataset.elyComposerTarget||'';
      if(targetID){const target=win.document.getElementById(targetID),composer=target?.matches?.('.ely-chat-composer')?target:target?.querySelector?.('.ely-chat-composer'),form=target?.matches?.('form')?target:composer?.matches?.('form')?composer:composer?.querySelector?.('form')||target?.querySelector?.('form[data-ely-submit]');return form||null;}
      const local=root.querySelector('.ely-chat-composer form');if(local)return local;
      const composers=[...win.document.querySelectorAll('.ely-chat-composer form')],transcripts=[...win.document.querySelectorAll('.ely-messaging-transcript,.ely-chat-message-list')];return composers.length===1&&transcripts.length===1?composers[0]:null;
    };
    const groupMessages=container=>{
      let previous='';
      for(const node of container.children){
        if(node.matches('.ely-communication-date,.ely-messaging-unread')){previous='';continue;}
        if(!node.matches('.ely-messaging-message,.ely-chat-message'))continue;
        const sender=node.dataset.senderId||node.dataset.senderName||node.querySelector('header strong')?.textContent||'';
        const grouped=!!sender&&sender===previous;
        node.classList.toggle('is-cont',grouped);
        node.classList.toggle('ely-chat-message--grouped',grouped&&node.classList.contains('ely-chat-message'));
        node.classList.toggle('ely-messaging-message--grouped',grouped&&node.classList.contains('ely-messaging-message'));
        previous=sender;
      }
    };
    const containers=()=>[...root.querySelectorAll('.ely-messaging-transcript,.ely-chat-message-list')];
    containers().forEach(groupMessages);
    const decorateMentionBody=body=>{
      if(body.dataset.elyMentionsDecorated==='true'||body.dataset.elyMentionsMutating==='true')return;
      body.dataset.elyMentionsMutating='true';
      const walker=root.ownerDocument.createTreeWalker(body,NodeFilter.SHOW_TEXT),texts=[];
      let current;while((current=walker.nextNode()))if(current.parentElement&&!current.parentElement.closest('button,a,.ely-mention-pill'))texts.push(current);
      for(const text of texts){
        const value=text.nodeValue||'',re=/(^|[\s(\[{"',:;])@([\p{L}\p{M}\p{N}_.-]{1,64})/gu;let last=0,match,fragment=null;
        while((match=re.exec(value))){
          const rawHandle=match[2],handle=rawHandle.replace(/[.-]+$/,'');if(!handle)continue;
          const trimLen=rawHandle.length-handle.length;
          if(!fragment)fragment=root.ownerDocument.createDocumentFragment();
          const before=value.slice(last,match.index)+match[1];if(before)fragment.append(root.ownerDocument.createTextNode(before));
          const pill=root.ownerDocument.createElement('button');pill.type='button';pill.className='ely-mention-pill';pill.dataset.elyMention=handle;pill.value=handle;pill.disabled=root.dataset.elyDisabled==='true';pill.setAttribute('aria-haspopup','dialog');pill.setAttribute('aria-expanded','false');pill.textContent=handle;fragment.append(pill);last=re.lastIndex-trimLen;
        }
        if(fragment){if(last<value.length)fragment.append(root.ownerDocument.createTextNode(value.slice(last)));text.replaceWith(fragment);}
      }
      body.dataset.elyMentionsDecorated='true';
      setTimeout(()=>delete body.dataset.elyMentionsMutating,0);
    };
    const decorateMessages=(scope=root)=>[...scope.querySelectorAll('[data-ely-message-body]')].forEach(decorateMentionBody);
    decorateMessages();
    const mentionField=list=>[...(list.closest('form')||root).querySelectorAll('[data-ely-prompt-editor],textarea,input')].find(usableField);
    let mentionListSequence=0;
    const ensureMentionIDs=list=>{
      list.id||=`${root.id||'ely'}-mentions-${++mentionListSequence}`;
      [...list.querySelectorAll('[data-ely-mention-option]')].forEach((option,index)=>{option.id||=`${list.id}-option-${index}`;});
    };
    const dismissMentionList=list=>{
      if(!list)return;list.hidden=true;const field=mentionField(list);if(field){field.setAttribute('aria-expanded','false');field.removeAttribute('aria-activedescendant');}
    };
    const activateMention=(list,option)=>{
      const options=[...list.querySelectorAll('[data-ely-mention-option]')];options.forEach(item=>item.setAttribute('aria-selected',String(item===option)));const field=mentionField(list);if(field){if(option)field.setAttribute('aria-activedescendant',option.id);else field.removeAttribute('aria-activedescendant');}
      if(option){const listBox=list.getBoundingClientRect(),optionBox=option.getBoundingClientRect();if(optionBox.top<listBox.top)list.scrollTop-=listBox.top-optionBox.top;else if(optionBox.bottom>listBox.bottom)list.scrollTop+=optionBox.bottom-listBox.bottom;}
    };
    const openMentionList=(list,query)=>{
      ensureMentionIDs(list);const q=query.toLocaleLowerCase(),visible=[];
      for(const option of list.querySelectorAll('[data-ely-mention-option]')){
        const match=!q||(option.dataset.elyMentionOption||'').toLocaleLowerCase().includes(q)||(option.textContent||'').toLocaleLowerCase().includes(q);
        option.hidden=!match;if(match&&!option.disabled)visible.push(option);
      }
      list.hidden=visible.length===0;const field=mentionField(list);if(field)field.setAttribute('aria-expanded',String(visible.length>0));activateMention(list,visible[0]);
    };
    const insertMention=(field,handle)=>{
      if(!field)return false;
      const pos=field.selectionStart??field.value.length,before=field.value.slice(0,pos),after=field.value.slice(pos),trigger=/(^|\s)@([^\s@]*)$/u;
      const prefix=trigger.test(before)?before.replace(trigger,(_match,space)=>`${space}@${handle} `):before+`@${handle} `;
      field.value=prefix+after;field.focus();field.setSelectionRange(prefix.length,prefix.length);
      dismissMentionList(field.closest('form')?.querySelector('[data-ely-mention-list]'));
      changed(root,field.name||'message',field.value,{type:field.tagName.toLowerCase(),mention:handle});return true;
    };
    const mentionEntries=[];
    const mentionPayload=value=>Array.isArray(value)?value:Array.isArray(value?.participants)?value.participants:Array.isArray(value?.mentions)?value.mentions:Array.isArray(value?.items)?value.items:null;
    const renderMentions=(list,participants)=>{
      const fragment=root.ownerDocument.createDocumentFragment();
      for(const participant of participants){
        if(!participant||typeof participant!=='object')continue;
        const handle=String(participant.handle??participant.Handle??participant.value??participant.Value??participant.label??participant.Label??'').trim();if(!handle)continue;
        const button=root.ownerDocument.createElement('button'),avatar=root.ownerDocument.createElement('span'),label=root.ownerDocument.createElement('strong'),role=root.ownerDocument.createElement('small');
        button.id=`${list.id}-option-${fragment.childNodes.length}`;button.type='button';button.setAttribute('role','option');button.className='ely-mention-option';button.dataset.elyMentionOption=handle;button.value=handle;button.setAttribute('aria-selected','false');button.disabled=root.dataset.elyDisabled==='true'||participant.disabled===true||participant.Disabled===true;
        avatar.className='ely-communication-avatar';avatar.setAttribute('aria-hidden','true');avatar.textContent=String(participant.avatar??participant.Avatar??handle.slice(0,1));label.textContent=String(participant.label??participant.Label??participant.name??participant.Name??handle);role.textContent=String(participant.role??participant.Role??'');
        button.append(avatar,label);if(role.textContent)button.append(role);fragment.append(button);
      }
      list.replaceChildren(fragment);dismissMentionList(list);
    };
    const refreshMention=async entry=>{
      entry.controller?.abort();entry.controller=null;
      const raw=entry.owner.dataset.elyMentionSrc||'';
      if(!raw)return;
      const url=sameOrigin(raw);if(!url)return;
      const controller=new AbortController(),revision=entry.revision+1;entry.controller=controller;entry.revision=revision;
      try{const response=await fetch(url,{headers:{Accept:'application/json'},signal:controller.signal});if(!response.ok)return;const participants=mentionPayload(await response.json());if(participants&&entry.revision===revision)renderMentions(entry.list,participants);}catch(error){if(error.name!=='AbortError')return;}finally{if(entry.controller===controller)entry.controller=null;}
    };
    for(const list of root.querySelectorAll('[data-ely-mention-list]')){ensureMentionIDs(list);const owner=list.closest('[data-ely-mention-src]')||list.closest('[data-ely-prompt-editor]')||root;mentionEntries.push({owner,list,controller:null,revision:0});}
    mentionEntries.forEach(entry=>refreshMention(entry));
    let profileTrigger=null,profileComposer=null,profileRevision=0,profileController=null;
    const positionProfile=()=>{
      const pop=root.querySelector('[data-ely-profile-popover]'),trigger=profileTrigger;if(!pop||pop.hidden||!trigger?.isConnected)return;
      const margin=8,anchor=trigger.getBoundingClientRect(),viewLeft=(viewport?.offsetLeft||0)+margin,viewTop=(viewport?.offsetTop||0)+margin,viewRight=(viewport?.offsetLeft||0)+(viewport?.width||win.innerWidth)-margin,viewBottom=(viewport?.offsetTop||0)+(viewport?.height||win.innerHeight)-margin;
      pop.style.boxSizing='border-box';pop.style.minWidth='0';pop.style.maxWidth=`${Math.max(0,viewRight-viewLeft)}px`;pop.style.left='0px';pop.style.top='0px';pop.style.maxHeight=`${Math.max(0,viewBottom-viewTop)}px`;const box=pop.getBoundingClientRect();
      let top=anchor.bottom+8;if(top+box.height>viewBottom)top=anchor.top-box.height-8;top=Math.max(viewTop,Math.min(top,viewBottom-box.height));
      const left=Math.max(viewLeft,Math.min(anchor.left,viewRight-box.width));
      pop.style.left=`${left}px`;pop.style.top=`${top}px`;
    };
    const closeProfile=(restore=false)=>{const pop=root.querySelector('[data-ely-profile-popover]');if(!pop)return;pop.hidden=true;profileTrigger?.setAttribute('aria-expanded','false');profileController?.abort();profileController=null;profileRevision++;if(restore&&profileTrigger?.isConnected)profileTrigger.focus();profileTrigger=null;profileComposer=null;};
    const openProfile=pill=>{
      const pop=root.querySelector('[data-ely-profile-popover]');if(!pop)return;const handle=pill.dataset.elyMention||pill.value;profileTrigger?.setAttribute('aria-expanded','false');profileTrigger=pill;profileComposer=composerFor(pill);profileRevision++;profileController?.abort();profileController=null;
      for(const selector of ['[data-ely-popover-name]','[data-ely-profile-role]','[data-ely-profile-account]','[data-ely-profile-joined]','[data-ely-profile-state]']){const element=pop.querySelector(selector);if(element)element.textContent=selector==='[data-ely-popover-name]'?handle:'';}
      const mention=pop.querySelector('[data-ely-profile-mention]');if(mention){mention.value=handle;mention.dataset.handle=handle;}
      pop.hidden=false;pill.setAttribute('aria-controls',pop.id);pill.setAttribute('aria-expanded','true');positionProfile();win.requestAnimationFrame(positionProfile);
      pop.querySelector('[data-ely-popover-close]')?.focus();
      const url=sameOrigin(root.dataset.elyProfileUrl||root.querySelector('[data-ely-profile-url]')?.dataset.elyProfileUrl);if(!url)return;
      url.searchParams.set('handle',handle);const controller=new AbortController(),revision=profileRevision;profileController=controller;
      fetch(url,{headers:{Accept:'application/json'},signal:controller.signal}).then(response=>{if(!response.ok)throw new Error('Profile request failed');return response.json();}).then(profile=>{
        if(!profile||revision!==profileRevision||pop.hidden)return;
        const fields={'[data-ely-popover-name]':profile.handle??profile.Handle??handle,'[data-ely-profile-role]':profile.role??profile.Role??'','[data-ely-profile-account]':profile.accountType??profile.account_type??profile.AccountType??'','[data-ely-profile-joined]':profile.joined??profile.joinedAt??profile.joined_at??profile.Joined??''};
        for(const [selector,value] of Object.entries(fields)){const element=pop.querySelector(selector);if(element)element.textContent=String(value||'');}
        positionProfile();
        const mention=pop.querySelector('[data-ely-profile-mention]');if(mention)mention.dataset.handle=String(profile.handle??profile.Handle??handle);
      }).catch(error=>{if(error.name!=='AbortError'&&revision===profileRevision)pop.querySelector('[data-ely-profile-state]')?.replaceChildren(root.ownerDocument.createTextNode('Profile unavailable.'));}).finally(()=>{if(profileController===controller)profileController=null;});
    };
    let stickToBottom=true;
    const messageLog=()=>root.querySelector('.ely-messaging-transcript,.ely-chat-message-list');
    const nearBottom=()=>{const log=messageLog();return !log||log.scrollHeight-log.scrollTop-log.clientHeight<=32;};
    let lastScrollTop=messageLog()?.scrollTop||0,lastScrollHeight=messageLog()?.scrollHeight||0;
    stickToBottom=nearBottom();
    const followBottom=force=>{if(!force&&!stickToBottom)return;const log=messageLog();if(log){log.scrollTop=log.scrollHeight;if(force)stickToBottom=true;}};
    const settle=(force=false)=>{const run=win.requestAnimationFrame||(callback=>setTimeout(callback,0));run(()=>run(()=>followBottom(force)));};
    const onMessageScroll=()=>{const log=messageLog();if(!log)return;const moved=log.scrollTop!==lastScrollTop,grew=log.scrollHeight>lastScrollHeight;if(!(grew&&!moved))stickToBottom=nearBottom();lastScrollTop=log.scrollTop;lastScrollHeight=log.scrollHeight;};
    root.addEventListener('scroll',event=>{if(event.target===messageLog())onMessageScroll();positionProfile();},{...opts,capture:true});
    root.addEventListener('load',event=>{if(stickToBottom&&event.target instanceof win.HTMLImageElement&&root.contains(event.target))settle();},{...opts,capture:true});
    const resizeObserver=typeof win.ResizeObserver==='function'?new win.ResizeObserver(()=>{if(stickToBottom)settle();}):null;
    const observeContainers=()=>containers().forEach(container=>resizeObserver?.observe(container));containers().forEach(container=>resizeObserver?.observe(container));
    const observer=new win.MutationObserver(records=>{
      const shouldFollow=stickToBottom;
      let transcriptChanged=false;
      for(const record of records){
        const inTranscript=record.target instanceof win.Element?!!record.target.closest('.ely-messaging-transcript,.ely-chat-message-list'):!!record.target.parentElement?.closest('.ely-messaging-transcript,.ely-chat-message-list');
        if(record.type==='characterData'){
          const body=record.target.parentElement?.closest('[data-ely-message-body]');
          if(body){delete body.dataset.elyMentionsDecorated;decorateMentionBody(body);}
          if(inTranscript)transcriptChanged=true;
          continue;
        }
        const body=record.target.closest?.('[data-ely-message-body]');
        if(body){
          if(body.dataset.elyMentionsMutating!=='true'){delete body.dataset.elyMentionsDecorated;decorateMentionBody(body);if(inTranscript)transcriptChanged=true;}
          continue;
        }
        let addedInScope=false;
        for(const node of record.addedNodes){
          if(!(node instanceof win.Element))continue;
          if(node.matches('[data-ely-message-body]')){delete node.dataset.elyMentionsDecorated;decorateMentionBody(node);addedInScope=true;}
          else if(node.matches('.ely-messaging-message,.ely-chat-message,.ely-messaging-transcript,.ely-chat-message-list')||node.querySelector('.ely-messaging-message,.ely-chat-message,[data-ely-message-body]')){decorateMessages(node);addedInScope=true;}
        }
        if(inTranscript&&(addedInScope||record.removedNodes.length>0))transcriptChanged=true;
      }
      if(!transcriptChanged)return;
      containers().forEach(groupMessages);
      observeContainers();if(shouldFollow)settle(true);
    });
    observer.observe(root,{childList:true,subtree:true,characterData:true});
    let typingActive=false,typingDebounce=0,typingExpiry=0,typingQueue=Promise.resolve();
    const typingURL=field=>sameOrigin(field.closest('[data-ely-typing-url]')?.dataset.elyTypingUrl||root.dataset.elyTypingUrl);
    const sendTyping=(url,active)=>{
      const request=()=>{const signal=typeof win.AbortSignal?.timeout==='function'?win.AbortSignal.timeout(5000):undefined;return fetch(url,{method:'POST',credentials:'same-origin',keepalive:true,headers:{'Content-Type':'application/json',Accept:'application/json'},body:JSON.stringify({typing:active}),signal}).catch(()=>{});};
      typingQueue=typingQueue.then(request,request);return typingQueue;
    };
    let typingField=null;
    const stopTyping=()=>{clearTimeout(typingDebounce);clearTimeout(typingExpiry);typingDebounce=typingExpiry=0;if(!typingActive)return;typingActive=false;const field=typingField?.isConnected?typingField:composerField(),url=field&&typingURL(field);if(url)sendTyping(url,false);};
    const touchTyping=field=>{
      const url=typingURL(field);if(!url)return;typingField=field;clearTimeout(typingDebounce);clearTimeout(typingExpiry);
      if(!typingActive)typingDebounce=setTimeout(()=>{if(!url)return;typingActive=true;sendTyping(url,true);typingExpiry=setTimeout(stopTyping,Math.max(100,Number(field.closest('[data-ely-typing-url]')?.dataset.elyTypingExpiry||root.dataset.elyTypingExpiry||3000)));},Math.max(0,Number(field.closest('[data-ely-typing-url]')?.dataset.elyTypingDelay||root.dataset.elyTypingDelay||250)));
      else typingExpiry=setTimeout(stopTyping,Math.max(100,Number(field.closest('[data-ely-typing-url]')?.dataset.elyTypingExpiry||root.dataset.elyTypingExpiry||3000)));
    };
    let swipe=null;
    const messageFor=element=>element.closest('.ely-messaging-message,.ely-chat-message')||[...root.querySelectorAll('[data-message-id]')].find(row=>row.dataset.messageId===element.dataset.elyReplyOpen);
    const authorFor=row=>{
      if(row.dataset.senderName)return row.dataset.senderName;const own=row.querySelector('header strong')?.textContent;if(own)return own;
      for(let previous=row.previousElementSibling;previous;previous=previous.previousElementSibling){if(!previous.matches('.ely-messaging-message,.ely-chat-message'))continue;if(!previous.classList.contains('is-cont')){const name=previous.dataset.senderName||previous.querySelector('header strong')?.textContent;if(name)return name;}}
      return row.dataset.senderId||'';
    };
    const applyReply=(row,source)=>{
      if(!row)return;const messageId=row.dataset.messageId||'',author=authorFor(row),content=row.querySelector('[data-ely-message-body],p')?.textContent||'',composer=composerFor(row);
      emit(root,source==='swipe'?'reply-swipe':'reply',{value:messageId,messageId,author,content,source});
      if(!composer)return;const quote=composer.querySelector('[data-ely-reply-quote]');if(quote){const qa=quote.querySelector('[data-ely-quote-author]'),qt=quote.querySelector('[data-ely-quote-text]'),ri=quote.querySelector('[data-ely-reply-to]');if(qa)qa.textContent=author;if(qt)qt.textContent=content;if(ri)ri.value=messageId;quote.hidden=false;composer.dataset.hasQuote='true';}composerField(composer)?.focus();
    };
    let deleteSequence=0,pendingDelete=null;
    const setIdle=state=>{if(!state||pendingDelete?.requestId!==state.requestId)return;pendingDelete=null;delete state.dialog.dataset.elyDeletePending;state.dialog.querySelectorAll('button[aria-disabled="true"]').forEach(button=>button.removeAttribute('aria-disabled'));};
    const closeDialog=dialog=>{if(!dialog||pendingDelete?.dialog===dialog)return;delete dialog.dataset.elyDeletePending;dialog.querySelectorAll('button[aria-disabled="true"]').forEach(button=>button.removeAttribute('aria-disabled'));if(typeof dialog.close==='function'){try{dialog.close();return;}catch{/* Fall back to the open attribute below. */}}dialog.removeAttribute('open');};
    const deleteTemplate=(dialog,scope)=>{const button=dialog?.querySelector(`[data-ely-delete-choice="${CSS.escape(scope)}"]`);return button?.dataset.elyDeleteUrl||'';};
    const prepareDelete=(dialog,messageId)=>{for(const scope of ['me','everyone']){const button=dialog.querySelector(`[data-ely-delete-choice="${CSS.escape(scope)}"]`),source=deleteTemplate(dialog,scope);if(!button||!source)continue;const template=source.replace(/%7Bid%7D/gi,'{id}'),resolved=sameOrigin(template.split('{id}').join(encodeURIComponent(messageId)));if(!resolved){delete button.dataset.elyDeleteResolved;continue;}button.dataset.elyDeleteResolved=resolved.href;}};
    const requestState=event=>{const ctx=event.detail?.ctx,source=ctx?.sourceElement||event.detail?.elt;if(ctx&&!ctx.elyDeleteRequest&&pendingDelete?.button===source)ctx.elyDeleteRequest=pendingDelete.requestId;return ctx?.elyDeleteRequest===pendingDelete?.requestId?pendingDelete:null;};
    const failDelete=(state,text)=>{if(!state)return;setIdle(state);const status=state.dialog.querySelector('[data-ely-delete-status]');if(status)status.textContent=text||'Delete request failed.';};
    const settleDelete=event=>{
      const state=requestState(event);if(!state)return;const ctx=event.detail?.ctx,status=Number(ctx?.response?.status??ctx?.status);
      if(event.type.endsWith('send:error')){failDelete(state,'Delete request failed.');return;}
      if(event.type.endsWith('after:request')){
        if(status>=400){event.preventDefault();failDelete(state,ctx?.text||`Delete failed (${status}).`);return;}
        const output=state.dialog.querySelector('[data-ely-delete-status]');if(output)output.textContent='';
        if(status===204){state.target.remove();setIdle(state);closeDialog(state.dialog);return;}
      }
      if(event.type.endsWith('finally:request'))queueMicrotask(()=>{if(pendingDelete?.requestId!==state.requestId)return;if(!Number.isFinite(status)||status>=400)return;setIdle(state);closeDialog(state.dialog);});
    };
    for(const name of ['htmx:before:request','htmx:after:request','htmx:finally:request','htmx:send:error'])win.document.addEventListener(name,settleDelete,opts);
    for(const dialog of root.querySelectorAll('[data-ely-delete-dialog]'))dialog.addEventListener('cancel',event=>{if(pendingDelete?.dialog===dialog)event.preventDefault();},opts);
    const deleteChoiceClick=event=>{
      const button=event.target.closest('[data-ely-delete-choice]');if(!button||button.disabled||!root.contains(button)||root.dataset.elyDisabled==='true')return;event.preventDefault();event.stopImmediatePropagation();const dialog=button.closest('[data-ely-delete-dialog]');if(dialog?.dataset.elyDeletePending==='true')return;
      const messageId=dialog?.dataset.targetMessageId||'',scope=button.dataset.elyDeleteChoice||'me',url=button.dataset.elyDeleteResolved,swap=button.dataset.elyDeleteSwap||'outerHTML',owner=dialog?.closest('.ely-messaging-transcript,.ely-chat-message-list'),target=owner?.querySelector(`[data-message-id="${CSS.escape(messageId)}"]`)||root.querySelector(`[data-message-id="${CSS.escape(messageId)}"]`);
      emit(root,'delete-message',{value:messageId,messageId,scope});changed(root,'delete-message',messageId,{scope});
      if(url&&typeof win.htmx?.ajax==='function'){
        if(!target){closeDialog(dialog);return;}
        const requestId=String(++deleteSequence),request={requestId,dialog,button,target,messageId};button.dataset.elyDeleteRequest=requestId;pendingDelete=request;
        dialog.dataset.elyDeletePending='true';dialog.querySelectorAll('button').forEach(item=>item.setAttribute('aria-disabled','true'));const status=dialog.querySelector('[data-ely-delete-status]');if(status)status.textContent='';
        Promise.resolve(win.htmx.ajax('DELETE',url,{target,swap,source:button,values:{message_id:messageId}})).catch(()=>failDelete(request,'Delete request failed.'));
        return;
      }
      closeDialog(dialog);
    };
    root.addEventListener('click',deleteChoiceClick,{...opts,capture:true});
    const queueMentions=event=>{const participants=mentionPayload(event.detail);for(const entry of mentionEntries){entry.controller?.abort();entry.controller=null;entry.revision++;if(participants)renderMentions(entry.list,participants);else refreshMention(entry);}};
    root.addEventListener('ely:mentions',queueMentions,opts);root.addEventListener('ely:mention-refresh',queueMentions,opts);
    root.addEventListener('submit',event=>{if(event.target?.closest?.('[data-ely-prompt-editor],.ely-chat-composer'))stopTyping();},opts);
    root.addEventListener('input',event=>{
      if(root.dataset.elyDisabled==='true')return;const field=event.target;
      if(usableField(field)&&(field.matches('[data-ely-prompt-editor]')||field.closest('[data-ely-prompt-editor],.ely-chat-composer'))){
        touchTyping(field);const list=field.closest('form')?.querySelector('[data-ely-mention-list]');if(list){const pos=field.selectionStart??field.value.length,match=field.value.slice(0,pos).match(/(?:^|\s)@([^\s@]*)$/u);if(match)openMentionList(list,match[1]);else dismissMentionList(list);}
      }
    },opts);
    root.addEventListener('keydown',event=>{
      if(root.dataset.elyDisabled==='true')return;const field=event.target;
      if(event.isComposing||event.keyCode===229)return;
      const popover=root.querySelector('[data-ely-profile-popover]');if(event.key==='Escape'&&popover&&!popover.hidden){event.preventDefault();event.stopImmediatePropagation();closeProfile(true);return;}
      if(!usableField(field)||!(field.matches('[data-ely-prompt-editor]')||field.closest('[data-ely-prompt-editor],.ely-chat-composer')))return;
      const list=field.closest('form')?.querySelector('[data-ely-mention-list]');if(!list||list.hidden)return;const visible=[...list.querySelectorAll('[data-ely-mention-option]:not([hidden]):not(:disabled)')];if(!visible.length)return;const index=visible.findIndex(option=>option.getAttribute('aria-selected')==='true');
      if(event.key==='ArrowDown'||event.key==='ArrowUp'){event.preventDefault();event.stopImmediatePropagation();const next=visible[(index+(event.key==='ArrowDown'?1:-1)+visible.length)%visible.length];activateMention(list,next);}
      else if(event.key==='Enter'){const picked=visible[Math.max(0,index)];if(picked){event.preventDefault();event.stopImmediatePropagation();insertMention(field,picked.dataset.elyMentionOption||picked.value);}}
      else if(event.key==='Tab'){dismissMentionList(list);}
      else if(event.key==='Escape'){event.preventDefault();event.stopImmediatePropagation();dismissMentionList(list);}
    },opts);
    root.addEventListener('click',event=>{
      if(root.dataset.elyDisabled==='true')return;
      const option=event.target.closest('[data-ely-mention-option]');if(option&&!option.disabled&&root.contains(option)){insertMention(composerField(option.closest('form')||root),option.dataset.elyMentionOption||option.value);return;}
      const pill=event.target.closest('[data-ely-mention]');if(pill&&!pill.disabled&&root.contains(pill)){const handle=pill.dataset.elyMention||pill.value;emit(root,'mention-click',{value:handle,mention:handle,messageId:pill.closest('[data-message-id]')?.dataset.messageId||''});openProfile(pill);return;}
      const profileMention=event.target.closest('[data-ely-profile-mention]');if(profileMention){const handle=profileMention.dataset.handle||profileMention.value||root.querySelector('[data-ely-popover-name]')?.textContent||'',field=composerField(profileComposer||composerFor()||root);if(insertMention(field,handle)){closeProfile(false);field.focus();emit(root,'mention',{value:handle,mention:handle});}return;}
      if(event.target.closest('[data-ely-popover-close]')){closeProfile(true);return;}
      const reply=event.target.closest('[data-ely-reply-open]');if(reply&&!reply.disabled&&root.contains(reply)){applyReply(messageFor(reply),'button');return;}
      const deleteOpen=event.target.closest('[data-ely-delete-open]');if(deleteOpen&&!deleteOpen.disabled&&root.contains(deleteOpen)){const dialog=deleteOpen.closest('.ely-messaging-transcript')?.querySelector('[data-ely-delete-dialog]')||root.querySelector('[data-ely-delete-dialog]');if(dialog){const messageId=deleteOpen.dataset.elyDeleteOpen||deleteOpen.value||'',status=dialog.querySelector('[data-ely-delete-status]');if(status)status.textContent='';dialog.dataset.targetMessageId=messageId;prepareDelete(dialog,messageId);if(typeof dialog.showModal==='function'){try{dialog.showModal();}catch{dialog.setAttribute('open','');}}else dialog.setAttribute('open','');}return;}
      if(event.target.closest('[data-ely-delete-cancel]')){const dialog=event.target.closest('[data-ely-delete-dialog]');if(!dialog?.dataset.elyDeletePending)closeDialog(dialog);return;}
      if(event.target.closest('[data-ely-quote-clear]')){const form=event.target.closest('form'),quote=form?.querySelector('[data-ely-reply-quote]');if(quote)quote.hidden=true;const replyInput=form?.querySelector('[data-ely-reply-to]');if(replyInput)replyInput.value='';if(form)delete form.dataset.hasQuote;changed(root,'quote','',{removed:true});return;}
    },opts);
    root.addEventListener('pointerdown',event=>{if(root.dataset.elyDisabled==='true'||event.button!==0||event.target.closest('button,a,input,textarea,select'))return;const row=event.target.closest('.ely-messaging-message,.ely-chat-message');if(!row||!root.contains(row))return;swipe={row,pointerId:event.pointerId,startX:event.clientX,startY:event.clientY,locked:false,shift:0};try{row.setPointerCapture(event.pointerId);}catch{}},opts);
    root.addEventListener('pointermove',event=>{if(!swipe||event.pointerId!==swipe.pointerId)return;const dx=event.clientX-swipe.startX,dy=event.clientY-swipe.startY;if(!swipe.locked&&Math.abs(dy)>10&&Math.abs(dy)>Math.abs(dx)){const {row}=swipe;swipe=null;row.style.transform='';delete row.dataset.swipeReady;return;}if(dx>8){swipe.locked=true;swipe.shift=Math.min(72,dx);swipe.row.style.transform=`translateX(${swipe.shift}px)`;swipe.row.dataset.swipeReady=String(swipe.shift>=48);}},opts);
    const finishSwipe=(commit,pointerId)=>{if(!swipe||(pointerId!==undefined&&pointerId!==swipe.pointerId))return;const {row,shift}=swipe;swipe=null;row.style.transform='';delete row.dataset.swipeReady;if(row.hasPointerCapture?.(pointerId))row.releasePointerCapture(pointerId);if(commit&&shift>=48)applyReply(row,'swipe');};
    root.addEventListener('pointerup',event=>finishSwipe(true,event.pointerId),opts);root.addEventListener('pointercancel',event=>finishSwipe(false,event.pointerId),opts);root.addEventListener('lostpointercapture',event=>finishSwipe(false,event.pointerId),opts);
    const updateKeyboardOffset=()=>{if(viewport)root.style.setProperty('--ely-keyboard-offset',`${Math.max(0,win.innerHeight-viewport.height-(viewport.offsetTop||0))}px`);positionProfile();};
    updateKeyboardOffset();win.addEventListener('resize',positionProfile,opts);win.addEventListener('scroll',positionProfile,{...opts,passive:true});viewport?.addEventListener('resize',updateKeyboardOffset,opts);viewport?.addEventListener('scroll',updateKeyboardOffset,opts);
    const streamCleanups=[];
    const scopeAuthor=(node,viewerId)=>{
      if(!viewerId||!(node instanceof win.Element))return;
      const messages=node.matches('.ely-messaging-message,.ely-chat-message')?[node]:[...node.querySelectorAll('.ely-messaging-message,.ely-chat-message')];
      for(const msg of messages){
        if((msg.dataset.senderId||'')===viewerId)msg.classList.add('is-self');
        else{msg.classList.remove('is-self');msg.querySelectorAll('[data-ely-delete-open]').forEach(btn=>btn.remove());}
      }
    };
    const knownMentionSender=(sender)=>{
      if(!sender)return true;
      for(const entry of mentionEntries){
        const options=[...entry.list.querySelectorAll('[data-ely-mention-option]')];
        if(options.some(opt=>(opt.dataset.elyMentionOption||opt.value||'')===sender))return true;
      }
      return mentionEntries.length===0;
    };
    const resolveTypingTarget=(owner)=>{
      const raw=owner.dataset.elyTypingTarget||root.dataset.elyTypingTarget||'';
      if(!raw)return root.querySelector('[data-ely-typing-indicator]');
      if(raw.startsWith('#'))return root.ownerDocument.getElementById(raw.slice(1));
      try{return root.querySelector(raw)||root.ownerDocument.getElementById(raw)||root.ownerDocument.querySelector(raw);}catch{return root.ownerDocument.getElementById(raw);}
    };
    const streamOwners=[...(root.hasAttribute('data-ely-stream-url')?[root]:[]),...root.querySelectorAll('[data-ely-stream-url]')];
    for(const owner of streamOwners){
      const url=sameOrigin(owner.dataset.elyStreamUrl||'');if(!url||typeof win.EventSource!=='function')continue;
      const transcript=owner.matches('.ely-messaging-transcript,.ely-chat-message-list')?owner:owner.querySelector('.ely-messaging-transcript,.ely-chat-message-list')||owner;
      const viewerId=owner.dataset.elyViewerId||root.dataset.elyViewerId||'';
      const eventName=owner.dataset.elyStreamEvent||'chat_event';
      const typingEvent=owner.dataset.elyTypingEvent||'typing';
      const typingMs=Math.max(200,Number(owner.dataset.elyTypingTimeout||root.dataset.elyTypingTimeout)||3000);
      let typingTimer=null;
      const source=new win.EventSource(url.toString());
      const onChatEvent=event=>{
        const tpl=root.ownerDocument.createElement('template');
        tpl.innerHTML=String(event.data||'');
        const nodes=[...tpl.content.children];
        let appended=false;
        for(const node of nodes){
          const oob=node.getAttribute('hx-swap-oob')||'';
          if(oob){
            const [style,targetSel='']=oob.split(':',2);
            const target=targetSel?(targetSel.startsWith('#')?root.ownerDocument.getElementById(targetSel.slice(1)):transcript.querySelector(targetSel)):(node.id?root.ownerDocument.getElementById(node.id):null);
            if(style==='delete'){target?.remove();continue;}
            if(target){scopeAuthor(node,viewerId);target.replaceWith(node);decorateMessages(node);win.htmx?.process?.(node);continue;}
          }
          if(node.id&&transcript.querySelector(`#${win.CSS?.escape?win.CSS.escape(node.id):node.id}`))continue;
          scopeAuthor(node,viewerId);
          transcript.append(node);
          decorateMessages(node);
          win.htmx?.process?.(node);
          appended=true;
          const msg=node.matches('.ely-messaging-message,.ely-chat-message')?node:node.querySelector('.ely-messaging-message,.ely-chat-message');
          const sender=msg?.dataset?.senderId||msg?.dataset?.senderName||'';
          if(sender&&!knownMentionSender(sender))root.dispatchEvent(new win.CustomEvent('ely:mention-refresh',{bubbles:true,detail:{senderId:sender}}));
        }
        if(appended||nodes.length)groupMessages(transcript);
      };
      const onTypingEvent=event=>{
        const target=resolveTypingTarget(owner);if(!target)return;
        clearTimeout(typingTimer);typingTimer=null;
        const raw=String(event.data||'').trim();
        if(!raw){target.textContent='';target.hidden=true;return;}
        if(raw.startsWith('<')){const tpl=root.ownerDocument.createElement('template');tpl.innerHTML=raw;target.replaceChildren(tpl.content);}
        else target.textContent=raw;
        target.hidden=false;
        typingTimer=setTimeout(()=>{target.textContent='';target.hidden=true;typingTimer=null;},typingMs);
      };
      source.addEventListener(eventName,onChatEvent);
      source.addEventListener(typingEvent,onTypingEvent);
      streamCleanups.push(()=>{clearTimeout(typingTimer);source.removeEventListener(eventName,onChatEvent);source.removeEventListener(typingEvent,onTypingEvent);source.close();});
    }
    const cleanup=()=>{stopTyping();observer.disconnect();resizeObserver?.disconnect();for(const entry of mentionEntries)entry.controller?.abort();profileController?.abort();streamCleanups.forEach(fn=>fn());root.style.removeProperty('--ely-keyboard-offset');};
    lifecycle.signal.addEventListener('abort',cleanup,{once:true});
    return cleanup;
  };
  const nativeMessagingCleanup=mountNativeMessaging(root,lifecycle);
  root.addEventListener('error',onImageError,{capture:true,signal:lifecycle.signal});
  root.addEventListener('ely:stream',onStream);root.addEventListener('click',onClick);root.addEventListener('dblclick',onDoubleClick);root.addEventListener('keydown',onKeyDown);root.addEventListener('pointerdown',onPointerDown);root.addEventListener('pointerup',onPointerUp);root.addEventListener('input',onInput);root.addEventListener('change',onChange);root.addEventListener('submit',onSubmit);root.addEventListener('dragstart',onDragStart);root.addEventListener('dragover',onDragOver);root.addEventListener('drop',onDrop);
  return()=>{nativeMessagingCleanup();lifecycle.abort();mathCleanups.forEach(cleanup=>cleanup());approvals.forEach(dialog=>dialog.removeEventListener('cancel',onCancel));root.removeEventListener('ely:stream',onStream);root.removeEventListener('click',onClick);root.removeEventListener('dblclick',onDoubleClick);root.removeEventListener('keydown',onKeyDown);root.removeEventListener('pointerdown',onPointerDown);root.removeEventListener('pointerup',onPointerUp);root.removeEventListener('input',onInput);root.removeEventListener('change',onChange);root.removeEventListener('submit',onSubmit);root.removeEventListener('dragstart',onDragStart);root.removeEventListener('dragover',onDragOver);root.removeEventListener('drop',onDrop);};
});
