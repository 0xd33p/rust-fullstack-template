import { useNavigate } from '@tanstack/react-router';
import { useQuery } from '@tanstack/react-query';
import { meQuery, useLogout } from '@/features/auth';
import { ErrorAlert } from '@/shared/ui/ErrorAlert';
import { CreateTaskForm } from './CreateTaskForm';
import { TaskList } from './TaskList';

export function TasksPage() {
  const navigate = useNavigate();
  const me = useQuery(meQuery);
  const logout = useLogout();

  return (
    <main>
      <header>
        <h1>Tasks</h1>
        <span>{me.data?.email}</span>
        <button
          type="button"
          disabled={logout.isPending}
          onClick={() => {
            logout.mutate(undefined, { onSuccess: () => void navigate({ to: '/login' }) });
          }}
        >
          Sign out
        </button>
      </header>
      {logout.error ? <ErrorAlert error={logout.error} /> : null}
      <CreateTaskForm />
      <TaskList />
    </main>
  );
}
