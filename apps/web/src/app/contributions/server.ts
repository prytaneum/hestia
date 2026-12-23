import {
  CoffeeIcon,
  ListChecksIcon,
  PlugsConnectedIcon,
  SlidersHorizontalIcon,
} from '@phosphor-icons/react';

import { symbolUrl } from '@/features/instances';
import {
  ServerBackupsTab,
  ServerConsoleTab,
  ServerContentTab,
  ServerFilesTab,
  ServerGeneralSettings,
  ServerJavaSettings,
  ServerNetworkSettings,
  ServerOverviewTab,
  ServerPlayersTab,
  ServerPropertiesSettings,
  ServerScheduleTab,
  ServerWorldsTab,
  serverSettingsSections,
  serverTabs,
  softwareVisuals,
  useOnlinePlayerCount,
  useServerContentCount,
} from '@/features/servers';
import { m } from '@/paraglide/messages.js';

export function registerServer() {
  serverTabs.register(
    {
      id: 'overview',
      order: 10,
      label: m['app.servers.tabs.overview'],
      content: ServerOverviewTab,
    },
    {
      id: 'console',
      order: 20,
      label: m['app.servers.tabs.console'],
      content: ServerConsoleTab,
      fill: true,
    },
    {
      id: 'players',
      order: 25,
      label: m['app.servers.tabs.players'],
      content: ServerPlayersTab,
      useCount: useOnlinePlayerCount,
      fill: true,
    },
    {
      id: 'content',
      order: 30,
      label: m['app.servers.tabs.content'],
      content: ServerContentTab,
      useCount: useServerContentCount,
      fill: true,
    },
    {
      id: 'worlds',
      order: 40,
      label: m['app.servers.tabs.worlds'],
      content: ServerWorldsTab,
      fill: true,
    },
    {
      id: 'files',
      order: 50,
      label: m['app.servers.tabs.files'],
      content: ServerFilesTab,
      fill: true,
    },
    {
      id: 'backups',
      order: 60,
      label: m['app.servers.tabs.backups'],
      content: ServerBackupsTab,
      fill: true,
    },
    {
      id: 'schedule',
      order: 70,
      label: m['app.servers.tabs.schedule'],
      content: ServerScheduleTab,
      fill: true,
    },
  );
  serverSettingsSections.register(
    {
      id: 'general',
      order: 10,
      label: m['app.servers.settings.general'],
      icon: SlidersHorizontalIcon,
      content: ServerGeneralSettings,
    },
    {
      id: 'java',
      order: 20,
      label: m['app.servers.settings.java'],
      icon: CoffeeIcon,
      content: ServerJavaSettings,
    },
    {
      id: 'network',
      order: 30,
      label: m['app.servers.settings.network'],
      icon: PlugsConnectedIcon,
      content: ServerNetworkSettings,
    },
    {
      id: 'properties',
      order: 40,
      label: m['app.servers.settings.properties'],
      icon: ListChecksIcon,
      content: ServerPropertiesSettings,
    },
  );
  softwareVisuals.register(
    {
      id: 'vanilla',
      background: 'lime',
      symbol: symbolUrl('grass_block'),
      summary: m['app.servers.software.vanilla'],
    },
    {
      id: 'paper',
      background: 'blue',
      symbol: '/software-icons/paper.webp',
      summary: m['app.servers.software.paper'],
    },
    {
      id: 'folia',
      background: 'gray',
      symbol: '/software-icons/folia.webp',
      summary: m['app.servers.software.folia'],
    },
    {
      id: 'purpur',
      background: 'lavender',
      symbol: '/software-icons/purpur.webp',
      summary: m['app.servers.software.purpur'],
    },
    {
      id: 'fabric',
      background: 'light_gray',
      symbol: symbolUrl('fabric'),
      summary: m['app.servers.software.fabric'],
    },
    {
      id: 'quilt',
      background: 'purple',
      symbol: symbolUrl('quilt'),
      summary: m['app.servers.software.quilt'],
    },
    {
      id: 'forge',
      background: 'gray',
      symbol: symbolUrl('forge'),
      summary: m['app.servers.software.forge'],
    },
    {
      id: 'neoforge',
      background: 'gray',
      symbol: symbolUrl('neoforge'),
      summary: m['app.servers.software.neoforge'],
    },
  );
}
