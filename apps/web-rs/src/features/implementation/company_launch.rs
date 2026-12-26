//! «Запуск» of the company's ad groups: the chosen group with the settings of
//! its campaign, and how far a placement is prepared. Port of
//! `company-launch.tsx`.

use std::collections::HashMap;

use guru_contracts::{
    BlockStatus, CompanyLaunch, CompanyLaunchInput, CompanyLaunchIssue, CompanyLaunchPlacement,
    CompanyLaunchVideos, DirectPassportStatus, GateSlug, SearchAssessment, Uuid,
};
use guru_ui::{Alert, Disclosure, Skeleton};
use leptos::{html, prelude::*};

use super::company_launch_fields::Fields;
use super::company_launch_model::{Draft, saved_settings};
use super::company_paid_plan::CompanyPaidPlan;
use super::direct_links::{AdLinks, LinkScope};
use super::direct_status::{DirectScope, GalleryPlacements, LaunchStatus};
use super::direct_strategy::StrategySummary;
use super::group_budget::GroupBudget;
use super::message::kept;
use super::plan::SMALL;
use super::rsya_launch_group::AudienceSummary;
use super::tool_fields::{INPUT, ToolPill};
use crate::features::analytics::company_demand::write_clipboard;
use crate::features::navigator::open_target::{NavTarget, TargetPage, use_open_target};
use crate::features::starting_point::company::{error_message, ta};
use crate::features::traffic::page_traffic::LaunchPageTraffic;
use crate::features::traffic::save::Save;
use crate::features::traffic::ui::gate_path;
use crate::i18n::t;
use crate::queries::{
    AdGroup, AdGroupKey, CompanyProductKey, DirectStatusOwner, QueryCache, use_api_queries,
};
use guru_ui::use_controlled_select;

const K: &str = "implementation.companyLaunch";
const COLUMN: &str = "flex flex-col gap-1";

pub fn tl(key: &str) -> String {
    t(&format!("{K}.{key}"))
}

pub fn tla(key: &str, args: &[(&str, &str)]) -> String {
    ta(&format!("{K}.{key}"), args)
}

/// A saved group as the launch shows it.
#[derive(Clone, PartialEq)]
pub struct LaunchGroup {
    pub id: Uuid,
    pub name: String,
    pub phrases: Vec<String>,
    pub segment: String,
    pub interests: String,
    pub forecast: Option<SearchAssessment>,
}

/// Opens the draft of a group; not while another one is being edited.
#[derive(Clone, Copy)]
pub struct EditGroup {
    pub free: Signal<bool>,
    pub open: Callback<Uuid>,
}

fn launch_key(
    cache: QueryCache,
    project: Uuid,
    placement: CompanyLaunchPlacement,
    id: Uuid,
) -> Option<AdGroupKey<()>> {
    Some(AdGroupKey {
        scope: CompanyProductKey {
            project: cache.project_key(Some(project))?,
            product_id: None,
        },
        group: AdGroup { placement, id },
        params: (),
    })
}

/// Whether all groups of a placement are prepared; `None` is not known yet.
#[component]
pub fn PreparationBadge(
    project: Uuid,
    placement: CompanyLaunchPlacement,
    #[prop(into)] groups: Signal<Option<Vec<Uuid>>>,
) -> impl IntoView {
    let known = RwSignal::new(HashMap::<Uuid, Option<bool>>::new());
    let ids = Memo::new(move |_| groups.get().unwrap_or_default());
    let watch = move |id: Uuid| {
        let queries = use_api_queries().ok()?;
        let cache = queries.cache;
        let query = queries
            .company_launch
            .observe(move || launch_key(cache, project, placement, id));
        let ready = Memo::new(move |_| {
            let data = query.data().filter(|_| query.failure().is_none())?;
            let url = data.final_url.is_some_and(|url| !url.is_empty());
            Some(data.issues.is_empty() && url && data.goal_issue.is_none())
        });
        Effect::new(move |_| {
            let ready = ready.get();
            known.update(|known| {
                known.insert(id, ready);
            });
        });
        on_cleanup(move || {
            known.try_update(|known| known.remove(&id));
        });
        Some(())
    };
    let status = Memo::new(move |_| {
        let some = groups.with(Option::is_some);
        let all = ids.with(|ids| {
            known.with(|known| {
                let all = ids.iter().map(|id| known.get(id).copied().flatten());
                all.collect::<Option<Vec<_>>>()
            })
        });
        let all = all.filter(|_| some)?;
        Some(if all.is_empty() {
            BlockStatus::NotStarted
        } else if all.into_iter().all(|ready| ready) {
            BlockStatus::Ready
        } else {
            BlockStatus::InProgress
        })
    });
    let label = move || status.get().is_none().then(|| tl("statusUnavailable"));
    view! {
        <ToolPill status=Signal::derive(move || status.get().unwrap_or(BlockStatus::NotStarted))
            label=MaybeProp::derive(label) />
        <For each=move || ids.get() key=|id| *id let:id>{watch(id)}</For>
    }
}

