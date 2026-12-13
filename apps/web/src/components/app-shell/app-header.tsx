import { useLocation } from '@tanstack/react-router';

import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbList,
  BreadcrumbPage,
} from '@/components/ui/breadcrumb';
import { SidebarTrigger } from '@/components/ui/sidebar';

import { activeItem } from './nav';
import { WindowControls } from './window-controls';

export function AppHeader() {
  const { pathname } = useLocation();
  const page = activeItem(pathname);

  return (
    <header
      data-tauri-drag-region
      className="flex h-14 shrink-0 items-stretch border-b border-border select-none"
    >
      <div className="grid w-14 shrink-0 place-items-center border-r border-border">
        <SidebarTrigger className="text-muted-foreground" />
      </div>

      {page && (
        <Breadcrumb className="flex items-center px-4" data-tauri-drag-region>
          <BreadcrumbList>
            <BreadcrumbItem>
              <BreadcrumbPage>{page.label()}</BreadcrumbPage>
            </BreadcrumbItem>
          </BreadcrumbList>
        </Breadcrumb>
      )}

      <div className="flex-1" data-tauri-drag-region />

      <WindowControls />
    </header>
  );
}
