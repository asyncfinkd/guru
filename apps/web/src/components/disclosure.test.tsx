import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, it } from 'vitest';

import {
  Disclosure,
  DisclosureScope,
  ProjectDisclosureScope,
} from './disclosure';

function Fixture({
  user = 'luka',
  project = 'goat',
  page = 'traffic',
  product = 'product-one',
  reversed = false,
}: {
  user?: string;
  project?: string;
  page?: string;
  product?: string;
  reversed?: boolean;
}) {
  const hints = reversed ? ['Second', 'First'] : ['First', 'Second'];
  return (
    <ProjectDisclosureScope userId={user} projectId={project}>
      <DisclosureScope name={page}>
        <Disclosure id='company'>
          <summary>Company</summary>
          <p>Company details</p>
        </Disclosure>
        <DisclosureScope name={product}>
          <Disclosure id='product' open>
            <summary>Product</summary>
            {hints.map((id) => (
              <Disclosure key={id} id={id} open>
                <summary>{id}</summary>
                <p>{id} details</p>
              </Disclosure>
            ))}
          </Disclosure>
        </DisclosureScope>
      </DisclosureScope>
    </ProjectDisclosureScope>
  );
}

function block(name: string) {
  return screen.getByText(name).closest('details')!;
}

async function click(name: string, value: boolean, savedKey: string) {
  fireEvent.click(screen.getByText(name));
  await waitFor(() => {
    expect(block(name).open).toBe(value);
    expect(localStorage.getItem(savedKey)).toBe(String(value));
  });
}

const key = (scope: string) =>
  `guru:disclosure:["luka","goat"]/traffic/${scope}`;

it('restores a fully collapsed product, even where defaults are open', async () => {
  const view = render(<Fixture />);
  await click('First', false, key('product-one/product/First'));
  await click('Second', false, key('product-one/product/Second'));
  await click('Product', false, key('product-one/product'));
  view.unmount();

  render(<Fixture />);
  expect(block('Product').open).toBe(false);
  expect(block('First').open).toBe(false);
  expect(block('Second').open).toBe(false);
});

it('keeps mixed choices by identity across reordering and scope changes', async () => {
  const view = render(<Fixture product='product-two' />);
  await click('Company', true, key('company'));
  await click('First', false, key('product-two/product/First'));

  view.rerender(<Fixture product='product-three' />);
  expect(block('Company').open).toBe(true);
  expect(block('First').open).toBe(true);

  view.rerender(<Fixture product='product-two' reversed />);
  expect(block('First').open).toBe(false);
  expect(block('Second').open).toBe(true);

  view.rerender(<Fixture product='product-two' page='implementation' />);
  expect(block('Company').open).toBe(false);
  expect(block('First').open).toBe(true);
  view.rerender(<Fixture product='product-two' user='nika' />);
  expect(block('Company').open).toBe(false);
  expect(block('First').open).toBe(true);
  view.rerender(<Fixture product='product-two' project='other' />);
  expect(block('Company').open).toBe(false);
  expect(block('First').open).toBe(true);
});

it('allows a link to reveal a card without persisting the temporary layout', async () => {
  const view = render(<Fixture product='linked-product' />);
  const companyWasOpen = block('Company').open;
  await click('First', false, key('linked-product/product/First'));
  await click('Product', false, key('linked-product/product'));
  block('Product').open = true;
  block('First').open = true;
  await new Promise((resolve) => setTimeout(resolve, 0));
  expect(localStorage.getItem(key('linked-product/product'))).toBe('false');
  expect(localStorage.getItem(key('linked-product/product/First'))).toBe(
    'false',
  );
  expect(block('Company').open).toBe(companyWasOpen);
  view.unmount();

  render(<Fixture product='linked-product' />);
  expect(block('Product').open).toBe(false);
  expect(block('First').open).toBe(false);
});
