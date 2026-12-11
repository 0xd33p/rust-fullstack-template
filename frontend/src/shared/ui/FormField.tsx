import type { ComponentProps } from 'react';
import { useId } from 'react';
import { Field, FieldError, FieldLabel } from '@/shared/vendor/shadcn/ui/field';
import { Input } from '@/shared/vendor/shadcn/ui/input';

interface Props extends Omit<ComponentProps<'input'>, 'id' | 'aria-invalid'> {
  label: string;
  error: string | undefined;
}

export function FormField({ label, error, ...inputProps }: Props) {
  const id = useId();
  const errorId = `${id}-error`;
  return (
    <Field data-invalid={error ? true : undefined}>
      <FieldLabel htmlFor={id}>{label}</FieldLabel>
      <Input
        id={id}
        aria-invalid={error !== undefined}
        aria-describedby={error ? errorId : undefined}
        {...inputProps}
      />
      {error ? (
        <FieldError id={errorId} role="status">
          {error}
        </FieldError>
      ) : null}
    </Field>
  );
}
