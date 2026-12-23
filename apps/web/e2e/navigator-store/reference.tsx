import { createRoot } from 'react-dom/client';
import {
  canOpen,
  editForm,
  type FormState,
  type NavigatorState,
  rememberCompanyStep,
  rememberProductStep,
  routeKey,
  updateNavigator,
  useNavigatorState,
} from '../../src/features/navigator/navigator-store';

function State({ project, id }: { project: string; id: string }) {
  const state = useNavigatorState(project);
  return <pre id={id}>{JSON.stringify(state)}</pre>;
}

function rendered(project: string): NavigatorState {
  return JSON.parse(
    document.getElementById(project === 'project-a' ? 'primary' : 'other')!
      .textContent!,
  ) as NavigatorState;
}

Object.assign(window, {
  navigatorReference: {
    edit: (project: string, change: Partial<FormState>) =>
      updateNavigator(project, (state) => ({
        ...state,
        form: editForm(state.form, change),
      })),
    canOpen: (project: string, products: string[]) =>
      canOpen(rendered(project).form, products),
    // Reproduce the actual GoalForm submit action while importing the
    // application's unmodified validation, state and persistence functions.
    openRoute: (project: string, products: string[]) =>
      updateNavigator(project, (state) => {
        const { form } = state;
        if (!canOpen(form, products) || !form.goal || !form.level) return state;
        return {
          ...state,
          view: 'route',
          active: {
            goal: form.goal,
            level: form.level,
            productId: form.level === 'product' ? form.productId : null,
          },
        };
      }),
    rememberCompany: rememberCompanyStep,
    rememberProduct: rememberProductStep,
    setViewed: (project: string, index: number) =>
      updateNavigator(project, (state) =>
        state.active
          ? {
              ...state,
              viewed: { ...state.viewed, [routeKey(state.active)]: index },
            }
          : state,
      ),
    setQuickProduct: (project: string, product: string) =>
      updateNavigator(project, (state) => ({
        ...state,
        view: 'product',
        quickProductId: product,
      })),
  },
});

createRoot(document.getElementById('root')!).render(
  <>
    <State project='project-a' id='primary' />
    <State project='project-a' id='mirror' />
    <State project='project-b' id='other' />
  </>,
);
