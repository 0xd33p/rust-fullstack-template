import { z } from 'zod';

const fieldErrorSchema = z.object({ field: z.string(), code: z.string(), message: z.string() });

const problemSchema = z.object({
  type: z.string(),
  title: z.string(),
  status: z.number().int(),
  detail: z.string().optional(),
  code: z.string(),
  request_id: z.string().optional(),
  errors: z.array(fieldErrorSchema).default([]),
});

export type Problem = z.infer<typeof problemSchema>;
type FieldError = z.infer<typeof fieldErrorSchema>;

export class ApiError extends Error {
  readonly problem: Problem;

  constructor(problem: Problem) {
    super(`${problem.code}: ${problem.title}`);
    this.name = 'ApiError';
    this.problem = problem;
  }

  get status(): number {
    return this.problem.status;
  }
}

export class NetworkError extends Error {
  constructor(cause: unknown) {
    super('Network request failed', { cause });
    this.name = 'NetworkError';
  }
}

export function parseProblem(body: unknown, status: number): Problem {
  const parsed = problemSchema.safeParse(body);
  if (parsed.success) return parsed.data;
  return {
    type: 'urn:problem:client.unexpected_response',
    title: 'Unexpected server response',
    status,
    detail: `The server replied with HTTP ${String(status)} in an unrecognised format.`,
    code: 'client.unexpected_response',
    errors: [],
  };
}

export interface ErrorView {
  title: string;
  detail: string | undefined;
  requestId: string | undefined;
  fieldErrors: FieldError[];
}

export function describeError(error: unknown): ErrorView {
  if (error instanceof ApiError) {
    const { problem } = error;
    return {
      title: problem.title,
      detail: problem.detail,
      requestId: problem.request_id,
      fieldErrors: problem.errors,
    };
  }
  if (error instanceof NetworkError) {
    return {
      title: 'Cannot reach the server',
      detail: 'Check your connection and try again.',
      requestId: undefined,
      fieldErrors: [],
    };
  }
  return {
    title: 'Something went wrong',
    detail: 'An unexpected error occurred in the application.',
    requestId: undefined,
    fieldErrors: [],
  };
}
