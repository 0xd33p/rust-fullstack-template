import { zodResolver } from '@hookform/resolvers/zod';
import { useForm } from 'react-hook-form';
import { applyFieldErrors } from '@/shared/ui/applyFieldErrors';
import { ErrorAlert } from '@/shared/ui/ErrorAlert';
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
    >
      <label>
        New task
        <input type="text" aria-invalid={!!errors.title} {...register('title')} />
        {errors.title ? <span className="field-error">{errors.title.message}</span> : null}
      </label>
      {create.error ? <ErrorAlert error={create.error} /> : null}
      <button type="submit" disabled={create.isPending}>
        Add task
      </button>
    </form>
  );
}
