import { useQuery } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { ListChecksIcon, LogOutIcon } from 'lucide-react';
import { meQuery, useLogout } from '@/features/auth';
import { DashboardLayout } from '@/shared/layout';
import { ErrorAlert } from '@/shared/ui/ErrorAlert';
import { Button } from '@/shared/vendor/shadcn/ui/button';
import { CreateTaskForm } from './CreateTaskForm';
import { TaskList } from './TaskList';

const NAV_ITEMS = [{ title: 'Tasks', to: '/tasks', icon: <ListChecksIcon /> }] as const;

export function TasksPage() {
  const navigate = useNavigate();
  const me = useQuery(meQuery);
  const logout = useLogout();

  return (
    <DashboardLayout
      appName="Tasks"
      title="Tasks"
      navItems={NAV_ITEMS}
      sidebarFooter={
        <p className="truncate px-2 text-xs text-muted-foreground group-data-[collapsible=icon]:hidden">
          {me.data?.email}
        </p>
      }
      headerActions={
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={logout.isPending}
          onClick={() => {
            logout.mutate(undefined, { onSuccess: () => void navigate({ to: '/login' }) });
          }}
        >
          <LogOutIcon />
          Sign out
        </Button>
      }
    >
      {logout.error ? <ErrorAlert error={logout.error} /> : null}
      <CreateTaskForm />
      <TaskList />
    </DashboardLayout>
  );
}
