// The test iframe cannot navigate or create browser downloads. Keep routing and records local.
const url = new URL("https://ipfs.psibase.example/");
function visit(_data:unknown,_title:string, path:string) { url.href = new URL(path,url).href; }
export const tab = {
    location: url,
    history: {replaceState:visit,pushState:visit},
    addEventListener: globalThis.addEventListener.bind(globalThis),
    removeEventListener: globalThis.removeEventListener.bind(globalThis),
    HTMLInputElement: globalThis.HTMLInputElement,
};
export const AccountMenu = () => null;
const spy = () => {
    const calls: unknown[][] = [];
    return Object.assign((...args:unknown[]) => { calls.push(args); }, { mock: { calls }, mockClear(){ calls.length = 0; } });
};
export const signIn = spy();
export const useConnectAccount = () => ({mutate:signIn});
