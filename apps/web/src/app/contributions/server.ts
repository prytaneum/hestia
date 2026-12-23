import {
  CoffeeIcon,
  DiamondIcon,
  LeafIcon,
  ListChecksIcon,
  PaperPlaneTiltIcon,
  PlugsConnectedIcon,
  SlidersHorizontalIcon,
} from '@phosphor-icons/react';

import { symbolUrl } from '@/features/instances';
import {
  ServerConsoleTab,
  ServerContentTab,
  ServerFilesTab,
  ServerGeneralSettings,
  ServerJavaSettings,
  ServerNetworkSettings,
  ServerOverviewTab,
  ServerPropertiesSettings,
  ServerWorldsTab,
  serverSettingsSections,
  serverTabs,
  softwareVisuals,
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
      icon: PaperPlaneTiltIcon,
      summary: m['app.servers.software.paper'],
    },
    {
      id: 'folia',
      background: 'green',
      icon: LeafIcon,
      summary: m['app.servers.software.folia'],
    },
    {
      id: 'purpur',
      background: 'lavender',
      icon: DiamondIcon,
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
