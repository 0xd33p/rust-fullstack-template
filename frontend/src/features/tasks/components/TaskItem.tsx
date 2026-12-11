import { ErrorAlert } from '@/shared/ui/ErrorAlert';
import { Button } from '@/shared/vendor/shadcn/ui/button';
import { Card, CardContent } from '@/shared/vendor/shadcn/ui/card';
import { NativeSelect, NativeSelectOption } from '@/shared/vendor/shadcn/ui/native-select';
import type { Task, TaskStatus } from '../api';
import { useDeleteTask, useUpdateTask } from '../hooks';

const STATUSES: readonly TaskStatus[] = ['todo', 'doing', 'done'];

export function TaskItem({ task }: { task: Task }) {
  const update = useUpdateTask();
  const remove = useDeleteTask();
  const busy = update.isPending || remove.isPending;

  return (
    <li>
      <Card size="sm">
        <CardContent className="grid gap-3">
          <div className="flex items-center gap-2">
            <span
              className={
                task.status === 'done'
                  ? 'flex-1 text-muted-foreground line-through'
                  : 'flex-1 font-medium'
              }
            >
              {task.title}
            </span>
            <NativeSelect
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
                <NativeSelectOption key={s} value={s}>
                  {s}
                </NativeSelectOption>
              ))}
            </NativeSelect>
            <Button
              type="button"
              variant="destructive"
              size="sm"
              disabled={busy}
              onClick={() => {
                remove.mutate(task.id);
              }}
            >
              Delete
            </Button>
          </div>
          {update.error ? <ErrorAlert error={update.error} /> : null}
          {remove.error ? <ErrorAlert error={remove.error} /> : null}
        </CardContent>
      </Card>
    </li>
  );
}
