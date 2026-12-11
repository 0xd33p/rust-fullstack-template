import { ErrorAlert } from '@/shared/ui/ErrorAlert';
import { Button } from '@/shared/vendor/shadcn/ui/button';
import { useTasks } from '../hooks';
import { TaskItem } from './TaskItem';

export function TaskList() {
  const query = useTasks();

  if (query.isPending) return <p className="text-sm text-muted-foreground">Loading tasks…</p>;
  if (query.data === undefined) {
    return (
      <div className="grid gap-3">
        <ErrorAlert error={query.error} />
        <Button
          type="button"
          variant="outline"
          onClick={() => {
            void query.refetch();
          }}
        >
          Try again
        </Button>
      </div>
    );
  }

  const tasks = query.data.pages.flatMap((p) => p.items);
  if (tasks.length === 0)
    return <p className="text-sm text-muted-foreground">No tasks yet. Add your first one above.</p>;

  return (
    <>
      <ul className="grid gap-2">
        {tasks.map((t) => (
          <TaskItem key={t.id} task={t} />
        ))}
      </ul>
      {query.isError ? <ErrorAlert error={query.error} /> : null}
      {query.hasNextPage ? (
        <Button
          type="button"
          variant="outline"
          disabled={query.isFetchingNextPage}
          onClick={() => {
            void query.fetchNextPage();
          }}
        >
          {query.isFetchingNextPage ? 'Loading…' : 'Load more'}
        </Button>
      ) : null}
    </>
  );
}
