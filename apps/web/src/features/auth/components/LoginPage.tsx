import { Link, useNavigate } from '@tanstack/react-router';
import { useLogin } from '../hooks';
import { loginSchema } from '../schemas';
import { CredentialsForm } from './CredentialsForm';

export function LoginPage() {
  const navigate = useNavigate();
  const login = useLogin();
  return (
    <main>
      <h1>Sign in</h1>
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
      <p>
        No account? <Link to="/register">Create one</Link>
      </p>
    </main>
  );
}
