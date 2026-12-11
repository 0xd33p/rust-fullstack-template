import { AuthLayout } from '@/layouts';

import { useLogin } from '../hooks';
import { useCredentialsSubmit } from '../useCredentialsForm';
import { LoginForm } from './login-form';

export function LoginPage() {
  const formProps = useCredentialsSubmit(useLogin());
  return (
    <AuthLayout>
      <LoginForm {...formProps} />
    </AuthLayout>
  );
}
