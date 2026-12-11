import { zodResolver } from '@hookform/resolvers/zod';
import { useState } from 'react';
import { useForm } from 'react-hook-form';
import type { z } from 'zod';
import { applyFieldErrors } from '@/shared/ui/applyFieldErrors';
import { ErrorAlert } from '@/shared/ui/ErrorAlert';
import type { loginSchema, registerSchema } from '../schemas';

type Schema = typeof loginSchema | typeof registerSchema;
type Values = z.infer<typeof loginSchema>;

interface Props {
  schema: Schema;
  submitLabel: string;
  passwordAutocomplete: 'current-password' | 'new-password';
  onSubmit: (values: Values, handlers: { onError: (error: unknown) => void }) => void;
  pending: boolean;
  error: unknown;
}

export function CredentialsForm({
  schema,
  submitLabel,
  passwordAutocomplete,
  onSubmit,
  pending,
  error,
}: Props) {
  const [unmatched, setUnmatched] = useState<string[]>([]);
  const {
    register,
    handleSubmit,
    setError,
    formState: { errors },
  } = useForm<Values>({ resolver: zodResolver(schema) });

  const submit = (values: Values) => {
    setUnmatched([]);
    onSubmit(values, {
      onError: (e) => {
        setUnmatched(applyFieldErrors<Values>(e, ['email', 'password'], setError));
      },
    });
  };

  return (
    <form onSubmit={(e) => void handleSubmit(submit)(e)} noValidate>
      <label>
        Email
        <input
          type="email"
          autoComplete="email"
          aria-invalid={!!errors.email}
          {...register('email')}
        />
        {errors.email ? <span className="field-error">{errors.email.message}</span> : null}
      </label>
      <label>
        Password
        <input
          type="password"
          autoComplete={passwordAutocomplete}
          aria-invalid={!!errors.password}
          {...register('password')}
        />
        {errors.password ? <span className="field-error">{errors.password.message}</span> : null}
      </label>
      {error ? <ErrorAlert error={error} /> : null}
      {unmatched.map((m) => (
        <p key={m} className="field-error">
          {m}
        </p>
      ))}
      <button type="submit" disabled={pending}>
        {pending ? 'Please wait…' : submitLabel}
      </button>
    </form>
  );
}
