import { ErrorAlert } from '@/shared/ui/ErrorAlert';
import type { Task, TaskStatus } from '../api';
import { useDeleteTask, useUpdateTask } from '../hooks';

const STATUSES: readonly TaskStatus[] = ['todo', 'doing', 'done'];

export function TaskItem({ task }: { task: Task }) {
  const update = useUpdateTask();
  const remove = useDeleteTask();
  const busy = update.isPending || remove.isPending;

  return (
    <li>
      <span className={task.status === 'done' ? 'done' : undefined}>{task.title}</span>
      <select
        aria-label={`Status of ${task.title}`}
        value={task.status}
        disabled={busy}
        onChange={(e) => {
          update.mutate({
            id: task.id,
            version: task.version,
            status: e.target.value as TaskStatus,
          });
        }}
      >
        {STATUSES.map((s) => (
          <option key={s} value={s}>
            {s}
          </option>
        ))}
      </select>
      <button
        type="button"
        disabled={busy}
        onClick={() => {
          remove.mutate(task.id);
        }}
      >
        Delete
      </button>
      {update.error ? <ErrorAlert error={update.error} /> : null}
      {remove.error ? <ErrorAlert error={remove.error} /> : null}
    </li>
  );
}
