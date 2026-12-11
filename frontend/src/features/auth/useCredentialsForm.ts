import { zodResolver } from '@hookform/resolvers/zod';
import type { UseMutationResult } from '@tanstack/react-query';
import { useNavigate } from '@tanstack/react-router';
import { useState } from 'react';
import { useForm } from 'react-hook-form';
import type { z } from 'zod';
import { applyFieldErrors } from '@/shared/lib/applyFieldErrors';

interface Credentials {
  email: string;
  password: string;
}

export interface CredentialsFormProps<T extends Credentials = Credentials> {
  pending: boolean;
  error: unknown;
  onSubmit: (values: T, handlers: { onError: (error: unknown) => void }) => void;
}

export function useCredentialsForm<T extends Credentials>(
  schema: z.ZodType<T, T>,
  onSubmit: CredentialsFormProps<T>['onSubmit'],
) {
  const [unmatched, setUnmatched] = useState<string[]>([]);
  const form = useForm<T, unknown, T>({ resolver: zodResolver(schema) });
  const { setError } = form;

  const submit = form.handleSubmit((values) => {
    setUnmatched([]);
    onSubmit(values, {
      onError: (error) => {
        setUnmatched(applyFieldErrors<T>(error, ['email', 'password'] as never, setError));
      },
    });
  });

  return {
    register: form.register,
    errors: form.formState.errors,
    unmatched,
    submit: (event: React.SyntheticEvent<HTMLFormElement>) => {
      void submit(event);
    },
  };
}

export function useCredentialsSubmit<T extends Credentials>(
  mutation: UseMutationResult<unknown, unknown, Credentials>,
): CredentialsFormProps<T> {
  const navigate = useNavigate();
  return {
    pending: mutation.isPending,
    error: mutation.error,
    onSubmit: ({ email, password }, { onError }) => {
      mutation.mutate(
        { email, password },
        { onSuccess: () => void navigate({ to: '/tasks' }), onError },
      );
    },
  };
}
