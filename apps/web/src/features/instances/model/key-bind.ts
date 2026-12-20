const KEYBOARD = 'key.keyboard.';
const MOUSE = 'key.mouse.';

export const UNBOUND = `${KEYBOARD}unknown`;

const MOUSE_BUTTONS = ['left', 'middle', 'right'];

const NAMED_KEYS: Record<string, string> = {
  AltLeft: 'left.alt',
  AltRight: 'right.alt',
  ArrowDown: 'down',
  ArrowLeft: 'left',
  ArrowRight: 'right',
  ArrowUp: 'up',
  Backquote: 'grave.accent',
  Backslash: 'backslash',
  Backspace: 'backspace',
  BracketLeft: 'left.bracket',
  BracketRight: 'right.bracket',
  CapsLock: 'caps.lock',
  Comma: 'comma',
  ControlLeft: 'left.control',
  ControlRight: 'right.control',
  Delete: 'delete',
  End: 'end',
  Enter: 'enter',
  Equal: 'equal',
  Home: 'home',
  Insert: 'insert',
  MetaLeft: 'left.win',
  MetaRight: 'right.win',
  Minus: 'minus',
  NumLock: 'num.lock',
  NumpadAdd: 'keypad.add',
  NumpadDecimal: 'keypad.decimal',
  NumpadDivide: 'keypad.divide',
  NumpadEnter: 'keypad.enter',
  NumpadEqual: 'keypad.equal',
  NumpadMultiply: 'keypad.multiply',
  NumpadSubtract: 'keypad.subtract',
  PageDown: 'page.down',
  PageUp: 'page.up',
  Pause: 'pause',
  Period: 'period',
  PrintScreen: 'print.screen',
  Quote: 'apostrophe',
  ScrollLock: 'scroll.lock',
  Semicolon: 'semicolon',
  ShiftLeft: 'left.shift',
  ShiftRight: 'right.shift',
  Slash: 'slash',
  Space: 'space',
  Tab: 'tab',
};

const SYMBOLS: Record<string, string> = {
  apostrophe: "'",
  backslash: '\\',
  comma: ',',
  equal: '=',
  'grave.accent': '`',
  'left.bracket': '[',
  minus: '-',
  period: '.',
  'right.bracket': ']',
  semicolon: ';',
  slash: '/',
};

export function keyboardBind(code: string): string | null {
  if (code === 'Escape') return UNBOUND;
  const plain = /^(?:Key([A-Z])|Digit(\d)|(F\d{1,2}))$/.exec(code);
  const name =
    (plain?.[1] ?? plain?.[2] ?? plain?.[3])?.toLowerCase() ??
    (/^Numpad\d$/.test(code) ? `keypad.${code.at(-1)}` : NAMED_KEYS[code]);
  return name ? `${KEYBOARD}${name}` : null;
}

export function mouseBind(button: number): string {
  return `${MOUSE}${MOUSE_BUTTONS[button] ?? button + 1}`;
}

export function bindLabel(bind: string): string | null {
  const [key, ...modifiers] = bind.split(':');
  if (key === UNBOUND) return null;
  const mouse = key.startsWith(MOUSE);
  const name = key.replace(KEYBOARD, '').replace(MOUSE, '');
  const label = SYMBOLS[name] ?? name.split('.').map(capitalize).join(' ');
  return [...modifiers.map(capitalize), mouse ? `Mouse ${label}` : label].join(
    ' + ',
  );
}

function capitalize(word: string) {
  return word.charAt(0).toUpperCase() + word.slice(1).toLowerCase();
}
