import { useNavigate } from '@tanstack/react-router';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { m } from '@/paraglide/messages.js';

export function PluginTabs() {
  const navigate = useNavigate();
  return (
    <Tabs
      value="installed"
      onValueChange={() => navigate({ to: '/plugins' })}
      className="ml-4"
    >
      <TabsList
        variant="line"
        aria-label={m['plugin.manager.tabs.label']()}
        className="gap-6"
      >
        <TabsTrigger value="installed">
          {m['plugin.manager.tabs.installed']()}
        </TabsTrigger>
      </TabsList>
    </Tabs>
  );
}
