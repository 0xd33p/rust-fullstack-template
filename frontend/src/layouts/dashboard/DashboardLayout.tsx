import type { ReactNode } from 'react';

import { AppSidebar } from './app-sidebar';
import { SiteHeader } from './site-header';
import { SidebarInset, SidebarProvider } from '@/shared/ui/sidebar';

interface Props {
  title: string;
  user: { name: string; email: string; avatar: string };
  onLogout: () => void;
  loggingOut: boolean;
  children: ReactNode;
}

export function DashboardLayout({ title, user, onLogout, loggingOut, children }: Props) {
  return (
    <SidebarProvider
      style={
        {
          '--sidebar-width': 'calc(var(--spacing) * 72)',
          '--header-height': 'calc(var(--spacing) * 12)',
        } as React.CSSProperties
      }
    >
      <AppSidebar variant="inset" user={user} onLogout={onLogout} loggingOut={loggingOut} />
      <SidebarInset>
        <SiteHeader title={title} />
        <div className="flex flex-1 flex-col">
          <div className="@container/main flex flex-1 flex-col gap-2">
            <div className="flex flex-col gap-4 py-4 md:gap-6 md:py-6">{children}</div>
          </div>
        </div>
      </SidebarInset>
    </SidebarProvider>
  );
}
