//! «Связь с объявлением Директа»: which ad of Direct is this ad of GURU. Port of
//! `direct-ad-links.tsx`.

use guru_contracts::{
    CompanyLaunchPlacement, DirectAdCandidate, DirectAdLinkInput, DirectAdLinkReason,
    DirectAdLinkView, DirectAdSelection, DirectLocalAd, GateSlug, Uuid,
};
use guru_ui::disclosure_preference;
use leptos::{ev::SubmitEvent, html, prelude::*};
use leptos_router::components::A;

use super::direct_comparison::AdComparison;
use super::message::kept;
use super::plan::SMALL;
use crate::features::navigator::open_target::{NavTarget, TargetPage, use_open_target};
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::save::Save;
use crate::features::traffic::ui::gate_path;
use crate::i18n::{Options, t, translate};
use crate::queries::{AdGroup, AdGroupKey, CompanyProductKey, use_api_queries};

const K: &str = "implementation.directAdLinks";

fn tk(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

/// The group whose ads are linked.
#[derive(Clone, Copy)]
pub struct LinkScope {
    pub project: Uuid,
    pub product: Option<Uuid>,
    pub placement: CompanyLaunchPlacement,
    pub group: Uuid,
}

/// Where Gate 4 lists the campaigns of a scope (`directRegistryHash`).
fn registry_hash(scope: LinkScope) -> String {
    let owner = scope
        .product
        .map_or_else(|| "company".to_owned(), |id| id.to_string());
    let search = match scope.placement {
        CompanyLaunchPlacement::Search => ":search",
        CompanyLaunchPlacement::Rsya => "",
    };
    format!("g4-direct-ad-registry-{owner}{search}")
}

/// `context` is what the ads look like now: a link found for another text is
/// read anew.
#[component]
pub fn AdLinks(scope: LinkScope, #[prop(into)] context: Signal<String>) -> impl IntoView {
    let open = RwSignal::new(false);
    let target = use_open_target(scope.project);
    let context = Memo::new(move |_| context.get());
    let content = move || {
        let product = scope.product?;
        let compare = move |_| {
            target.run(NavTarget {
                page: TargetPage::Gate(GateSlug::TrafficReadiness),
                selector: "#g2-product-content-comparison".into(),
                hash: None,
                parent: Some("#g2-product-landing".into()),
                product: Some(product),
            });
        };
        Some(view! {
            <button type="button" class="text-accent underline" on:click=compare>
                {t("traffic.content.title")}
            </button>
        })
    };
    let body = move || {
        open.get().then(|| {
            view! {
                <LinkEditor scope context />
                {content()}
            }
        })
    };
    view! {
        <div class="flex flex-col gap-2 text-xs">
            <button type="button" class=format!("{SMALL} self-start")
                aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|open| *open = !*open)>
                {tk("title")}
            </button>
            {body}
        </div>
    }
}

