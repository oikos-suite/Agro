/**
 * The only places this page sends a browser by itself: this server's own way to the kolbxyz
 * account, and Wanda.
 */
const TO_KOLBXYZ = /^\/api\/v1\/kolbxyz\/(?:confirm|link|start\?device=[\w%-]+)$/;
const TO_WANDA = /^wanda:\/\/agro\?(?:code|error)=[\w-]+&state=[\w-]+$/;

export const opensWanda = (address) => TO_WANDA.test(address);

export function leaveFor(address) {
  if (!TO_KOLBXYZ.test(address) && !TO_WANDA.test(address)) {
    throw new Error('This page does not lead there.');
  }
  window.location.assign(address);
}