#[component]
pub fn LaunchPanel(
    project: Uuid,
    placement: CompanyLaunchPlacement,
    groups: Memo<Vec<LaunchGroup>>,
    #[prop(optional)] edit: Option<EditGroup>,
) -> impl IntoView {
    let opened = RwSignal::new(false);
    let selected = RwSignal::new(None::<Uuid>);
    let group = Memo::new(move |_| {
        groups.with(|groups| {
            let chosen = groups.iter().find(|of| Some(of.id) == selected.get());
            let only = groups.first().filter(|_| groups.len() == 1);
            chosen.or(only).cloned()
        })
    });
    let id = Memo::new(move |_| group.with(|group| group.as_ref().map(|group| group.id)));
    let some = Memo::new(move |_| groups.with(|groups| !groups.is_empty()));
    let choice = move || {
        if !some.get() {
            return view! { <p class="text-sm text-ink-muted">{tl("createGroupFirst")}</p> }
                .into_any();
        }
        let node = NodeRef::<html::Select>::new();
        let value = move || id.get().map(|id| id.to_string()).unwrap_or_default();
        use_controlled_select(node, value.into());
        let options = move || {
            let groups = groups.get().into_iter();
            let options = groups.map(|of| {
                view! { <option value=of.id.to_string()>{of.name}</option> }
            });
            options.collect_view()
        };
        view! {
            <label class=COLUMN>
                <span>{tl("group")}</span>
                <select node_ref=node class=INPUT
                    on:change=move |event| selected.set(event_target_value(&event).parse().ok())>
                    <option value="" disabled=true>{tl("chooseGroup")}</option>
                    {options}
                </select>
            </label>
        }
        .into_any()
    };
    let about = move || group.get().map(summary);
    let forecast = Memo::new(move |_| group.with(|group| group.as_ref()?.forecast.clone()));
    let body = move || {
        opened.get().then(|| {
            view! {
                <div class="flex flex-col gap-3 border-t border-line p-3">
                    {choice}
                    {about}
                    {move || forecast.get().map(|of| view! { <GroupBudget assessment=of /> })}
                    <For each=move || id.get() key=|id| *id let:group>
                        <LaunchSettings scope=LinkScope { project, product: None, placement, group } edit />
                    </For>
                </div>
            }
        })
    };
    view! {
        <Disclosure preference="company-launch:CompanyLaunchPanel" class_name="rounded-lg border border-line"
            on_toggle=Callback::new(move |open| if open { opened.set(true) })>
            <summary class="cursor-pointer px-3 py-2 font-medium">{tl("title")}</summary>
            {body}
        </Disclosure>
    }
}

/// What the chosen group is about, drawn anew when it changes.
fn summary(group: LaunchGroup) -> Option<impl IntoView> {
    let row = |title: String, class: &'static str, text: String| {
        (!text.is_empty()).then(|| {
            view! {
                <div>
                    <dt class="font-medium">{title}</dt>
                    <dd class=class>{text}</dd>
                </div>
            }
        })
    };
    let rows = [
        row(
            tl("phrases"),
            "whitespace-pre-wrap",
            group.phrases.join("\n"),
        ),
        row(t("implementation.companyRsya.segment"), "", group.segment),
        row(
            t("implementation.paidTools.rsya.groups.interests"),
            "whitespace-pre-wrap",
            group.interests,
        ),
    ];
    rows.iter().any(Option::is_some).then(|| {
        view! { <dl class="flex flex-col gap-1 text-ink-muted">{rows.into_iter().collect_view()}</dl> }
    })
}

