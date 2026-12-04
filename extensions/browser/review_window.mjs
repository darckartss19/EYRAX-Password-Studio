import {capture} from './context.mjs';

function identifier(value) {
  if (!/^(0|[1-9][0-9]{0,9})$/.test(value ?? '') || Number(value)>0xffffffff) throw new Error('Referencia de pestaña no válida.');
  return Number(value);
}

export function sourceWindow(address) {
  const url=new URL(address);
  if (!url.search && !url.hash) return null;
  const params=[...url.searchParams];
  if (url.hash || params.length!==2 || url.searchParams.getAll('sourceTab').length!==1 ||
      url.searchParams.getAll('sourceWindow').length!==1) throw new Error('Referencia de ventana no válida.');
  return {tabId:identifier(url.searchParams.get('sourceTab')),windowId:identifier(url.searchParams.get('sourceWindow'))};
}

export async function openReviewWindow(api) {
  const source=await capture(api);
  const url=new URL(api.runtime.getURL('popup.html'));
  if (url.protocol!=='chrome-extension:' || url.search || url.hash) throw new Error('Dirección de extensión no válida.');
  url.searchParams.set('sourceTab',String(source.tabId));
  url.searchParams.set('sourceWindow',String(source.windowId));
  await api.windows.create({url:url.href,type:'popup',width:460,height:760});
}
