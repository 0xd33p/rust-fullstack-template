import { zodResolver } from '@hookform/resolvers/zod';
import { useState } from 'react';
import { useForm } from 'react-hook-form';
import type { z } from 'zod';
import { applyFieldErrors } from '@/shared/ui/applyFieldErrors';
import { ErrorAlert } from '@/shared/ui/ErrorAlert';
import { FormField } from '@/shared/ui/FormField';
import { Button } from '@/shared/vendor/shadcn/ui/button';
import { FieldGroup } from '@/shared/vendor/shadcn/ui/field';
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
      <FieldGroup>
        <FormField
          label="Email"
          type="email"
          autoComplete="email"
          error={errors.email?.message}
          {...register('email')}
        />
        <FormField
          label="Password"
          type="password"
          autoComplete={passwordAutocomplete}
          error={errors.password?.message}
          {...register('password')}
        />
        {error ? <ErrorAlert error={error} /> : null}
        {unmatched.map((m) => (
          <p key={m} className="text-sm text-destructive">
            {m}
          </p>
        ))}
        <Button type="submit" disabled={pending}>
          {pending ? 'Please wait…' : submitLabel}
        </Button>
      </FieldGroup>
    </form>
  );
}
