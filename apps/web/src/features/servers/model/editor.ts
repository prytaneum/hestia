import {
  defaultKeymap,
  history,
  historyField,
  historyKeymap,
  indentWithTab,
} from '@codemirror/commands';
import {
  bracketMatching,
  HighlightStyle,
  indentOnInput,
  StreamLanguage,
  type StreamParser,
  syntaxHighlighting,
} from '@codemirror/language';
import { javascript, json } from '@codemirror/legacy-modes/mode/javascript';
import { properties } from '@codemirror/legacy-modes/mode/properties';
import { shell } from '@codemirror/legacy-modes/mode/shell';
import { toml } from '@codemirror/legacy-modes/mode/toml';
import { xml } from '@codemirror/legacy-modes/mode/xml';
import { yaml } from '@codemirror/legacy-modes/mode/yaml';
import {
  highlightSelectionMatches,
  search,
  searchKeymap,
} from '@codemirror/search';
import { EditorState, type Extension } from '@codemirror/state';
import {
  drawSelection,
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  highlightSpecialChars,
  keymap,
  lineNumbers,
} from '@codemirror/view';
import { tags } from '@lezer/highlight';

import { m } from '@/paraglide/messages.js';

const quoted: StreamParser<unknown> = {
  ...(properties as StreamParser<unknown>),
  tokenTable: { quote: tags.string },
};

const keyed: StreamParser<unknown> = {
  ...(yaml as StreamParser<unknown>),
  tokenTable: { atom: tags.propertyName, keyword: tags.atom },
};

const propertyTable = { property: tags.propertyName };

const script: StreamParser<unknown> = {
  ...(javascript as StreamParser<unknown>),
  tokenTable: propertyTable,
};

const data: StreamParser<unknown> = {
  ...(json as StreamParser<unknown>),
  tokenTable: propertyTable,
};

const languages: Record<string, StreamParser<unknown>> = {
  cfg: quoted,
  conf: quoted,
  ini: quoted,
  properties: quoted,
  js: script,
  json: data,
  json5: script,
  mcmeta: data,
  sh: shell as StreamParser<unknown>,
  toml: toml as StreamParser<unknown>,
  xml: xml as StreamParser<unknown>,
  yaml: keyed,
  yml: keyed,
};

const highlight = HighlightStyle.define([
  { tag: tags.comment, color: 'var(--muted-foreground)' },
  { tag: tags.string, color: 'var(--syntax-string)' },
  {
    tag: [
      tags.propertyName,
      tags.definition(tags.variableName),
      tags.special(tags.string),
      tags.tagName,
      tags.attributeName,
    ],
    color: 'var(--syntax-key)',
  },
  {
    tag: [tags.number, tags.atom, tags.bool, tags.keyword],
    color: 'var(--syntax-value)',
  },
  { tag: tags.heading, fontWeight: '600' },
]);

