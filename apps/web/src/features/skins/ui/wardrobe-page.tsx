import { TShirtIcon } from '@phosphor-icons/react';
import { useMemo, useState } from 'react';

import { dialogApi } from '@/api/native/dialog';
import type { Skin, Wardrobe } from '@/api/skins';
import { DropOverlay } from '@/components/drop-overlay';
import { EmptyState } from '@/components/empty-state';
import { QueryState } from '@/components/query-state';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { useActiveAccount, useLogin } from '@/features/auth';
import { useActiveTheme } from '@/features/theme';
import { useFileDrop } from '@/hooks/use-file-drop';
import { useRegistry } from '@/lib/registry';
import { m } from '@/paraglide/messages.js';

import { drawBlankSkin } from '../model/blank-skin';
import type { Facing } from '../model/figure';
import {
  CAPES,
  capeItems,
  figureId,
  LIBRARY,
  lineup,
  NEW_SKIN,
  NO_CAPE,
  newSkinItem,
  skinItems,
} from '../model/lineup';
import { type OutfitChange, tryOn } from '../model/outfit';
import { useOpenTexture, useWardrobe } from '../queries/wardrobe';
import { skinTabs } from '../registry';
import { useSkinDialog } from '../store';
import { SkinEditor } from './skin-editor';
import { RemoveSkinDialog } from './skin-remove-dialog';
import { TurnButton } from './turn-button';
import { WardrobeBrowse } from './wardrobe-browse';
import { WardrobeCreate } from './wardrobe-create';
import { WardrobeEquip } from './wardrobe-equip';
import { WardrobePanel } from './wardrobe-panel';
import { WardrobeSkin } from './wardrobe-skin';
import { WardrobeStage } from './wardrobe-stage';
import { WardrobeToolbar } from './wardrobe-toolbar';

export function WardrobePage() {
  const account = useActiveAccount();

  return (
    <QueryState
      query={account}
      isEmpty={(data) => data === null}
      empty={<SignInPrompt />}
    >
      {(data) => data && <AccountWardrobe key={data.id} account={data.id} />}
    </QueryState>
  );
}

function SignInPrompt() {
  const login = useLogin();

  return (
    <EmptyState
      className="min-h-full"
      icon={<TShirtIcon />}
      title={m['app.skins.signed_out_title']()}
      description={m['app.skins.signed_out_description']()}
      action={
        <Button
          size="sm"
          disabled={login.isPending}
          onClick={() => login.mutate()}
        >
          {login.isPending
            ? m['app.account.waiting']()
            : m['app.account.sign_in']()}
        </Button>
      }
    />
  );
}

function AccountWardrobe({ account }: { account: string }) {
  return (
    <QueryState
      query={useWardrobe(account)}
      pending={
        <div className="grid h-full place-items-center">
          <Spinner className="size-6" />
        </div>
      }
    >
      {(wardrobe) => <WardrobeView wardrobe={wardrobe} />}
    </QueryState>
  );
}

type Mode = 'skin' | 'create' | 'cape';

