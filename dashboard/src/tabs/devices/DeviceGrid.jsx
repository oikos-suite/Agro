import { useState } from 'react';
import { QRCodeSVG } from 'qrcode.react';
import { Check, Copy, Library, Music2, Pencil, Plus, Shield, Smartphone, Terminal, Trash2, X } from 'lucide-react';
import { copyText } from '../../clipboard.js';
import { takeFocus } from '../../focus.js';
import { many, tr } from '../../language/tr.js';
import { ago } from '../vault/sections.js';

/**
 * Every player on the account as a tile and, as the last tile, the way to add one. Pairing mints a token under the name typed, then shows it once as
 * a QR code for Wanda and a config snippet for Wander. `synced` holds what each last told the
 * server, by its id, once that is known.
 */
export default function DeviceGrid({ nodes, synced, username, onRename, onDelete, onPair }) {
  const [naming, setNaming] = useState(false);
  const [name, setName] = useState('');
  const [pairing, setPairing] = useState(null);

  async function pair() {
    const label = name.trim();
    if (!label) return;
    const minted = await onPair(label);
    if (minted) {
      setPairing(minted);
      setName('');
      setNaming(false);
    }
  }

  return (
    <>
      <div className="device-grid">
        {nodes.map(node => {
          const phone = node.clientType.toLowerCase().includes('wanda');
          const told = synced?.get(node.deviceId);
          const heard = told?.lastHeard?.trackTitle ?? node.currentTrack;
          return (
            <div key={node.deviceId} className={`device-tile ${node.isOnline ? 'is-online' : ''}`}>
              <div className="device-tile-top">
                {phone ? <Smartphone size={26} /> : <Terminal size={26} />}
                <div className="device-tile-actions">
                  <button type="button" className="icon-btn" onClick={() => onRename(node)} aria-label={tr('Rename')}><Pencil size={15} /></button>
                  <button type="button" className="icon-btn danger" onClick={() => onDelete(node)} aria-label={tr('Remove')}><Trash2 size={15} /></button>
                </div>
              </div>
              <div className="device-name">{node.petname}</div>
              <div className="device-kind">
                <span className="device-dot" />
                {phone ? 'Wanda' : 'Wander'} · {node.isOnline ? tr('online') : ago(node.lastSeenAt)}
              </div>
              {heard && <div className="device-track"><Music2 size={14} /><span>{heard}</span></div>}
              {told?.tracks > 0 && <div className="device-track"><Library size={14} /><span>{many(told.tracks, '{0} song', '{0} songs')}</span></div>}
              {told?.lastBackupAt && (
                <div className="device-track"><Shield size={14} /><span>{tr('Backed up {0}', ago(told.lastBackupAt))}</span></div>
              )}
            </div>
          );
        })}

        <div className={`device-tile device-pair ${naming ? 'is-open' : ''}`}>
          {naming ? (
            <form className="device-pair-form" onSubmit={e => { e.preventDefault(); void pair(); }}>
              <span className="device-name">{tr('Name it')}</span>
              <input ref={takeFocus} placeholder={tr('Living room laptop')} value={name} onChange={e => setName(e.target.value)} />
              <div className="device-pair-buttons">
                <button type="submit" className="btn btn-primary" disabled={!name.trim()}>{tr('Pair')}</button>
                <button type="button" className="icon-btn" onClick={() => setNaming(false)} aria-label={tr('Cancel')}><X size={16} /></button>
              </div>
            </form>
          ) : (
            <button type="button" className="device-pair-open" onClick={() => setNaming(true)}>
              <Plus size={28} />
              <span className="device-name">{tr('Pair a device')}</span>
            </button>
          )}
        </div>
      </div>

      {pairing && <PairingCard pairing={pairing} username={username} onClose={() => setPairing(null)} />}
    </>
  );
}

/** The new token, shown once: a QR code for Wanda, a snippet for Wander. */
function PairingCard({ pairing, username, onClose }) {
  const [copied, setCopied] = useState(false);
  const server = window.location.origin;
  const qr = `agro://connect?username=${encodeURIComponent(username)}&token=${encodeURIComponent(pairing.token)}&server=${encodeURIComponent(server)}`;

  async function copy() {
    if (!(await copyText(pairing.token, tr('Copy this token')))) return;
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  }

  return (
    <div className="card pairing-card">
      <div className="pairing-qr"><QRCodeSVG value={qr} size={168} level="M" /></div>
      <div className="pairing-body">
        <span className="stats-overline">{tr('{0} · shown once', pairing.label)}</span>
        <span className="pairing-title">{tr('Scan with Wanda')}</span>
        <div className="passphrase-display">
          <span>{pairing.token}</span>
          <button type="button" className="icon-btn" onClick={copy} aria-label={tr('Copy token')}>
            {copied ? <Check size={15} /> : <Copy size={15} />}
          </button>
        </div>
        <pre className="code-snippet">{`# ~/.config/wander/config.toml
[agro]
enabled = true
server = "${server}"
username = "${username}"
device_token = "${pairing.token}"`}</pre>
      </div>
      <button className="icon-btn pairing-close" onClick={onClose} aria-label={tr('Done')}><X size={16} /></button>
    </div>
  );
}
