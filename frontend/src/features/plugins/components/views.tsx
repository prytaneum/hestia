import { Link } from '@tanstack/react-router';
import { m } from '@/paraglide/messages.js';

const TAB =
  'relative flex items-center px-1.5 text-xs font-medium text-foreground/60 hover:text-foreground aria-[current=page]:text-foreground after:absolute after:inset-x-0 after:bottom-0 after:h-0.5 after:bg-ember after:opacity-0 aria-[current=page]:after:opacity-100';

export function PluginViews() {
  return (
    <nav
      aria-label={m['plugin.manager.tabs.label']()}
      className="-my-3 ml-4 flex items-stretch gap-6 self-stretch"
    >
      <Link to="/plugins" activeOptions={{ exact: true }} className={TAB}>
        {m['plugin.manager.tabs.installed']()}
      </Link>
      <Link to="/plugins/catalogue" className={TAB}>
        {m['plugin.manager.tabs.catalogue']()}
      </Link>
      <Link to="/plugins/repositories" className={TAB}>
        {m['plugin.manager.tabs.repositories']()}
      </Link>
      <Link to="/plugins/updates" className={TAB}>
        {m['plugin.manager.tabs.updates']()}
      </Link>
    </nav>
  );
}