function WardrobeView({ wardrobe }: { wardrobe: Wardrobe }) {
  const { mutate: openFile } = useOpenTexture();
  const { ref, drag } = useFileDrop<HTMLDivElement>({
    onDrop: ([path]) => openFile(path),
  });
  const registered = useRegistry(skinTabs);
  const theme = useActiveTheme()?.mode ?? 'dark';
  const blank = useMemo(() => newSkinItem(drawBlankSkin(theme)), [theme]);
  const [tried, setTried] = useState<OutfitChange>({});
  const [mode, setMode] = useState<Mode>('skin');
  const editing = useSkinDialog().isOpen;
  const [browsing, setBrowsing] = useState(false);
  const [facing, setFacing] = useState<Facing>('front');
  const outfit = tryOn(wardrobe, tried);
  const { skin, cape } = outfit;
  if (!skin) return null;

  const tab = { skin: skin.source, create: LIBRARY, cape: CAPES }[mode];
  const skins = lineup(wardrobe.skins, skin);
  const itemsOf = (source: string) => [
    ...skinItems(
      skins.filter((item) => item.source === source),
      skin,
      cape,
    ),
    ...(source === LIBRARY ? [blank] : []),
  ];
  const skinGroups = registered
    .map(({ id, label }) => ({ id, label: label(), items: itemsOf(id) }))
    .filter(({ items }) => items.length > 0);
  const capeGroup = {
    id: CAPES,
    label: m['app.skins.tabs.capes'](),
    items: capeItems(wardrobe.capes, skin),
  };
  const items = mode === 'cape' ? capeGroup.items : itemsOf(tab);
  const selected = {
    skin: figureId(skin),
    create: NEW_SKIN,
    cape: cape?.id ?? NO_CAPE,
  }[mode];

  const selectSkin = (next: Skin | undefined) => {
    setMode(next ? 'skin' : 'create');
    if (next) setTried((current) => ({ ...current, skin: next.key }));
    setFacing('front');
  };
  const select = (id: string) => {
    if (mode !== 'cape') {
      selectSkin(skins.find((item) => figureId(item) === id));
      return;
    }
    setTried((current) => ({ ...current, cape: id === NO_CAPE ? null : id }));
    setFacing('back');
  };
  const openTab = (next: string) => {
    if (next === CAPES) {
      setMode('cape');
      setFacing('back');
      return;
    }
    const shown = skins.filter((item) => item.source === next);
    selectSkin(
      shown.find((item) => item === skin) ??
        shown.find((item) => item.equipped) ??
        shown[0],
    );
  };
  const pickFile = async () => {
    const path = await dialogApi.pickFile(m['app.skins.picker_title'](), [
      { name: 'PNG', extensions: ['png'] },
    ]);
    if (path) openFile(path);
  };
  const pick = (id: string) => {
    if (id !== selected) select(id);
    if (id === NEW_SKIN) pickFile();
  };
  const showWorn = () => {
    setTried({});
    setMode('skin');
    setFacing('front');
  };

  const equip = (
    <WardrobeEquip
      wardrobe={wardrobe}
      outfit={outfit}
      onReset={() => setTried({})}
    />
  );

  return (
    <div ref={ref} className="relative -m-4 flex h-[calc(100%+2rem)] flex-col">
      <WardrobeStage
        figures={items}
        selected={selected}
        facing={facing}
        paused={browsing || editing}
        onSelect={select}
        onPick={pick}
      />
      <WardrobeToolbar
        tabs={
          wardrobe.capes.length > 0 ? [...skinGroups, capeGroup] : skinGroups
        }
        tab={tab}
        onTab={openTab}
      >
        <WardrobeBrowse
          open={browsing}
          onOpenChange={setBrowsing}
          groups={mode === 'cape' ? [capeGroup] : skinGroups}
          selected={selected}
          onSelect={pick}
        />
      </WardrobeToolbar>
      <div className="relative mt-auto grid grid-cols-[1fr_auto_1fr] items-end px-6 pb-6">
        <TurnButton
          facing={facing}
          onTurn={setFacing}
          className="justify-self-start"
        />
        {mode === 'create' && <WardrobeCreate onAdd={pickFile} />}
        {mode === 'skin' && (
          <WardrobeSkin
            skins={wardrobe.skins}
            skin={skin}
            onSelect={selectSkin}
          >
            {equip}
          </WardrobeSkin>
        )}
        {mode === 'cape' && (
          <WardrobePanel
            title={cape?.name ?? m['app.skins.no_cape']()}
            detail={
              cape &&
              m['app.progress']({
                done: String(wardrobe.capes.indexOf(cape) + 1),
                total: String(wardrobe.capes.length),
              })
            }
          >
            {equip}
          </WardrobePanel>
        )}
      </div>
      <DropOverlay active={drag !== null} title={m['app.skins.drop']()} />
      <SkinEditor
        cape={cape?.texture}
        onAdded={showWorn}
        onPickFile={pickFile}
      />
      <RemoveSkinDialog />
    </div>
  );
}
