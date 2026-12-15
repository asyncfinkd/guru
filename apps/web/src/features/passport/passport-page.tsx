import {
  type Category,
  type Continuum,
  type Product,
  type ProjectProfile,
  unwrap,
} from '@guru/api-client';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { Link, useLocation, useParams } from '@tanstack/react-router';
import {
  type FormEvent,
  type ReactNode,
  useRef,
  useState,
  useLayoutEffect,
  useEffect,
} from 'react';
import { useTranslation } from 'react-i18next';

import {
  Alert,
  Button,
  Card,
  SelectField,
  TextAreaField,
  TextField,
} from '../../components/ui';
import {
  api,
  catalogQuery,
  errorMessage,
  profileQuery,
  projectQuery,
} from '../../lib/api';
import {
  isConflict,
  isFieldError,
  orNull,
  type SaveState,
  useInvalidateProject,
  useSerial,
} from '../../lib/autosave';
import { Disclosure as RememberedDetails } from '../../components/disclosure';
import { fieldError } from '../starting-point/field-error';
import { reveal } from '../gates/sidebar-anchors';
import {
  type CatalogGroup,
  catalogGroups,
  memberships,
  toggleMembership,
} from './catalog-groups';
import { PassportMetricsSection } from './passport-metrics';
import { PassportSourcesSection } from './passport-sources';

const CONTINUUMS: Continuum[] = [
  'pure_product',
  'product_with_service',
  'hybrid',
  'service_with_product',
  'pure_service',
];

export function PassportPage() {
  const { t } = useTranslation();
  const { projectId } = useParams({
    from: '/authed/projects/$projectId/passport',
  });
  const hash = useLocation({ select: (location) => location.hash });
  useEffect(() => {
    if (hash === 'passport-source-direct') reveal({ id: hash });
  }, [hash, projectId]);
  return (
    <div className='flex max-w-3xl flex-col gap-8'>
      <h1 className='text-2xl font-semibold'>
        {t('startingPoint.passport.title')}
      </h1>
      <CompanySection projectId={projectId} />
      <AssortmentSection projectId={projectId} />
      <PassportSourcesSection projectId={projectId} />
      <PassportMetricsSection projectId={projectId} />
      <div>
        <Link
          to='/projects/$projectId/gates/$gateSlug'
          params={{ projectId, gateSlug: 'starting-point' }}
          className='inline-flex h-10 items-center rounded-lg border border-line bg-surface px-4 text-sm font-medium hover:bg-canvas'
        >
          {t('startingPoint.passport.openGate0')}
        </Link>
      </div>
    </div>
  );
}

// ---------- Компания ----------

