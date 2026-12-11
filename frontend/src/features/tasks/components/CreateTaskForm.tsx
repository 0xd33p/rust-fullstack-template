import { zodResolver } from '@hookform/resolvers/zod';
import { useForm } from 'react-hook-form';
import { applyFieldErrors } from '@/shared/lib/applyFieldErrors';
import { ErrorAlert } from '@/shared/components/ErrorAlert';
import { FormField } from '@/shared/components/FormField';
import { Button } from '@/shared/ui/button';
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
      <FormField
        label="New task"
        type="text"
        error={errors.title?.message}
        {...register('title')}
      />
      {create.error ? <ErrorAlert error={create.error} /> : null}
      <Button type="submit" disabled={create.isPending}>
        Add task
      </Button>
    </form>
  );
}
