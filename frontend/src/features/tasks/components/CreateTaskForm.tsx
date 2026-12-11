import { zodResolver } from '@hookform/resolvers/zod';
import { useForm } from 'react-hook-form';
import { applyFieldErrors } from '@/shared/lib/applyFieldErrors';
import { ErrorAlert } from '@/shared/components/ErrorAlert';
import { Button } from '@/shared/ui/button';
import { Field, FieldError, FieldLabel } from '@/shared/ui/field';
import { Input } from '@/shared/ui/input';
import { useCreateTask } from '../hooks';
import type { CreateTaskValues } from '../schemas';
import { createTaskSchema } from '../schemas';

export function CreateTaskForm() {
  const create = useCreateTask();
  const {
    register,
    handleSubmit,
    reset,
    setError,
    formState: { errors },
  } = useForm<CreateTaskValues>({ resolver: zodResolver(createTaskSchema) });

  return (
    <form
      onSubmit={(e) =>
        void handleSubmit((values) => {
          create.mutate(values.title, {
            onSuccess: () => {
              reset();
            },
            onError: (error) => {
              applyFieldErrors<CreateTaskValues>(error, ['title'], setError);
            },
          });
        })(e)
      }
      noValidate
      className="grid gap-3"
    >
      <Field>
        <FieldLabel htmlFor="new-task">New task</FieldLabel>
        <Input id="new-task" type="text" aria-invalid={!!errors.title} {...register('title')} />
        <FieldError>{errors.title?.message}</FieldError>
      </Field>
      {create.error ? <ErrorAlert error={create.error} /> : null}
      <Button type="submit" disabled={create.isPending}>
        Add task
      </Button>
    </form>
  );
}
