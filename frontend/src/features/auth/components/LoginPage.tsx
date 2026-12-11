import { Link, useNavigate } from '@tanstack/react-router';
import { AuthLayout } from '@/shared/layout';
import { useLogin } from '../hooks';
import { loginSchema } from '../schemas';
import { CredentialsForm } from './CredentialsForm';

export function LoginPage() {
  const navigate = useNavigate();
  const login = useLogin();
  return (
    <AuthLayout
      title="Welcome back"
      description="Sign in to manage your tasks"
      footer={
        <>
          No account?{' '}
          <Link to="/register" className="underline underline-offset-4">
            Create one
          </Link>
        </>
      }
    >
      <CredentialsForm
        schema={loginSchema}
        submitLabel="Sign in"
        passwordAutocomplete="current-password"
        pending={login.isPending}
        error={login.error}
        onSubmit={(values, { onError }) => {
          login.mutate(values, {
            onSuccess: () => void navigate({ to: '/tasks' }),
            onError,
          });
        }}
      />
    </AuthLayout>
  );
}
