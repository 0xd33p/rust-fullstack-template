'use client';

import type * as React from 'react';
import { Link } from '@tanstack/react-router';

import { NavMain } from './nav-main';
import { NavUser } from './nav-user';
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
} from '@/shared/ui/sidebar';
import { ListChecksIcon, CommandIcon } from 'lucide-react';

const navMain = [{ title: 'Tasks', to: '/tasks' as const, icon: <ListChecksIcon /> }];

export function AppSidebar({
  user,
  onLogout,
  loggingOut,
  ...props
}: React.ComponentProps<typeof Sidebar> & {
  user: { name: string; email: string; avatar: string };
  onLogout: () => void;
  loggingOut: boolean;
}) {
  return (
    <Sidebar collapsible="offcanvas" {...props}>
      <SidebarHeader>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton asChild className="data-[slot=sidebar-menu-button]:p-1.5!">
              <Link to="/tasks">
                <CommandIcon className="size-5!" />
                <span className="text-base font-semibold">Tasks</span>
              </Link>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarHeader>
      <SidebarContent>
        <NavMain items={navMain} />
      </SidebarContent>
      <SidebarFooter>
        <NavUser user={user} onLogout={onLogout} loggingOut={loggingOut} />
      </SidebarFooter>
    </Sidebar>
  );
}
