import { AuthLayout } from '@/layouts';

import { useRegister } from '../hooks';
import { useCredentialsSubmit } from '../useCredentialsForm';
import { SignupForm } from './signup-form';

export function RegisterPage() {
  const formProps = useCredentialsSubmit(useRegister());
  return (
    <AuthLayout>
      <SignupForm {...formProps} />
    </AuthLayout>
  );
}