function CompanySection({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const project = useQuery(projectQuery(projectId));
  const profile = useQuery(profileQuery(projectId));
  const [generation, setGeneration] = useState(0);
  const [conflict, setConflict] = useState(false);
  const error = project.error ?? profile.error;
  if (error) return <Alert>{errorMessage(error, t('errors.generic'))}</Alert>;
  if (!project.data || !profile.data) return null;
  return (
    <Card className='p-6'>
      <h2 className='mb-4 text-lg font-semibold'>
        {t('startingPoint.passport.company')}
      </h2>
      {conflict && (
        <div className='mb-4'>
          <Alert>{t('startingPoint.passport.conflict')}</Alert>
        </div>
      )}
      <CompanyForm
        key={generation}
        projectId={projectId}
        name={project.data.name}
        profile={profile.data}
        onEdit={() => setConflict(false)}
        onConflict={() => {
          setConflict(true);
          setGeneration((g) => g + 1);
        }}
      />
    </Card>
  );
}

type Facts = {
  name: string;
  niche: string;
  website: string;
  geography: string;
  description: string;
};

function CompanyForm({
  projectId,
  name,
  profile,
  onEdit,
  onConflict,
}: {
  projectId: string;
  name: string;
  profile: ProjectProfile;
  onEdit: () => void;
  onConflict: () => void;
}) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const initial: Facts = {
    name,
    niche: profile.niche ?? '',
    website: profile.website ?? '',
    geography: profile.geography ?? '',
    description: profile.description ?? '',
  };
  const [draft, setDraft] = useState<Facts>(initial);
  const saved = useRef<Facts>(initial);
  const [state, setState] = useState<SaveState>({ kind: 'idle' });

  const save = (key: keyof Facts) => {
    const snapshot = draft;
    if (snapshot[key] === saved.current[key]) return;
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        if (key === 'name') {
          const current = await queryClient.fetchQuery(projectQuery(projectId));
          const next = await unwrap(
            api.PATCH('/api/projects/{id}', {
              params: {
                path: { id: projectId },
                header: { 'If-Match': String(current.version) },
              },
              body: { name: snapshot.name },
            }),
          );
          queryClient.setQueryData(projectQuery(projectId).queryKey, next);
          saved.current = { ...saved.current, name: next.name };
        } else {
          const current =
            queryClient.getQueryData(profileQuery(projectId).queryKey) ??
            profile;
          const next = await unwrap(
            api.PUT('/api/projects/{id}/profile', {
              params: {
                path: { id: projectId },
                header: { 'If-Match': String(current.version) },
              },
              body: {
                niche: orNull(snapshot.niche),
                website: orNull(snapshot.website),
                geography: orNull(snapshot.geography),
                description: orNull(snapshot.description),
                timezone: current.timezone,
              },
            }),
          );
          queryClient.setQueryData(profileQuery(projectId).queryKey, next);
          saved.current = { ...snapshot, name: saved.current.name };
        }
        setState({ kind: 'saved' });
        void invalidate();
      } catch (error) {
        if (isConflict(error)) {
          await invalidate();
          onConflict();
        } else {
          setState({ kind: 'error', error });
        }
      }
    });
  };

  const error = state.kind === 'error' ? state.error : null;
  const field = (key: keyof Facts) => ({
    value: draft[key],
    error: fieldError(error, key),
    onChange: (e: { target: { value: string } }) => {
      onEdit();
      setDraft({ ...draft, [key]: e.target.value });
    },
    onBlur: () => save(key),
  });

  return (
    <div className='flex flex-col gap-4'>
      <TextField label={t('startingPoint.passport.name')} {...field('name')} />
      <TextField
        label={t('startingPoint.passport.niche')}
        {...field('niche')}
      />
      <TextField
        label={t('startingPoint.passport.website')}
        inputMode='url'
        autoComplete='url'
        {...field('website')}
      />
      <TextField
        label={t('startingPoint.passport.geography')}
        {...field('geography')}
      />
      <TextAreaField
        rows={2}
        label={t('startingPoint.passport.description')}
        {...field('description')}
      />
      <p role='status' className='text-sm text-ink-muted'>
        {state.kind === 'saving'
          ? t('startingPoint.passport.saving')
          : state.kind === 'saved'
            ? t('startingPoint.passport.saved')
            : t('startingPoint.passport.autosave')}
      </p>
      {!!error && !isFieldError(error) && (
        <div>
          <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
        </div>
      )}
    </div>
  );
}

// ---------- Ассортимент ----------

