/** Open a page card of the product section (`product-card-block` / `service-page-block`) and bring it into view. */
export function openPage(id: string) {
  const el = document.getElementById(id);
  if (!el) return;
  const card = el.querySelector('details');
  if (card) card.open = true;
  el.scrollIntoView({ behavior: 'smooth', block: 'start' });
}