#[component]
fn LaunchSettings(scope: LinkScope, edit: Option<EditGroup>) -> impl IntoView {
    let queries = match use_api_queries() {
        Ok(queries) => queries,
        Err(error) => return view! { <Alert>{error_message(&error)}</Alert> }.into_any(),
    };
    let cache = queries.cache;
    let key = move || launch_key(cache, scope.project, scope.placement, scope.group);
    let query = queries.company_launch.observe(key);
    let failure = Memo::new(move |_| query.failure());
    let loaded = Memo::new(move |_| query.data().is_some());
    let waiting = move || !loaded.get() && failure.with(Option::is_none);
    let body = move || {
        loaded.get().then(|| {
            let data = kept(move || query.data());
            let context = move || {
                data.with(|data| {
                    let url = data.page.as_ref().map(|page| page.url.as_str());
                    format!("{}:{}", url.unwrap_or_default(), data.version)
                })
            };
            let page = Memo::new(move |_| data.with(|data| data.page.clone()));
            let paged = Memo::new(move |_| page.with(Option::is_some));
            let traffic = move || {
                paged.get().then(|| {
                    let page = kept(move || page.get());
                    view! { <LaunchPageTraffic project=scope.project page /> }
                })
            };
            view! {
                <LaunchForm scope data edit />
                <AdLinks scope context=Signal::derive(context) />
                {traffic}
                <CompanyPaidPlan scope launch=data />
            }
        })
    };
    view! {
        {move || waiting().then(|| view! { <Skeleton class_name="h-20" /> })}
        {move || failure.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
        {body}
    }
    .into_any()
}

#[component]
fn LaunchForm(
    scope: LinkScope,
    data: Memo<CompanyLaunch>,
    edit: Option<EditGroup>,
) -> impl IntoView {
    let project = scope.project;
    let rsya = scope.placement == CompanyLaunchPlacement::Rsya;
    let draft = RwSignal::new(None::<Draft>);
    let settings = Memo::new(move |_| {
        let own = draft.with(|draft| draft.as_ref().map(|draft| draft.settings.clone()));
        own.unwrap_or_else(|| data.with(saved_settings))
    });
    let conflict = Memo::new(move |_| {
        let version = data.with(|data| data.version);
        draft.with(|draft| draft.as_ref().is_some_and(|draft| draft.version != version))
    });
    let unchanged = Memo::new(move |_| {
        let same = |draft: &Draft| data.with(|data| draft.unchanged(data));
        draft.with(|draft| draft.as_ref().is_none_or(same))
    });
    let same_page = Memo::new(move |_| {
        settings.with(|own| data.with(|data| own.page_key == data.settings.page_key))
    });
    let same_url = Memo::new(move |_| {
        let same = |data: &CompanyLaunch| {
            settings.with(|own| own.utm_template == saved_settings(data).utm_template)
        };
        same_page.get() && data.with(same)
    });
    let save = Save::new(project);
    let queries = use_api_queries().ok();
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let Some(queries) = queries.clone() else {
            return;
        };
        if save.pending.get_untracked() || unchanged.get_untracked() || conflict.get_untracked() {
            return;
        }
        let key = launch_key(queries.cache, project, scope.placement, scope.group);
        let (Some(key), Some(sent)) = (key, draft.get_untracked()) else {
            return;
        };
        let body = CompanyLaunchInput {
            settings: sent.settings,
            version: sent.version,
        };
        let saved = key.clone();
        save.send(
            async move |api| {
                let answer = api
                    .save_company_launch(project, scope.placement, scope.group, &body)
                    .await;
                // A refused save reads the settings again: they may have changed.
                if answer.is_err() {
                    queries.company_launch.refetch(key).await;
                }
                answer
            },
            move |queries, _, next| {
                // What was changed meanwhile stays, over the new version.
                draft.try_update(|draft| match draft {
                    Some(own) if own.change != sent.change => own.version = next.version,
                    own => *own = None,
                });
                queries.company_launch_saved(saved, next);
            },
            || {},
        );
    };
    let page = Signal::derive(move || {
        data.with(|data| {
            let page = data.page.as_ref();
            (
                page.map(|page| page.key.clone()),
                page.map(|page| page.url.clone()),
            )
        })
    });
    let direct = DirectScope {
        project,
        placement: scope.placement,
        owner: DirectStatusOwner::CompanyGroup(scope.group),
        page,
    };
    let known = move || {
        same_page.get().then(|| {
            view! {
                <GalleryPlacements scope=direct />
                <LaunchStatus scope=direct />
                <StrategySummary scope=direct />
            }
        })
    };
    let audience = rsya.then(|| {
        let of = Memo::new(move |_| {
            data.with(|data| (data.rsya_audience.clone(), data.rsya_segment.clone()))
        });
        move || {
            let (value, segment) = of.get();
            view! { <AudienceSummary value segment=segment.unwrap_or_default() /> }
        }
    });
    let final_url = Memo::new(move |_| {
        let url = data.with(|data| data.final_url.clone());
        url.filter(|url| same_url.get() && !url.is_empty())
    });
    let address = move || {
        final_url.get().map(|url| {
            view! {
                <div class=COLUMN>
                    <label class=COLUMN>
                        {tl("finalUrl")}
                        <input readonly class=INPUT prop:value=url.clone() />
                    </label>
                    <CopyLink url />
                </div>
            }
        })
    };
    let issues = Memo::new(move |_| data.with(|data| data.issues.clone()));
    let some_issues = Memo::new(move |_| issues.with(|issues| !issues.is_empty()));
    let issue_rows = move || {
        let rows = issues.get().into_iter().map(|issue| {
            let source = match issue {
                CompanyLaunchIssue::PageMissing | CompanyLaunchIssue::PageUnavailable => {
                    Some(Source::Platform)
                }
                CompanyLaunchIssue::OfferMissing | CompanyLaunchIssue::OfferUnavailable => {
                    Some(Source::Offer)
                }
                _ => None,
            };
            let lasting = source.is_some() || issue == CompanyLaunchIssue::SegmentMissing;
            (lasting || unchanged.get()).then(|| {
                let text = tl(&format!("issues.{}", issue.as_str()));
                view! {
                    <li>{text}" "{source.map(|source| view! { <SourceLink project source /> })}</li>
                }
            })
        });
        rows.collect_view()
    };
    let editable = Memo::new(move |_| {
        let free = edit.is_some_and(|edit| edit.free.get());
        let of_group = |issue: &CompanyLaunchIssue| {
            matches!(
                issue,
                CompanyLaunchIssue::PageMissing
                    | CompanyLaunchIssue::PageUnavailable
                    | CompanyLaunchIssue::SegmentMissing
            )
        };
        rsya && free && issues.with(|issues| issues.iter().any(of_group))
    });
    let open_group = move |_| {
        if let Some(edit) = edit {
            edit.open.run(scope.group);
        }
    };
    let blocked = move || save.pending.get() || unchanged.get() || conflict.get();
    view! {
        <form class="flex flex-col gap-3" on:submit=submit>
            <Fields scope data draft settings pending=save.pending />
            {audience}
            {known}
            {move || conflict.get().then(|| view! { <Alert>{tl("conflict")}</Alert> })}
            {move || save.error.get().map(|error| view! { <Alert>{error_message(&error)}</Alert> })}
            <button type="submit" class=format!("{SMALL} self-start") disabled=blocked>{tl("save")}</button>
            {move || (!same_url.get()).then(|| view! { <p class="text-ink-muted">{tl("saveUrl")}</p> })}
            {address}
            {move || some_issues.get().then(|| view! {
                <ul class="flex list-disc flex-col gap-1 pl-5 text-ink-muted">{issue_rows}</ul>
            })}
            {move || editable.get().then(|| view! {
                <button type="button" class=format!("{SMALL} self-start") on:click=open_group>
                    {tl("editGroup")}
                </button>
            })}
            <Tracking project data />
        </form>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Source {
    Platform,
    Offer,
    Direct,
    Counter,
    Goal,
}

impl Source {
    /// Its text, gate, block and the group that the block is in.
    const fn target(self) -> (&'static str, GateSlug, &'static str, Option<&'static str>) {
        const YANDEX: Option<&str> = Some("#g2-group-yandex");
        let gate = GateSlug::TrafficReadiness;
        match self {
            Self::Platform => (
                "platform",
                GateSlug::StartingPoint,
                "gate0-block-marketing-system",
                None,
            ),
            Self::Offer => ("offer", GateSlug::StartingPoint, "gate0-block-offer", None),
            Self::Direct => ("direct", gate, "g2-company-yandex-direct", YANDEX),
            Self::Counter => (
                "counter",
                gate,
                "g2-company-yandex-metrika-s12-title",
                YANDEX,
            ),
            Self::Goal => ("goal", gate, "g2-company-yandex-metrika-section-3", YANDEX),
        }
    }
}

#[component]
fn SourceLink(project: Uuid, source: Source) -> impl IntoView {
    let open = use_open_target(project);
    let (key, gate, block, parent) = source.target();
    let go = move |event: leptos::ev::MouseEvent| {
        let other = event.meta_key() || event.ctrl_key() || event.shift_key() || event.alt_key();
        if event.button() != 0 || other {
            return;
        }
        event.prevent_default();
        open.run(NavTarget {
            page: TargetPage::Gate(gate),
            selector: format!("#{block}"),
            hash: None,
            parent: parent.map(Into::into),
            product: None,
        });
    };
    let href = format!("{}#{block}", gate_path(project, gate));
    view! {
        <a href=href class="underline underline-offset-2" on:click=go>{tl(&format!("sources.{key}"))}</a>
    }
}

/// The cabinet, the counter and the goal that Gate 2 knows.
#[component]
fn Tracking(project: Uuid, data: Memo<CompanyLaunch>) -> impl IntoView {
    let direct = Memo::new(move |_| data.with(|data| data.direct.clone()));
    let counter = Memo::new(move |_| data.with(|data| data.counter_id.clone()));
    let goal = Memo::new(move |_| data.with(|data| (data.goal.clone(), data.goal_issue)));
    let id = |id: &str| tla("id", &[("id", id)]);
    let known = |text: Option<String>| text.filter(|text| !text.is_empty());
    let cabinet = move || {
        let of = direct.get();
        let status = |of: DirectPassportStatus| tl(&format!("directStatus.{}", of.as_str()));
        let confirmed = |of| of == DirectPassportStatus::Confirmed;
        let cabinet = known(of.cabinet_id).filter(|_| confirmed(of.cabinet));
        let personal = (cabinet.is_some() && !confirmed(of.personal))
            .then(|| view! { <dd>{status(of.personal)}</dd> });
        let text = cabinet.map_or_else(|| status(of.cabinet), |cabinet| id(&cabinet));
        view! { <dd>{text}</dd>{personal} }
    };
    let counter = move || {
        known(counter.get())
            .map_or_else(|| tl("goalIssues.counter_missing"), |counter| id(&counter))
    };
    let goal = move || {
        let (goal, issue) = goal.get();
        let goal = goal.map(|goal| view! { <dd>{goal.name}" · "{id(&goal.id)}</dd> });
        let issue = issue.map(|issue| {
            view! { <dd>{tl(&format!("goalIssues.{}", issue.as_str()))}</dd> }
        });
        view! { {goal}{issue} }
    };
    view! {
        <dl class="grid gap-2 sm:grid-cols-3">
            <div>
                <dt class="font-medium">{tl("cabinet")}</dt>
                {cabinet}
                <dd><SourceLink project source=Source::Direct /></dd>
            </div>
            <div>
                <dt class="font-medium">{tl("counter")}</dt>
                <dd>{counter}</dd>
                <dd><SourceLink project source=Source::Counter /></dd>
            </div>
            <div>
                <dt class="font-medium">{tl("goal")}</dt>
                {goal}
                <dd><SourceLink project source=Source::Goal /></dd>
            </div>
        </dl>
    }
}

#[component]
fn CopyLink(url: String) -> impl IntoView {
    let state = RwSignal::new(None::<bool>);
    let url = StoredValue::new(url);
    let copy = move |_| {
        leptos::task::spawn_local(async move {
            let copied = write_clipboard(&url.get_value()).await;
            state.try_set(Some(copied));
        });
    };
    let text = move || {
        state.get().map(|copied| {
            view! { <span role="status">{tl(if copied { "copied" } else { "failed" })}</span> }
        })
    };
    view! {
        <div class="flex items-center gap-2">
            <button type="button" class=SMALL on:click=copy>{tl("copy")}</button>
            {text}
        </div>
    }
}

/// The links of the ready videos, one for each shape.
type VideoField = fn(&mut CompanyLaunchVideos) -> &mut Option<String>;

pub const VIDEOS: [(&str, VideoField); 3] = [
    ("9:16", |videos| &mut videos.vertical),
    ("1:1", |videos| &mut videos.square),
    ("16:9", |videos| &mut videos.wide),
];
