import {revalidate} from './context.mjs';
import {inspectLogin,fillLogin} from './delivery.mjs';
import {fetchFillRequest} from './native.mjs';

const sameTarget=(left,right)=>['formIndex','usernameIndex','passwordIndex','action','method'].every(key=>left[key]===right[key]);

// Only the extension UI calls this. The desktop remains the approval authority.
export async function collectAndFill(api,pairing,pending,isActive) {
  const {id,context,target}=pending;
  let credential=null;
  const requireActive=()=>{if(!isActive()||context.pinnedWindow!==true)throw new Error('Revisión cerrada o no persistente.');};
  try {
    requireActive();
    await revalidate(api,context);
    if(!sameTarget(await inspectLogin(api,context),target))throw new Error('El formulario cambió.');
    requireActive();
    const {tabId,windowId,frameId,documentId,origin}=context;
    const reply=await fetchFillRequest(api.runtime,pairing,id,{tabId,windowId,frameId,documentId,origin,form:target});
    if(reply.state==='pending_owner')return false;
    credential={username:reply.username,password:reply.password};
    reply.username='';reply.password='';
    requireActive();
    if(!sameTarget(await inspectLogin(api,context),target))throw new Error('El formulario cambió tras recoger.');
    requireActive();
    await api.windows.update(windowId,{focused:true});
    requireActive();
    await fillLogin(api,context,target,credential);
    return true;
  } finally {
    if(credential){credential.username='';credential.password='';}
  }
}
