import { ErrorAlert } from '@/shared/ui/ErrorAlert';
import { useTasks } from '../hooks';
import { TaskItem } from './TaskItem';

export function TaskList() {
  const query = useTasks();

  if (query.isPending) return <p>Loading tasks…</p>;
  if (query.data === undefined) {
    return (
      <div>
        <ErrorAlert error={query.error} />
        <button
          type="button"
          onClick={() => {
            void query.refetch();
          }}
        >
          Try again
        </button>
      </div>
    );
  }

  const tasks = query.data.pages.flatMap((p) => p.items);
  if (tasks.length === 0) return <p>No tasks yet. Add your first one above.</p>;

  return (
    <>
      <ul className="tasks">
        {tasks.map((t) => (
          <TaskItem key={t.id} task={t} />
        ))}
      </ul>
      {query.isError ? <ErrorAlert error={query.error} /> : null}
      {query.hasNextPage ? (
        <button
          type="button"
          disabled={query.isFetchingNextPage}
          onClick={() => {
            void query.fetchNextPage();
          }}
        >
          {query.isFetchingNextPage ? 'Loading…' : 'Load more'}
        </button>
      ) : null}
    </>
  );
}
