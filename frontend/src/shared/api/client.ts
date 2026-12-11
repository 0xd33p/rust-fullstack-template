import type { paths } from '@/shared/api/schema';
import createClient from 'openapi-fetch';
import { env } from '../env';
import { ApiError, NetworkError, parseProblem } from './problem';

export const api = createClient<paths>({
  baseUrl: env.VITE_API_URL,
  credentials: 'include',
  fetch: (request) => globalThis.fetch(request),
});

interface Result<T> {
  data?: T | undefined;
  error?: unknown;
  response: Response;
}

async function settle<T>(promise: Promise<Result<T>>): Promise<Result<T>> {
  let result: Result<T>;
  try {
    result = await promise;
  } catch (cause) {
    throw new NetworkError(cause);
  }
  if (!result.response.ok) {
    throw new ApiError(parseProblem(result.error, result.response.status));
  }
  return result;
}

export async function request<T>(promise: Promise<Result<T>>): Promise<T> {
  const { data, response } = await settle(promise);
  if (data === undefined) {
    throw new ApiError(parseProblem(undefined, response.status));
  }
  return data;
}

export async function requestEmpty(promise: Promise<Result<unknown>>): Promise<void> {
  await settle(promise);
}
