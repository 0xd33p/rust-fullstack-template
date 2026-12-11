import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { http, HttpResponse } from 'msw';
import { describe, expect, it } from 'vitest';
import { renderWithRouter } from '@/test/render';
import { API, server } from '@/test/server';
import { useRegister } from '../hooks';
import { SignupForm } from './signup-form';

function RegisterHarness() {
  const register = useRegister();
  return (
    <SignupForm
      pending={register.isPending}
      error={register.error}
      onSubmit={(values, { onError }) => {
        register.mutate(values, { onError });
      }}
    />
  );
}

describe('SignupForm', () => {
  it('validates on the client before calling the server', async () => {
    const user = userEvent.setup();
    await renderWithRouter(<RegisterHarness />);
    await user.type(screen.getByLabelText('Email'), 'not-an-email');
    await user.type(screen.getByLabelText('Password'), 'short');
    await user.type(screen.getByLabelText('Confirm Password'), 'short');
    await user.click(screen.getByRole('button', { name: 'Create Account' }));
    expect(await screen.findByText('Enter a valid email address')).toBeInTheDocument();
    expect(screen.getByText('Use at least 12 characters')).toBeInTheDocument();
  });

  it('shows server field errors next to the field and the request id in the alert', async () => {
    server.use(
      http.post(`${API}/api/v1/auth/register`, () =>
        HttpResponse.json(
          {
            type: 'urn:problem:auth.email_taken',
            title: 'Conflict',
            status: 409,
            detail: 'An account with this email already exists.',
            code: 'auth.email_taken',
            request_id: 'req-42',
            errors: [{ field: 'email', code: 'taken', message: 'Email already registered' }],
          },
          { status: 409, headers: { 'content-type': 'application/problem+json' } },
        ),
      ),
    );
    const user = userEvent.setup();
    await renderWithRouter(<RegisterHarness />);
    await user.type(screen.getByLabelText('Email'), 'a@example.com');
    await user.type(screen.getByLabelText('Password'), 'correct horse battery');
    await user.type(screen.getByLabelText('Confirm Password'), 'correct horse battery');
    await user.click(screen.getByRole('button', { name: 'Create Account' }));

    expect(await screen.findByText('Email already registered')).toBeInTheDocument();
    const alerts = await screen.findAllByRole('alert');
    const alert = alerts.find((el) => el.textContent.includes('Reference'));
    expect(alert).toBeDefined();
    expect(alert).toHaveTextContent('An account with this email already exists.');
    expect(alert).toHaveTextContent('Reference: req-42');
  });

  it('reports a network failure instead of failing silently', async () => {
    server.use(http.post(`${API}/api/v1/auth/register`, () => HttpResponse.error()));
    const user = userEvent.setup();
    await renderWithRouter(<RegisterHarness />);
    await user.type(screen.getByLabelText('Email'), 'a@example.com');
    await user.type(screen.getByLabelText('Password'), 'correct horse battery');
    await user.type(screen.getByLabelText('Confirm Password'), 'correct horse battery');
    await user.click(screen.getByRole('button', { name: 'Create Account' }));
    await waitFor(() => {
      expect(screen.getByRole('alert')).toHaveTextContent('Cannot reach the server');
    });
  });
});
