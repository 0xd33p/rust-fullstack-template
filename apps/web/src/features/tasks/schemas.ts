import { z } from 'zod';

export const createTaskSchema = z.object({
  title: z.string().trim().min(1, 'Title is required').max(200, 'Use at most 200 characters'),
});

export type CreateTaskValues = z.infer<typeof createTaskSchema>;
