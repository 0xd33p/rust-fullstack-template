import { useInfiniteQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import type { TaskPage } from './api';
import { createTask, deleteTask, listTasks, updateTask } from './api';

const TASKS_KEY = ['tasks'] as const;

export function useTasks() {
  return useInfiniteQuery({
    queryKey: TASKS_KEY,
    initialPageParam: undefined as string | undefined,
    queryFn: ({ pageParam }): Promise<TaskPage> => listTasks(pageParam),
    getNextPageParam: (last) => last.next_cursor,
  });
}

function useInvalidateOnSettled() {
  const queryClient = useQueryClient();
  return () => queryClient.invalidateQueries({ queryKey: TASKS_KEY });
}

export function useCreateTask() {
  const invalidate = useInvalidateOnSettled();
  return useMutation({ mutationFn: createTask, onSettled: invalidate });
}

export function useUpdateTask() {
  const invalidate = useInvalidateOnSettled();
  return useMutation({
    mutationFn: ({ id, ...body }: { id: string } & Parameters<typeof updateTask>[1]) =>
      updateTask(id, body),
    onSettled: invalidate,
  });
}

export function useDeleteTask() {
  const invalidate = useInvalidateOnSettled();
  return useMutation({ mutationFn: deleteTask, onSettled: invalidate });
}
