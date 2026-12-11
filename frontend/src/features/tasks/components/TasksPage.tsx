import { useQuery } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';

import { meQuery, useLogout } from '@/features/auth';
import { DashboardLayout } from '@/layouts';
import { ErrorAlert } from '@/shared/components/ErrorAlert';

import { CreateTaskForm } from './CreateTaskForm';
import { TaskList } from './TaskList';

export function TasksPage() {
  const navigate = useNavigate();
  const me = useQuery(meQuery);
  const logout = useLogout();
  const email = me.data?.email ?? '';
  return (
    <DashboardLayout
      title="Tasks"
      user={{ name: email, email, avatar: '' }}
      loggingOut={logout.isPending}
      onLogout={() => {
        logout.mutate(undefined, { onSuccess: () => void navigate({ to: '/login' }) });
      }}
    >
      <div className="grid gap-4 px-4 lg:px-6">
        {logout.error ? <ErrorAlert error={logout.error} /> : null}
        <CreateTaskForm />
        <TaskList />
      </div>
    </DashboardLayout>
  );
}
