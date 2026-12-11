import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { http, HttpResponse } from 'msw';
import { describe, expect, it } from 'vitest';
import { renderWithClient } from '@/test/render';
import { API, server } from '@/test/server';
import { TaskList } from './TaskList';

const task = (over: Record<string, unknown> = {}) => ({
  id: '0195f0a0-0000-7000-8000-000000000001',
  title: 'Write docs',
  description: '',
  status: 'todo',
  version: 1,
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
  ...over,
});

const problem = (status: number, code: string, detail: string) =>
  HttpResponse.json(
    {
      type: `urn:problem:${code}`,
      title: 'Problem',
      status,
      detail,
      code,
      request_id: 'req-9',
      errors: [],
    },
    { status, headers: { 'content-type': 'application/problem+json' } },
  );

describe('TaskList', () => {
  it('renders tasks', async () => {
    server.use(http.get(`${API}/api/v1/tasks`, () => HttpResponse.json({ items: [task()] })));
    renderWithClient(<TaskList />);
    expect(await screen.findByText('Write docs')).toBeInTheDocument();
  });

  it('shows an empty state', async () => {
    server.use(http.get(`${API}/api/v1/tasks`, () => HttpResponse.json({ items: [] })));
    renderWithClient(<TaskList />);
    expect(await screen.findByText(/No tasks yet/)).toBeInTheDocument();
  });

  it('shows the server error with a retry instead of an empty list', async () => {
    server.use(http.get(`${API}/api/v1/tasks`, () => problem(500, 'internal', 'boom')));
    renderWithClient(<TaskList />);
    expect(await screen.findByRole('alert')).toHaveTextContent('Reference: req-9');
    expect(screen.getByRole('button', { name: 'Try again' })).toBeInTheDocument();
  });

  it('surfaces a 409 version conflict and refreshes the list', async () => {
    let listCalls = 0;
    server.use(
      http.get(`${API}/api/v1/tasks`, () => {
        listCalls += 1;
        return HttpResponse.json({ items: [task({ version: listCalls })] });
      }),
      http.patch(`${API}/api/v1/tasks/:id`, () =>
        problem(409, 'task.version_conflict', 'The task changed since you loaded it.'),
      ),
    );
    const user = userEvent.setup();
    renderWithClient(<TaskList />);
    await user.selectOptions(await screen.findByLabelText('Status of Write docs'), 'done');
    expect(await screen.findByRole('alert')).toHaveTextContent(
      'The task changed since you loaded it.',
    );
    expect(listCalls).toBeGreaterThanOrEqual(2);
  });
});