const theme = EditorView.theme({
  '&': { height: '100%', fontSize: '12px', color: 'var(--foreground)' },
  '&.cm-focused': { outline: 'none' },
  '.cm-scroller': {
    fontFamily: 'ui-monospace, "JetBrains Mono", Consolas, monospace',
    lineHeight: '1.7',
  },
  '.cm-content': { padding: '8px 0', caretColor: 'var(--foreground)' },
  '.cm-cursor': { borderLeftColor: 'var(--foreground)' },
  '.cm-gutters': {
    backgroundColor: 'var(--background)',
    color: 'var(--muted-foreground)',
    border: 'none',
  },
  '.cm-lineNumbers .cm-gutterElement': { padding: '0 12px 0 16px' },
  '.cm-activeLine, .cm-activeLineGutter': {
    backgroundColor: 'color-mix(in oklab, var(--muted) 50%, transparent)',
  },
  '.cm-activeLineGutter': { color: 'var(--foreground)' },
  '& .cm-selectionBackground, &.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground':
    {
      backgroundColor: 'color-mix(in oklab, var(--ember) 30%, transparent)',
    },
  '.cm-selectionMatch': {
    backgroundColor: 'color-mix(in oklab, var(--ember) 15%, transparent)',
  },
  '.cm-searchMatch': {
    backgroundColor: 'color-mix(in oklab, var(--ember) 25%, transparent)',
  },
  '.cm-searchMatch-selected': {
    backgroundColor: 'color-mix(in oklab, var(--ember) 55%, transparent)',
  },
  '&.cm-focused .cm-matchingBracket': {
    backgroundColor: 'var(--muted)',
    outline: '1px solid var(--border)',
  },
  '.cm-panels': {
    backgroundColor: 'var(--background)',
    color: 'var(--foreground)',
  },
  '.cm-panels-top': { borderBottom: '1px solid var(--border)' },
  '.cm-panel': { fontFamily: 'var(--font-sans, inherit)', fontSize: '12px' },
  '.cm-panel.cm-search': {
    padding: '8px 36px 8px 12px',
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: '6px',
  },
  '.cm-panel.cm-search br': { flexBasis: '100%', content: '""' },
  '.cm-panel.cm-search input, .cm-panel.cm-search button, .cm-panel.cm-search label':
    { margin: '0', fontSize: '12px' },
  '.cm-panel.cm-search label': {
    display: 'inline-flex',
    alignItems: 'center',
    gap: '4px',
    color: 'var(--muted-foreground)',
  },
  '.cm-panel input[type=checkbox]': { accentColor: 'var(--ember)' },
  '.cm-textfield': {
    height: '28px',
    width: '200px',
    padding: '0 8px',
    backgroundColor: 'transparent',
    border: '1px solid var(--input)',
    borderRadius: '0',
  },
  '.cm-textfield:focus-visible': {
    outline: 'none',
    borderColor: 'var(--ring)',
  },
  '.cm-button': {
    height: '28px',
    padding: '0 10px',
    backgroundColor: 'transparent',
    backgroundImage: 'none',
    border: '1px solid var(--border)',
    borderRadius: '0',
  },
  '.cm-button:hover': { backgroundColor: 'var(--muted)' },
  '.cm-button:active': { backgroundImage: 'none' },
  '.cm-button:focus-visible': {
    outline: 'none',
    borderColor: 'var(--ring)',
  },
  '.cm-panel.cm-search [name=close]': {
    top: '10px',
    right: '12px',
    fontSize: '18px',
    lineHeight: '1',
    color: 'var(--muted-foreground)',
  },
});

const phrases = () => ({
  Find: m['app.servers.files.find.find'](),
  Replace: m['app.servers.files.find.replace'](),
  next: m['app.servers.files.find.next'](),
  previous: m['app.servers.files.find.previous'](),
  all: m['app.servers.files.find.all'](),
  'match case': m['app.servers.files.find.match_case'](),
  regexp: m['app.servers.files.find.regexp'](),
  'by word': m['app.servers.files.find.by_word'](),
  replace: m['app.servers.files.find.replace_one'](),
  'replace all': m['app.servers.files.find.replace_all'](),
  close: m['app.servers.files.find.close'](),
  'Go to line': m['app.servers.files.find.go_to_line'](),
  go: m['app.servers.files.find.go'](),
});

export interface EditorOptions {
  path: string;
  readOnly: boolean;
  onSave: () => void;
  onChange: (state: EditorState) => void;
}

function extensions(options: EditorOptions): Extension[] {
  const { path, readOnly, onSave, onChange } = options;
  const name = path.replace(/\.gz$/, '').toLowerCase();
  const language = languages[name.slice(name.lastIndexOf('.') + 1)];

  return [
    EditorState.lineSeparator.of('\n'),
    EditorState.readOnly.of(readOnly),
    EditorState.phrases.of(phrases()),
    EditorView.contentAttributes.of({
      'aria-label': path,
      spellcheck: 'false',
    }),
    lineNumbers(),
    highlightActiveLine(),
    highlightActiveLineGutter(),
    highlightSpecialChars(),
    highlightSelectionMatches(),
    drawSelection(),
    history(),
    indentOnInput(),
    bracketMatching(),
    search({ top: true }),
    keymap.of([
      {
        key: 'Mod-s',
        preventDefault: true,
        run: () => {
          onSave();
          return true;
        },
      },
      ...searchKeymap,
      ...historyKeymap,
      ...defaultKeymap,
      indentWithTab,
    ]),
    language ? StreamLanguage.define(language) : [],
    syntaxHighlighting(highlight),
    theme,
    EditorView.updateListener.of((update) => {
      if (update.docChanged) onChange(update.state);
    }),
  ];
}

export function createEditorState(
  source: string | EditorState,
  options: EditorOptions,
): EditorState {
  const config = { extensions: extensions(options) };
  return typeof source === 'string'
    ? EditorState.create({ ...config, doc: source })
    : EditorState.fromJSON(source.toJSON({ history: historyField }), config, {
        history: historyField,
      });
}