#[component]
fn LinkEditor(scope: LinkScope, context: Memo<String>) -> impl IntoView {
    let LinkScope {
        project,
        product,
        placement,
        group,
    } = scope;
    let queries = use_api_queries().ok()?;
    let cache = queries.cache;
    let key = move |params: String| {
        Some(AdGroupKey {
            scope: CompanyProductKey {
                project: cache.project_key(Some(project))?,
                product_id: product,
            },
            group: AdGroup {
                placement,
                id: group,
            },
            params,
        })
    };
    let query = queries.direct_ad_links.observe(move || key(context.get()));
    let name = serde_json::to_string(&(product, placement, group)).unwrap_or_default();
    let name = format!("direct-ad-read:{name}");
    let read_failed = StoredValue::new_local(disclosure_preference::<bool>(Some(&name)));
    let stale = Memo::new(move |_| read_failed.with_value(|of| of.get()).unwrap_or(false));

    let (save, refresh) = (Save::new(project), Save::new(project));
    // What the last reading of Direct brought, `isSuccess` of the reference.
    let fresh = RwSignal::new(None::<DirectAdLinkView>);
    let write = Callback::new(move |body: DirectAdLinkInput| {
        let Some(key) = key(context.get_untracked()) else {
            return;
        };
        save.send(
            async move |api| {
                api.save_link(project, placement, group, product, None, &body)
                    .await
            },
            move |queries, _, view| queries.ad_links_saved(key, view),
            || {},
        );
    });
    let read = move |_| {
        let Some(key) = key(context.get_untracked()) else {
            return;
        };
        fresh.set(None);
        let answer = StoredValue::new(None);
        refresh.send(
            async move |api| {
                let next = api
                    .get_links(project, placement, group, product, Some(true))
                    .await;
                read_failed.try_with_value(|of| of.set(next.is_err()));
                let next = next?;
                answer.try_set_value(Some(next.clone()));
                Ok(next)
            },
            move |queries, _, view| queries.ad_links_saved(key, view),
            move || fresh.set(answer.get_value()),
        );
    };

    let data = Memo::new(move |_| query.data());
    let failure = Memo::new(move |_| query.failure());
    let loading = move || data.with(Option::is_none) && failure.with(Option::is_none);
    let error = move || {
        let error = failure.get().or_else(|| save.error.get());
        error.or_else(|| refresh.error.get()).map(|error| {
            view! { <p class="text-status-problem">{error_message(&error)}</p> }
        })
    };
    let pending = Memo::new(move |_| save.pending.get() || refresh.pending.get());
    let reason = Memo::new(move |_| data.with(|data| data.as_ref()?.reason));
    let because = move || {
        reason.get().map(|reason| {
            let role = move || fresh.with(Option::is_some).then_some("status");
            let text = tk(&format!("reason.{}", reason.as_str()));
            view! { <p role=role>{text}</p> }
        })
    };
    let done = move || {
        let count = fresh.with(|fresh| {
            let fresh = fresh.as_ref()?;
            fresh.reason.is_none().then_some(fresh.candidates.len())
        })?;
        let text = translate(
            &format!("{K}.readSuccess"),
            Options {
                count: Some(count as f64),
                ..Default::default()
            },
        );
        Some(view! { <p role="status" class="text-status-ready">{text}</p> })
    };
    let ads = Memo::new(move |_| {
        data.with(|data| {
            data.as_ref()
                .map(|data| data.ads.clone())
                .unwrap_or_default()
        })
    });
    let candidates = Memo::new(move |_| {
        data.with(|data| {
            let candidates = data.as_ref().map(|data| data.candidates.clone());
            candidates.unwrap_or_default()
        })
    });
    let some = Memo::new(move |_| ads.with(|ads| !ads.is_empty()));
    let again = move || {
        some.get().then(|| {
            view! {
                <button type="button" class=SMALL disabled=move || pending.get() on:click=read>
                    {tk("readDirect")}
                </button>
            }
        })
    };
    let discover = move || {
        use DirectAdLinkReason as Reason;
        let missing = matches!(
            reason.get(),
            Some(
                Reason::NoConfirmation | Reason::AccountUnavailable | Reason::PlacementUnavailable
            )
        );
        missing.then(|| {
            let href = format!("/projects/{project}/passport#passport-source-direct");
            view! { <A href=href attr:class="text-accent underline">{tk("discoverCampaigns")}</A> }
        })
    };
    let registry = format!(
        "{}#{}",
        gate_path(project, GateSlug::Evaluation),
        registry_hash(scope)
    );
    Some(view! {
        <div class="flex flex-col gap-2 border-l border-line pl-3">
            {move || loading().then(|| view! { <p>{tk("loading")}</p> })}
            {error}
            {because}
            {done}
            <For each=move || ads.get() key=|ad| ad.id.clone() let:ad>
                <LocalAd id=ad.id ads candidates pending write stale />
            </For>
            <div class="flex flex-wrap items-center gap-3">
                {again}
                {discover}
                <A href=registry attr:class="text-accent underline">{tk("registry")}</A>
            </div>
        </div>
    })
}

