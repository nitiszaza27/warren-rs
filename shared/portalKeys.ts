// Round 16 — the shared browser: one person's key, played on another person's computer.
//
// A key arrives the way the sender's browser described it (KeyboardEvent key / code / keyCode) plus `pri` — "my main
// shortcut key is down" (⌘ on a Mac, Ctrl elsewhere). The host's extension turns it into a DevTools-protocol key
// event for ITS platform: `pri` becomes the host's main key, so Ctrl+A typed on Windows selects all in a Mac's tab.
// On a Mac the editing shortcuts also need the command spelled out (the OS, not the page, turns ⌘A into
// "select all" for real keys; a played key has no OS behind it).
//
// Three shortcuts are never played: paste, copy and cut. Played as keys they would use the HOST's clipboard — a
// guest could paste whatever the host last copied. Paste arrives as the sender's own text instead ({ t: 'tx' }), and
// copy / cut are answered with the selection's text, which lands in the sender's clipboard (shared/portal.ts).
//
// Pure, so the tests can walk through it; only the extension imports it.
import { MOD, type PortalInput } from './portal';

export type KeyInput = Extract<PortalInput, { t: 'kd' | 'ku' }>;

export interface CdpKey {
  type: 'keyDown' | 'rawKeyDown' | 'keyUp';
  modifiers: number;
  key: string;
  code: string;
  windowsVirtualKeyCode: number;
  nativeVirtualKeyCode: number;
  text?: string;
  unmodifiedText?: string;
  autoRepeat?: boolean;
  location?: number;
  isKeypad?: boolean;
  commands?: string[];
}

/** the sender's main shortcut key itself, pressed or released (shared/portal's input layer sends it as this name) */
export const PRIMARY_KEY = 'Mod';

/** ⌘-shortcuts a Mac's text fields understand only as named commands */
const MAC_PRIMARY: Record<string, string> = {
  a: 'selectAll',
  z: 'undo',
  'shift+z': 'redo',
  y: 'redo',
  arrowleft: 'moveToLeftEndOfLine',
  arrowright: 'moveToRightEndOfLine',
  arrowup: 'moveToBeginningOfDocument',
  arrowdown: 'moveToEndOfDocument',
  'shift+arrowleft': 'moveToLeftEndOfLineAndModifySelection',
  'shift+arrowright': 'moveToRightEndOfLineAndModifySelection',
  'shift+arrowup': 'moveToBeginningOfDocumentAndModifySelection',
  'shift+arrowdown': 'moveToEndOfDocumentAndModifySelection',
  backspace: 'deleteToBeginningOfLine',
  delete: 'deleteToEndOfLine',
};

/** is this the clipboard shortcut family that must not run on the host's clipboard? */
export function isClipboardKey(e: { key: string; code: string; pri: boolean; mod: number }): boolean {
  const k = e.key.toLowerCase();
  if (e.pri && (k === 'v' || k === 'c' || k === 'x')) return true;
  // the old-style ones: Shift+Insert pastes, Ctrl+Insert copies, Shift+Delete cuts
  if (e.code === 'Insert' && (e.mod & MOD.shift || e.pri)) return true;
  if (e.code === 'Delete' && e.mod & MOD.shift && !e.pri) return true;
  return false;
}

/**
 * The DevTools key event for this key on the host's platform, or null when it must not be played (a clipboard
 * shortcut, or a modifier that has no meaning there).
 */
export function cdpKey(e: KeyInput, mac: boolean): CdpKey | null {
  if (isClipboardKey(e)) return null;
  const down = e.t === 'kd';
  let { key, code } = e;
  let kc = e.kc;

  // the modifier keys themselves
  if (key === PRIMARY_KEY) {
    key = mac ? 'Meta' : 'Control';
    code = mac ? 'MetaLeft' : 'ControlLeft';
    kc = mac ? 91 : 17;
  } else if (key === 'Control' && !mac) {
    // a Mac's Control key (it is not the main key there): nothing like it elsewhere
    return null;
  } else if (key === 'Meta' || key === 'OS') {
    return null;
  }

  let modifiers = e.mod & (MOD.alt | MOD.shift);
  if (e.pri) modifiers |= mac ? MOD.meta : MOD.ctrl;
  if (e.mod & MOD.ctrl && mac) modifiers |= MOD.ctrl;
  const shortcut = e.pri || (mac && !!(e.mod & MOD.ctrl));

  const out: CdpKey = { type: down ? 'rawKeyDown' : 'keyUp', modifiers, key, code, windowsVirtualKeyCode: kc, nativeVirtualKeyCode: kc };
  if (e.loc) out.location = e.loc;
  if (e.loc === 3) out.isKeypad = true;
  if (!down) return out;
  if (e.rep) out.autoRepeat = true;

  // a key that types: it carries its text (that is what makes the page see a keypress and an input)
  const typed = key === 'Enter' ? '\r' : [...key].length === 1 ? key : null;
  if (typed && !shortcut) {
    out.type = 'keyDown';
    out.text = typed;
    out.unmodifiedText = typed;
  }
  if (mac && e.pri) {
    const name = (e.mod & MOD.shift ? 'shift+' : '') + key.toLowerCase();
    const command = MAC_PRIMARY[name];
    if (command) out.commands = [command];
  }
  return out;
}
