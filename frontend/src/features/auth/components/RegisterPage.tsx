import { Link, useNavigate } from '@tanstack/react-router';
import { AuthLayout } from '@/shared/layout';
import { useRegister } from '../hooks';
import { registerSchema } from '../schemas';
import { CredentialsForm } from './CredentialsForm';

export function RegisterPage() {
  const navigate = useNavigate();
  const register = useRegister();
  return (
    <AuthLayout
      title="Create your account"
      description="Use your email and a strong password"
      footer={
        <>
          Already registered?{' '}
          <Link to="/login" className="underline underline-offset-4">
            Sign in
          </Link>
        </>
      }
    >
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
    </AuthLayout>
  );
}
