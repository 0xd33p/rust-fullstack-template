import type { components } from '@/shared/api/schema';
import { api, request, requestEmpty } from '@/shared/api/client';

export type Task = components['schemas']['TaskResponse'];
export type TaskStatus = components['schemas']['TaskStatus'];
export type TaskPage = components['schemas']['TaskListResponse'];

export function listTasks(cursor: string | undefined): Promise<TaskPage> {
  return request(
    api.GET('/api/v1/tasks', { params: { query: cursor === undefined ? {} : { cursor } } }),
  );
}

export function createTask(title: string): Promise<Task> {
  return request(api.POST('/api/v1/tasks', { body: { title } }));
}

export function updateTask(
  id: string,
  body: components['schemas']['UpdateTaskRequest'],
): Promise<Task> {
  return request(api.PATCH('/api/v1/tasks/{id}', { params: { path: { id } }, body }));
}

export function deleteTask(id: string): Promise<void> {
  return requestEmpty(api.DELETE('/api/v1/tasks/{id}', { params: { path: { id } } }));
}