#[component]
fn LocalAd(
    id: String,
    ads: Memo<Vec<DirectLocalAd>>,
    candidates: Memo<Vec<DirectAdCandidate>>,
    pending: Memo<bool>,
    write: Callback<DirectAdLinkInput>,
    stale: Memo<bool>,
) -> impl IntoView {
    let ad = kept(move || ads.with(|ads| ads.iter().find(|ad| ad.id == id).cloned()));
    let linked = Memo::new(move |_| {
        ad.with(|ad| ad.linked.as_ref().map(selection_key))
            .unwrap_or_default()
    });
    let comparison = Memo::new(move |_| ad.with(|ad| ad.comparison.clone()));
    let compared = Memo::new(move |_| comparison.with(Option::is_some));
    let details = move || {
        compared.get().then(|| {
            view! { <AdComparison comparison=kept(move || comparison.get()) read_failed=stale /> }
        })
    };
    view! {
        <div class="flex flex-col gap-2">
            <For each=move || [linked.get()] key=String::clone let:active>
                <AdPicker ad active candidates pending write />
            </For>
            {details}
        </div>
    }
}

/// The value of an option (`selectionKey`).
fn selection_key(of: &DirectAdSelection) -> String {
    serde_json::to_string(&(of.registry_id, &of.group_id, &of.ad_id)).unwrap_or_default()
}

/// The browser keeps the choice until it is saved; another saved link starts a
/// new form.
#[component]
fn AdPicker(
    ad: Memo<DirectLocalAd>,
    active: String,
    candidates: Memo<Vec<DirectAdCandidate>>,
    pending: Memo<bool>,
    write: Callback<DirectAdLinkInput>,
) -> impl IntoView {
    let select = NodeRef::<html::Select>::new();
    Effect::new(move |chosen: Option<()>| {
        let select = select.get();
        if let (None, Some(select)) = (chosen, select) {
            select.set_value(&active);
            if select.selected_index() < 0 {
                select.set_value("");
            }
        }
    });
    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        let Some(select) = select.get_untracked() else {
            return;
        };
        let value = select.value();
        let chosen = candidates.with_untracked(|candidates| {
            let mut all = candidates.iter().map(|of| &of.selection);
            all.find(|of| selection_key(of) == value).cloned()
        });
        if let Some(selection) = chosen {
            let local_ad = ad.with_untracked(|ad| ad.id.clone());
            write.run(DirectAdLinkInput {
                local_ad,
                selection,
            });
        }
    };
    let blocked = move || pending.get() || candidates.with(Vec::is_empty);
    let number = move || {
        let number = ad.with(|ad| ad.number).to_string();
        ta(&format!("{K}.localAd"), &[("number", &number)])
    };
    let title = move || ad.with(|ad| (!ad.title.is_empty()).then(|| format!(" · {}", ad.title)));
    let outdated = Memo::new(move |_| ad.with(|ad| ad.outdated));
    let outdated = move || {
        outdated
            .get()
            .then(|| view! { <span class="text-status-work">{tk("outdated")}</span> })
    };
    let option = |of: DirectAdCandidate| {
        let args = [
            ("campaign_name", of.campaign_name.as_str()),
            ("campaign_id", of.campaign_id.as_str()),
            ("group_id", of.selection.group_id.as_str()),
            ("ad_id", of.selection.ad_id.as_str()),
        ];
        let text = ta(&format!("{K}.candidate"), &args);
        view! { <option value=selection_key(&of.selection)>{text}</option> }
    };
    view! {
        <form class="flex flex-wrap items-end gap-2" on:submit=submit>
            <label class="flex min-w-0 flex-col gap-1">
                <span>{number}{title}</span>
                {outdated}
                <select node_ref=select name="ad" required disabled=blocked
                    class="min-w-0 max-w-full rounded-lg border border-line bg-surface px-2 py-1">
                    <option value="">{tk("choose")}</option>
                    <For each=move || candidates.get()
                        key=|of| (selection_key(&of.selection), of.campaign_id.clone(), of.campaign_name.clone())
                        children=option />
                </select>
            </label>
            <button type="submit" class=SMALL disabled=blocked>{tk("save")}</button>
        </form>
    }
}
