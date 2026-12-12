import type { QueryClient } from '@tanstack/react-query';
import {
  type RouterHistory,
  Outlet,
  createRootRouteWithContext,
  createRoute,
  createRouter,
  lazyRouteComponent,
  redirect,
} from '@tanstack/react-router';

import { isUnauthenticated, meQuery } from './lib/api';
import { LoginPage, RegisterPage } from './routes/auth-pages';
import { ProjectLayout } from './routes/project-layout';
import { ProjectsPage } from './routes/projects-page';
import i18n from './i18n';

interface RouterContext {
  queryClient: QueryClient;
}

const rootRoute = createRootRouteWithContext<RouterContext>()({
  component: Outlet,
  notFoundComponent: () => (
    <p className='p-10 text-ink-muted'>{i18n.t('errors.notFound')}</p>
  ),
});

const loginRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/login',
  validateSearch: (search: Record<string, unknown>): { redirect?: string } =>
    typeof search.redirect === 'string' ? { redirect: search.redirect } : {},
  component: function Login() {
    const { redirect: to } = loginRoute.useSearch();
    return <LoginPage redirectTo={to} />;
  },
});

const registerRoute = createRoute({
  getParentRoute: () => rootRoute,
  path: '/register',
  component: RegisterPage,
});

/** Everything below requires a session; 401 sends the user to /login and back afterwards. */
const authedRoute = createRoute({
  getParentRoute: () => rootRoute,
  id: 'authed',
  beforeLoad: async ({ context, location }) => {
    try {
      await context.queryClient.ensureQueryData(meQuery);
    } catch (err) {
      if (isUnauthenticated(err)) {
        throw redirect({ to: '/login', search: { redirect: location.href } });
      }
      throw err;
    }
  },
  component: Outlet,
});

const projectsRoute = createRoute({
  getParentRoute: () => authedRoute,
  path: '/',
  component: ProjectsPage,
});

const projectRoute = createRoute({
  getParentRoute: () => authedRoute,
  path: '/projects/$projectId',
  component: ProjectLayout,
});

const projectIndexRoute = createRoute({
  getParentRoute: () => projectRoute,
  path: '/',
  beforeLoad: ({ params }) => {
    throw redirect({
      to: '/projects/$projectId/gates/$gateSlug',
      params: { projectId: params.projectId, gateSlug: 'starting-point' },
    });
  },
});

const gateRoute = createRoute({
  getParentRoute: () => projectRoute,
  path: '/gates/$gateSlug',
  component: lazyRouteComponent(() => import('./routes/gate-page'), 'GatePage'),
});

const passportRoute = createRoute({
  getParentRoute: () => projectRoute,
  path: '/passport',
  component: lazyRouteComponent(
    () => import('./features/passport/passport-page'),
    'PassportPage',
  ),
});

const routeTree = rootRoute.addChildren([
  loginRoute,
  registerRoute,
  authedRoute.addChildren([
    projectsRoute,
    projectRoute.addChildren([projectIndexRoute, passportRoute, gateRoute]),
  ]),
]);

export function makeRouter(queryClient: QueryClient, history?: RouterHistory) {
  return createRouter({
    routeTree,
    context: { queryClient },
    defaultPreload: 'intent',
    ...(history ? { history } : {}),
  });
}

declare module '@tanstack/react-router' {
  interface Register {
    router: ReturnType<typeof makeRouter>;
  }
}
