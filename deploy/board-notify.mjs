// Polls a user-owned GitHub Project (v2) and posts board changes to Telegram.
//
// User-owned projects emit no `projects_v2_item` webhooks, so this compares the
// board with the snapshot saved by the previous run instead.
//
// Env:
//   PROJECT_TOKEN       classic PAT with `read:project` (+ `repo` for private issues)
//   PROJECT_OWNER       user login, e.g. asyncfinkd
//   PROJECT_NUMBER      e.g. 5
//   TELEGRAM_BOT_TOKEN  from @BotFather
//   TELEGRAM_CHAT_ID    chat / group id
//   SNAPSHOT_PATH       file the snapshot is read from and written to
//   DRY_RUN=1           print messages instead of sending them

import { existsSync, readFileSync, writeFileSync } from 'node:fs';

const env = (name, fallback) => {
  const value = process.env[name] ?? fallback;
  if (value === undefined || value === '')
    throw new Error(`Missing env ${name}`);
  return value;
};

const OWNER = env('PROJECT_OWNER');
const NUMBER = Number(env('PROJECT_NUMBER'));
const TOKEN = env('PROJECT_TOKEN');
const SNAPSHOT_PATH = env('SNAPSHOT_PATH', 'project-snapshot.json');
const DRY_RUN = process.env.DRY_RUN === '1';

const QUERY = `
query($owner: String!, $number: Int!, $cursor: String) {
  user(login: $owner) {
    projectV2(number: $number) {
      title
      url
      items(first: 100, after: $cursor) {
        pageInfo { hasNextPage endCursor }
        nodes {
          id
          isArchived
          fieldValues(first: 30) {
            nodes {
              __typename
              ... on ProjectV2ItemFieldSingleSelectValue { name field { ... on ProjectV2FieldCommon { name } } }
              ... on ProjectV2ItemFieldTextValue { text field { ... on ProjectV2FieldCommon { name } } }
              ... on ProjectV2ItemFieldNumberValue { number field { ... on ProjectV2FieldCommon { name } } }
              ... on ProjectV2ItemFieldDateValue { date field { ... on ProjectV2FieldCommon { name } } }
              ... on ProjectV2ItemFieldIterationValue { title field { ... on ProjectV2FieldCommon { name } } }
            }
          }
          content {
            __typename
            ... on DraftIssue { title }
            ... on Issue {
              title number url state
              assignees(first: 10) { nodes { login } }
              labels(first: 20) { nodes { name } }
              comments(last: 10) { nodes { id url body author { login } } }
            }
            ... on PullRequest {
              title number url state
              assignees(first: 10) { nodes { login } }
              labels(first: 20) { nodes { name } }
              comments(last: 10) { nodes { id url body author { login } } }
            }
          }
        }
      }
    }
  }
}`;

// Built-in fields that mirror the issue itself or change on every edit.
const SKIPPED_FIELDS = new Set(['Title']);

