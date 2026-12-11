import { Link, useNavigate } from '@tanstack/react-router';
import { useRegister } from '../hooks';
import { registerSchema } from '../schemas';
import { CredentialsForm } from './CredentialsForm';

export function RegisterPage() {
  const navigate = useNavigate();
  const register = useRegister();
  return (
    <main>
      <h1>Create account</h1>
      <CredentialsForm
        schema={registerSchema}
        submitLabel="Create account"
        passwordAutocomplete="new-password"
        pending={register.isPending}
        error={register.error}
        onSubmit={(values, { onError }) => {
          register.mutate(values, {
            onSuccess: () => void navigate({ to: '/tasks' }),
            onError,
          });
        }}
      />
      <p>
        Already registered? <Link to="/login">Sign in</Link>
      </p>
    </main>
  );
}
