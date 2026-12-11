import type { components } from '@/shared/api/schema';
import { api, request, requestEmpty } from '@/shared/api/client';
import { ApiError } from '@/shared/api/problem';

export type User = components['schemas']['UserResponse'];

export function register(body: components['schemas']['RegisterRequest']): Promise<User> {
  return request(api.POST('/api/v1/auth/register', { body }));
}

export function login(body: components['schemas']['LoginRequest']): Promise<User> {
  return request(api.POST('/api/v1/auth/login', { body }));
}

export function logout(): Promise<void> {
  return requestEmpty(api.POST('/api/v1/auth/logout'));
}

export async function fetchMe(): Promise<User | null> {
  try {
    return await request(api.GET('/api/v1/auth/me'));
  } catch (error) {
    if (error instanceof ApiError && error.status === 401) return null;
    throw error;
  }
}
