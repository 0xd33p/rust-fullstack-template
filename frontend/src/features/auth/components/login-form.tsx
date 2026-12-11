import { Link } from '@tanstack/react-router';

import { ErrorAlert } from '@/shared/components/ErrorAlert';
import { cn } from '@/shared/lib/utils';

import { Button } from '@/shared/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/shared/ui/card';
import { Field, FieldDescription, FieldError, FieldGroup, FieldLabel } from '@/shared/ui/field';
import { Input } from '@/shared/ui/input';
import { loginSchema } from '../schemas';
import { type CredentialsFormProps, useCredentialsForm } from '../useCredentialsForm';

export function LoginForm({
  className,
  pending,
  error,
  onSubmit,
  ...props
}: Omit<React.ComponentProps<'div'>, 'onSubmit'> & CredentialsFormProps) {
  const { register, errors, unmatched, submit } = useCredentialsForm(loginSchema, onSubmit);
  return (
    <div className={cn('flex flex-col gap-6', className)} {...props}>
      <Card>
        <CardHeader>
          <CardTitle>Login to your account</CardTitle>
          <CardDescription>Enter your email below to login to your account</CardDescription>
        </CardHeader>
        <CardContent>
          <form onSubmit={submit} noValidate>
            <FieldGroup>
              <Field>
                <FieldLabel htmlFor="email">Email</FieldLabel>
                <Input
                  id="email"
                  type="email"
                  placeholder="m@example.com"
                  autoComplete="email"
                  aria-invalid={!!errors.email}
                  {...register('email')}
                />
                <FieldError>{errors.email?.message}</FieldError>
              </Field>
              <Field>
                <div className="flex items-center">
                  <FieldLabel htmlFor="password">Password</FieldLabel>
                </div>
                <Input
                  id="password"
                  type="password"
                  autoComplete="current-password"
                  aria-invalid={!!errors.password}
                  {...register('password')}
                />
                <FieldError>{errors.password?.message}</FieldError>
              </Field>
              <Field>
                {error ? <ErrorAlert error={error} /> : null}
                {unmatched.map((message) => (
                  <FieldError key={message}>{message}</FieldError>
                ))}
                <Button type="submit" disabled={pending}>
                  {pending ? 'Please wait…' : 'Login'}
                </Button>
                <FieldDescription className="text-center">
                  Don&apos;t have an account? <Link to="/register">Sign up</Link>
                </FieldDescription>
              </Field>
            </FieldGroup>
          </form>
        </CardContent>
      </Card>
    </div>
  );
}