function AssortmentSection({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const catalog = useQuery(catalogQuery(projectId));
  const [creating, setCreating] = useState<'category' | 'product' | null>(null);
  if (catalog.isError)
    return <Alert>{errorMessage(catalog.error, t('errors.generic'))}</Alert>;
  if (!catalog.data) return null;
  const { categories, products } = catalog.data;
  const groups = catalogGroups(categories, products);
  const toggle = (kind: 'category' | 'product') =>
    setCreating(creating === kind ? null : kind);
  return (
    <Card className='p-6'>
      <h2 className='mb-4 text-lg font-semibold'>
        {t('startingPoint.catalog.title')}
      </h2>
      <div className='flex flex-wrap gap-2'>
        <Button
          variant='secondary'
          aria-expanded={creating === 'category'}
          onClick={() => toggle('category')}
        >
          {t('startingPoint.catalog.addCategory')}
        </Button>
        <Button
          variant='secondary'
          aria-expanded={creating === 'product'}
          onClick={() => toggle('product')}
        >
          {t('startingPoint.catalog.addProduct')}
        </Button>
      </div>
      {creating === 'category' && (
        <CreateCategoryForm
          projectId={projectId}
          onDone={() => setCreating(null)}
        />
      )}
      {creating === 'product' && (
        <CreateProductForm
          projectId={projectId}
          categories={categories}
          onDone={() => setCreating(null)}
        />
      )}
      {groups.length === 0 ? (
        <p className='mt-4 text-sm text-ink-muted'>
          {t('startingPoint.catalog.empty')}
        </p>
      ) : (
        <div className='mt-4 flex flex-col gap-2'>
          {groups.map((g) => (
            <CategoryGroup
              key={g.category?.id ?? ''}
              projectId={projectId}
              group={g}
              categories={categories}
            />
          ))}
        </div>
      )}
    </Card>
  );
}

function FormShell({
  onSubmit,
  children,
}: {
  onSubmit: (e: FormEvent) => void;
  children: ReactNode;
}) {
  return (
    <form
      onSubmit={onSubmit}
      noValidate
      className='mt-4 flex flex-col gap-3 rounded-lg border border-line p-4'
    >
      {children}
    </form>
  );
}

function CreateCategoryForm({
  projectId,
  onDone,
}: {
  projectId: string;
  onDone: () => void;
}) {
  const { t } = useTranslation();
  const invalidate = useInvalidateProject(projectId);
  const [name, setName] = useState('');
  const [error, setError] = useState<unknown>(null);
  const [pending, setPending] = useState(false);
  const submit = async (e: FormEvent) => {
    e.preventDefault();
    setPending(true);
    try {
      await unwrap(
        api.POST('/api/projects/{id}/categories', {
          params: { path: { id: projectId } },
          body: { name },
        }),
      );
      await invalidate();
      onDone();
    } catch (err) {
      setError(err);
    } finally {
      setPending(false);
    }
  };
  return (
    <FormShell onSubmit={submit}>
      <TextField
        label={t('startingPoint.catalog.categoryName')}
        value={name}
        required
        autoFocus
        error={fieldError(error, 'name')}
        onChange={(e) => setName(e.target.value)}
      />
      {!!error && !isFieldError(error) && (
        <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
      )}
      <div className='flex gap-2'>
        <Button type='submit' disabled={pending}>
          {t('startingPoint.catalog.createCategory')}
        </Button>
        <Button variant='ghost' onClick={onDone}>
          {t('startingPoint.catalog.cancel')}
        </Button>
      </div>
    </FormShell>
  );
}

function ContinuumSelect({
  value,
  onChange,
}: {
  value: Continuum | null;
  onChange: (v: Continuum | null) => void;
}) {
  const { t } = useTranslation();
  return (
    <SelectField
      label={t('startingPoint.catalog.continuum')}
      value={value ?? ''}
      onChange={(e) => onChange((e.target.value || null) as Continuum | null)}
    >
      <option value=''>{t('startingPoint.continuum.none')}</option>
      {CONTINUUMS.map((c) => (
        <option key={c} value={c}>
          {t(`startingPoint.continuum.${c}`)}
        </option>
      ))}
    </SelectField>
  );
}

function CreateProductForm({
  projectId,
  categories,
  onDone,
}: {
  projectId: string;
  categories: Category[];
  onDone: () => void;
}) {
  const { t } = useTranslation();
  const invalidate = useInvalidateProject(projectId);
  const [name, setName] = useState('');
  const [continuum, setContinuum] = useState<Continuum | null>(null);
  const [category, setCategory] = useState('');
  const [error, setError] = useState<unknown>(null);
  const [pending, setPending] = useState(false);
  const submit = async (e: FormEvent) => {
    e.preventDefault();
    setPending(true);
    try {
      await unwrap(
        api.POST('/api/projects/{id}/products', {
          params: { path: { id: projectId } },
          body: {
            name,
            continuum,
            primary_category_id: category || null,
            additional_category_ids: [],
          },
        }),
      );
      await invalidate();
      onDone();
    } catch (err) {
      setError(err);
    } finally {
      setPending(false);
    }
  };
  return (
    <FormShell onSubmit={submit}>
      <TextField
        label={t('startingPoint.catalog.productName')}
        value={name}
        required
        autoFocus
        error={fieldError(error, 'name')}
        onChange={(e) => setName(e.target.value)}
      />
      <ContinuumSelect value={continuum} onChange={setContinuum} />
      <SelectField
        label={t('startingPoint.catalog.category')}
        value={category}
        onChange={(e) => setCategory(e.target.value)}
      >
        <option value=''>{t('startingPoint.catalog.noCategory')}</option>
        {categories.map((c) => (
          <option key={c.id} value={c.id}>
            {c.name}
          </option>
        ))}
      </SelectField>
      {!!error && !isFieldError(error) && (
        <Alert>{errorMessage(error, t('errors.generic'))}</Alert>
      )}
      <div className='flex gap-2'>
        <Button type='submit' disabled={pending}>
          {t('startingPoint.catalog.createProduct')}
        </Button>
        <Button variant='ghost' onClick={onDone}>
          {t('startingPoint.catalog.cancel')}
        </Button>
      </div>
    </FormShell>
  );
}

const productAnchor = (id: string) => `passport-product-${id}`;

function openProduct(id: string) {
  const el = document.getElementById(productAnchor(id));
  if (!(el instanceof HTMLDetailsElement)) return;
  el.open = true;
  let parent = el.parentElement?.closest('details');
  while (parent) {
    parent.open = true;
    parent = parent.parentElement?.closest('details') ?? null;
  }
  el.scrollIntoView({ behavior: 'smooth', block: 'center' });
}

function CategoryGroup({
  projectId,
  group,
  categories,
}: {
  projectId: string;
  group: CatalogGroup;
  categories: Category[];
}) {
  const { t } = useTranslation();
  const name = group.category?.name ?? t('startingPoint.catalog.noCategory');
  return (
    <RememberedDetails
      preference={`category:${group.category?.id ?? 'uncategorized'}`}
      className='group rounded-lg border border-line'
    >
      <summary className='flex cursor-pointer items-baseline gap-3 px-4 py-3'>
        <strong className='text-sm'>{name}</strong>
        <span className='text-xs text-ink-muted'>
          {t('startingPoint.catalog.positions', { count: group.rows.length })}
        </span>
      </summary>
      <div className='flex flex-col gap-2 border-t border-line px-4 py-3'>
        {group.category && (
          <CategoryActions projectId={projectId} category={group.category} />
        )}
        {group.rows.map(({ product, primary }) =>
          primary ? (
            <ProductEntry
              key={product.id}
              projectId={projectId}
              product={product}
              categories={categories}
            />
          ) : (
            <div key={product.id}>
              <Button
                variant='ghost'
                className='!h-8 !px-2'
                onClick={() => openProduct(product.id)}
              >
                {product.name} ↗
              </Button>
            </div>
          ),
        )}
      </div>
    </RememberedDetails>
  );
}

function EntryActions({
  editing,
  onEdit,
  onDelete,
}: {
  editing: boolean;
  onEdit: () => void;
  onDelete: () => void;
}) {
  const { t } = useTranslation();
  return (
    <div className='flex gap-2'>
      <Button
        variant='secondary'
        className='!h-8'
        aria-expanded={editing}
        onClick={onEdit}
      >
        {t('startingPoint.catalog.edit')}
      </Button>
      <Button variant='ghost' className='!h-8' onClick={onDelete}>
        {t('startingPoint.catalog.delete')}
      </Button>
    </div>
  );
}

/** Edit forms save each field when it loses focus (or on change for selects and checkboxes). */
function useEntrySave(projectId: string) {
  const serial = useSerial();
  const invalidate = useInvalidateProject(projectId);
  const [state, setState] = useState<SaveState>({ kind: 'idle' });
  const run = (request: () => Promise<unknown>) => {
    setState({ kind: 'saving' });
    void serial(async () => {
      try {
        await request();
        setState({ kind: 'saved' });
      } catch (error) {
        setState({ kind: 'error', error });
      }
      await invalidate();
    });
  };
  return { state, run };
}

function SaveStatus({
  state,
  onClose,
}: {
  state: SaveState;
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const error = state.kind === 'error' ? state.error : null;
  return (
    <>
      {!!error && !isFieldError(error) && (
        <Alert>
          {isConflict(error)
            ? t('startingPoint.catalog.conflict')
            : errorMessage(error, t('errors.generic'))}
        </Alert>
      )}
      <div className='flex items-center gap-3'>
        <small role='status' className='text-ink-muted'>
          {state.kind === 'saving'
            ? t('startingPoint.passport.saving')
            : t('startingPoint.passport.autosave')}
        </small>
        <Button variant='ghost' className='!h-8' onClick={onClose}>
          {t('startingPoint.catalog.close')}
        </Button>
      </div>
    </>
  );
}

function CategoryActions({
  projectId,
  category,
}: {
  projectId: string;
  category: Category;
}) {
  const { t } = useTranslation();
  const [editing, setEditing] = useState(false);
  const [draftName, setDraftName] = useState<string>();
  const name = draftName ?? category.name;
  const { state, run } = useEntrySave(projectId);
  const invalidate = useInvalidateProject(projectId);
  const version = useRef(category.version);
  useLayoutEffect(() => {
    version.current = Math.max(version.current, category.version);
  }, [category.version]);

  const rename = () => {
    if (name === category.name) return;
    run(async () => {
      const next = await unwrap(
        api.PATCH('/api/projects/{id}/categories/{category_id}', {
          params: {
            path: { id: projectId, category_id: category.id },
            header: { 'If-Match': String(version.current) },
          },
          body: { name },
        }),
      );
      version.current = next.version;
      setDraftName((draft) => (draft === name ? undefined : draft));
    });
  };
  const remove = async () => {
    if (
      !window.confirm(
        t('startingPoint.catalog.deleteCategoryConfirm', {
          name: category.name,
        }),
      )
    )
      return;
    await api.DELETE('/api/projects/{id}/categories/{category_id}', {
      params: { path: { id: projectId, category_id: category.id } },
    });
    await invalidate();
  };
  return (
    <>
      <EntryActions
        editing={editing}
        onEdit={() => setEditing(!editing)}
        onDelete={() => void remove()}
      />
      {editing && (
        <div className='flex flex-col gap-3 rounded-lg border border-line p-3'>
          <TextField
            label={t('startingPoint.catalog.name')}
            value={name}
            error={fieldError(
              state.kind === 'error' ? state.error : null,
              'name',
            )}
            onChange={(e) => setDraftName(e.target.value)}
            onBlur={rename}
          />
          <SaveStatus state={state} onClose={() => setEditing(false)} />
        </div>
      )}
    </>
  );
}

function ProductEntry({
  projectId,
  product,
  categories,
}: {
  projectId: string;
  product: Product;
  categories: Category[];
}) {
  const { t } = useTranslation();
  const [editing, setEditing] = useState(false);
  const invalidate = useInvalidateProject(projectId);
  const remove = async () => {
    if (
      !window.confirm(
        t('startingPoint.catalog.deleteProductConfirm', { name: product.name }),
      )
    )
      return;
    await api.DELETE('/api/projects/{id}/products/{product_id}', {
      params: { path: { id: projectId, product_id: product.id } },
    });
    await invalidate();
  };
  return (
    <RememberedDetails
      id={productAnchor(product.id)}
      className='rounded-lg border border-line'
    >
      <summary className='cursor-pointer px-3 py-2 text-sm font-medium'>
        {product.name}
      </summary>
      <div className='flex flex-col gap-3 border-t border-line px-3 py-3'>
        <EntryActions
          editing={editing}
          onEdit={() => setEditing(!editing)}
          onDelete={() => void remove()}
        />
        {editing && (
          <ProductEditor
            projectId={projectId}
            product={product}
            categories={categories}
            onClose={() => setEditing(false)}
          />
        )}
      </div>
    </RememberedDetails>
  );
}

function ProductEditor({
  projectId,
  product,
  categories,
  onClose,
}: {
  projectId: string;
  product: Product;
  categories: Category[];
  onClose: () => void;
}) {
  const { t } = useTranslation();
  const [name, setName] = useState(product.name);
  const [description, setDescription] = useState(product.description ?? '');
  const { state, run } = useEntrySave(projectId);
  // The latest saved product; each save starts from it so fields saved one after another don't undo each other.
  const latest = useRef(product);
  useLayoutEffect(() => {
    if (product.version > latest.current.version) latest.current = product;
  }, [product]);
  // What the form shows: the latest product with not-yet-saved changes applied.
  const [shown, setShown] = useState(product);
  const view = product.version > shown.version ? product : shown;

  const save = (patch: Partial<Product>) => {
    setShown({ ...view, ...patch });
    run(async () => {
      const base = { ...latest.current, ...patch };
      latest.current = await unwrap(
        api.PATCH('/api/projects/{id}/products/{product_id}', {
          params: {
            path: { id: projectId, product_id: product.id },
            header: { 'If-Match': String(latest.current.version) },
          },
          body: {
            name: base.name,
            continuum: base.continuum,
            description: base.description,
            primary_category_id: base.primary_category_id,
            additional_category_ids: base.additional_category_ids,
          },
        }),
      );
    });
  };

  const error = state.kind === 'error' ? state.error : null;
  const checked = new Set(memberships(view));
  return (
    <div className='flex flex-col gap-3 rounded-lg border border-line p-3'>
      <TextField
        label={t('startingPoint.catalog.name')}
        value={name}
        error={fieldError(error, 'name')}
        onChange={(e) => setName(e.target.value)}
        onBlur={() => name !== latest.current.name && save({ name })}
      />
      <ContinuumSelect
        value={view.continuum ?? null}
        onChange={(continuum) => save({ continuum })}
      />
      <TextAreaField
        label={t('startingPoint.catalog.description')}
        rows={2}
        value={description}
        error={fieldError(error, 'description')}
        onChange={(e) => setDescription(e.target.value)}
        onBlur={() =>
          (orNull(description) ?? null) !==
            (latest.current.description ?? null) &&
          save({ description: orNull(description) })
        }
      />
      {categories.length > 0 && (
        <RememberedDetails preference='passport-page:ProductEditor'>
          <summary className='cursor-pointer text-sm font-medium'>
            {t('startingPoint.catalog.categories')}
            {checked.size ? ` · ${checked.size}` : ''}
          </summary>
          <div className='mt-2 flex flex-col gap-1.5'>
            {categories.map((c) => (
              <label key={c.id} className='flex items-center gap-2 text-sm'>
                <input
                  type='checkbox'
                  checked={checked.has(c.id)}
                  onChange={(e) =>
                    save(toggleMembership(view, c.id, e.target.checked))
                  }
                />
                <span>{c.name}</span>
              </label>
            ))}
          </div>
        </RememberedDetails>
      )}
      <SaveStatus state={state} onClose={onClose} />
    </div>
  );
}