async function graphql(variables) {
  const res = await fetch('https://api.github.com/graphql', {
    method: 'POST',
    headers: {
      Authorization: `bearer ${TOKEN}`,
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({ query: QUERY, variables }),
  });
  const body = await res.json();
  if (!res.ok || body.errors) {
    throw new Error(
      `GitHub GraphQL failed: ${res.status} ${JSON.stringify(body.errors ?? body)}`,
    );
  }
  return body.data.user.projectV2;
}

async function fetchBoard() {
  const items = {};
  let cursor = null;
  let project;
  do {
    project = await graphql({ owner: OWNER, number: NUMBER, cursor });
    for (const node of project.items.nodes) {
      const c = node.content ?? {};
      const fields = {};
      for (const v of node.fieldValues.nodes) {
        const name = v.field?.name;
        if (!name || SKIPPED_FIELDS.has(name)) continue;
        const value = v.name ?? v.text ?? v.number ?? v.date ?? v.title;
        if (value !== undefined && value !== null) fields[name] = String(value);
      }
      items[node.id] = {
        title: c.title ?? '(უსათაურო)',
        number: c.number ?? null,
        url: c.url ?? null,
        state: c.state ?? null,
        archived: node.isArchived,
        assignees: (c.assignees?.nodes ?? []).map((a) => a.login).sort(),
        labels: (c.labels?.nodes ?? []).map((l) => l.name).sort(),
        fields,
        // Latest comments only; a comment is reported once, when its id is new.
        comments: (c.comments?.nodes ?? []).map((m) => ({
          id: m.id,
          url: m.url,
          author: m.author?.login ?? 'ghost',
          body: m.body,
        })),
      };
    }
    cursor = project.items.pageInfo.hasNextPage
      ? project.items.pageInfo.endCursor
      : null;
  } while (cursor);
  return { title: project.title, url: project.url, items };
}

const esc = (s) =>
  String(s).replace(
    /[&<>]/g,
    (ch) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[ch],
  );

function heading(item) {
  const label = `${item.number ? `#${item.number} ` : ''}${esc(item.title)}`;
  return item.url
    ? `<a href="${esc(item.url)}">${label}</a>`
    : `<b>${label}</b>`;
}

const COMMENT_PREVIEW = 300;

function commentPreview(body) {
  const text = String(body ?? '')
    .replace(/<!--[\s\S]*?-->/g, '')
    .replace(/\s+/g, ' ')
    .trim();
  return text.length > COMMENT_PREVIEW
    ? `${text.slice(0, COMMENT_PREVIEW)}…`
    : text;
}

const listDiff = (before, after) => {
  const added = after.filter((x) => !before.includes(x));
  const removed = before.filter((x) => !after.includes(x));
  return [...added.map((x) => `+${x}`), ...removed.map((x) => `−${x}`)].join(
    ', ',
  );
};

export function diffBoards(prev, next) {
  const messages = [];
  for (const [id, item] of Object.entries(next.items)) {
    const old = prev.items[id];
    if (!old) {
      const status = item.fields.Status
        ? ` → <b>${esc(item.fields.Status)}</b>`
        : '';
      messages.push(`🆕 ${heading(item)}\nდაემატა ბორდს${status}`);
      continue;
    }
    const lines = [];
    const fieldNames = new Set([
      ...Object.keys(old.fields),
      ...Object.keys(item.fields),
    ]);
    for (const name of fieldNames) {
      const a = old.fields[name];
      const b = item.fields[name];
      if (a !== b)
        lines.push(`${esc(name)}: ${esc(a ?? '—')} → <b>${esc(b ?? '—')}</b>`);
    }
    if (old.title !== item.title)
      lines.push(`სათაური: ${esc(old.title)} → <b>${esc(item.title)}</b>`);
    if (old.state !== item.state)
      lines.push(
        `მდგომარეობა: ${esc(old.state ?? '—')} → <b>${esc(item.state ?? '—')}</b>`,
      );
    if (old.archived !== item.archived)
      lines.push(item.archived ? '📦 დაარქივდა' : '📤 არქივიდან დაბრუნდა');
    const assignees = listDiff(old.assignees, item.assignees);
    if (assignees) lines.push(`Assignees: ${esc(assignees)}`);
    const labels = listDiff(old.labels, item.labels);
    if (labels) lines.push(`Labels: ${esc(labels)}`);
    if (lines.length) messages.push(`✏️ ${heading(item)}\n${lines.join('\n')}`);
    // Snapshots saved before comments were tracked have none: report nothing then.
    if (old.comments) {
      const seen = new Set(old.comments.map((m) => m.id));
      for (const m of item.comments ?? []) {
        if (seen.has(m.id)) continue;
        messages.push(
          `💬 ${heading(item)}\n<b>${esc(m.author)}</b>: ${esc(commentPreview(m.body))}\n<a href="${esc(m.url)}">კომენტარის ნახვა</a>`,
        );
      }
    }
  }
  for (const [id, item] of Object.entries(prev.items)) {
    if (!next.items[id]) messages.push(`🗑 ${heading(item)}\nამოიშალა ბორდიდან`);
  }
  return messages;
}

async function sendTelegram(text) {
  const bot = env('TELEGRAM_BOT_TOKEN');
  const chat = env('TELEGRAM_CHAT_ID');
  const res = await fetch(`https://api.telegram.org/bot${bot}/sendMessage`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      chat_id: chat,
      text,
      parse_mode: 'HTML',
      disable_web_page_preview: true,
    }),
  });
  if (!res.ok)
    throw new Error(`Telegram failed: ${res.status} ${await res.text()}`);
}

// Telegram caps a message at 4096 chars: pack changes into as few messages as fit.
function pack(header, parts, limit = 3800) {
  const out = [];
  let current = header;
  for (const part of parts) {
    if (current.length + part.length + 2 > limit && current !== header) {
      out.push(current);
      current = header;
    }
    current += `\n\n${part}`;
  }
  if (current !== header) out.push(current);
  return out;
}

async function main() {
  const next = await fetchBoard();
  if (!existsSync(SNAPSHOT_PATH)) {
    writeFileSync(SNAPSHOT_PATH, JSON.stringify(next));
    console.log(
      `No previous snapshot: saved ${Object.keys(next.items).length} items, sent nothing.`,
    );
    return;
  }
  const prev = JSON.parse(readFileSync(SNAPSHOT_PATH, 'utf8'));
  const changes = diffBoards(prev, next);
  console.log(`${changes.length} changed item(s).`);
  const header = `📋 <a href="${esc(next.url)}">${esc(next.title)}</a>`;
  for (const message of pack(header, changes)) {
    if (DRY_RUN) console.log(`---\n${message}`);
    else await sendTelegram(message);
  }
  // Save only after every message went out, so a failed send is retried next run.
  writeFileSync(SNAPSHOT_PATH, JSON.stringify(next));
}

if (import.meta.url === `file://${process.argv[1]}`) {
  main().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
