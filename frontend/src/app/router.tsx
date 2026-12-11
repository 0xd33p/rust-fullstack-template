import type { QueryClient } from '@tanstack/react-query';
import {
  createRootRouteWithContext,
  createRoute,
  createRouter,
  Outlet,
  redirect,
} from '@tanstack/react-router';
import { LoginPage, meQuery, RegisterPage } from '@/features/auth';
import { TasksPage } from '@/features/tasks';
import { ErrorAlert } from '@/shared/components/ErrorAlert';

interface RouterContext {
  queryClient: QueryClient;
}

const rootRoute = createRootRouteWithContext<RouterContext>()({ component: Outlet });

const indexRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/',
  beforeLoad: () => {
    // eslint-disable-next-line @typescript-eslint/only-throw-error -- TanStack Router redirects are thrown by design
    throw redirect({ to: '/tasks' });
  },
});

async function redirectIfSignedIn(queryClient: QueryClient) {
  const me = await queryClient.query({ ...meQuery, staleTime: 'static' });
  if (me) {
    // eslint-disable-next-line @typescript-eslint/only-throw-error -- see above
    throw redirect({ to: '/tasks' });
  }
}

const loginRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/login',
  beforeLoad: ({ context }) => redirectIfSignedIn(context.queryClient),
  component: LoginPage,
});

const registerRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/register',
  beforeLoad: ({ context }) => redirectIfSignedIn(context.queryClient),
  component: RegisterPage,
});

const tasksRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/tasks',
  beforeLoad: async ({ context }) => {
    const me = await context.queryClient.query({ ...meQuery, staleTime: 'static' });
    if (!me) {
      // eslint-disable-next-line @typescript-eslint/only-throw-error -- see above
      throw redirect({ to: '/login' });
    }
  },
  component: TasksPage,
});

const routeTree = rootRoute.addChildren([indexRoute, loginRoute, registerRoute, tasksRoute]);

export function createAppRouter(queryClient: QueryClient) {
  return createRouter({
    routeTree,
    context: { queryClient },
    defaultErrorComponent: ({ error }) => (
      <main className="mx-auto grid max-w-xl gap-4 p-6">
        <h1 className="text-xl font-semibold">Something went wrong</h1>
        <ErrorAlert error={error} />
      </main>
    ),
  });
}

declare module '@tanstack/react-router' {
  interface Register {
    router: ReturnType<typeof createAppRouter>;
  }
}
