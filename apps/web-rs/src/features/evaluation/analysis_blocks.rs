//! The scoped analytical blocks shown in the active tool's card.

use guru_contracts::{
    BlockStatus, EvaluationBlock, EvaluationCatalog, EvaluationDataView, EvaluationTool, Uuid,
};
use guru_ui::Disclosure;
use leptos::prelude::*;

use super::links::{direct_registry_hash, page_fact_hash};
use crate::features::starting_point::company::StatusPill;
use crate::i18n::{t, ta};

pub(super) type Data = Memo<Option<EvaluationDataView>>;

#[component]
pub fn AnalysisBlocks(
    project: Uuid,
    product: Option<Uuid>,
    tool: EvaluationTool,
    catalog: Memo<EvaluationCatalog>,
    data: Data,
    #[prop(default = false)] exact: bool,
    #[prop(optional)] body: Option<Callback<EvaluationBlock, Option<AnyView>>>,
) -> impl IntoView {
    let direct = tool == EvaluationTool::YandexRsya;
    let shared = matches!(
        tool,
        EvaluationTool::YandexMetrika | EvaluationTool::YandexOrganic
    ) || (tool == EvaluationTool::ReviewCollection && product.is_none());
    let level = if product.is_some() {
        "product"
    } else {
        "company"
    };
    let scope = StoredValue::new(t(&format!("evaluation.active.scope.{level}")));
    let title_id = format!("gate4-analytical-sections-{level}-{}", tool.as_str());
    let heading = title_id.clone();
    let rows = Memo::new(move |_| {
        catalog.with(|catalog| {
            catalog
                .blocks
                .iter()
                .enumerate()
                .filter(|(_, row)| {
                    !exact
                        || matches!(
                            row.block,
                            EvaluationBlock::Bridge | EvaluationBlock::Finance
                        )
                })
                .map(|(index, row)| (index, row.block))
                .collect::<Vec<_>>()
        })
    });
    view! {
        <div role="group" aria-label=(!shared).then(|| t("evaluation.active.sections"))
            aria-labelledby=shared.then_some(title_id) class="flex flex-col gap-2">
            {shared.then(|| view! {
                <h4 id=heading class="text-sm font-semibold">
                    {scope.with_value(|scope| ta("evaluation.active.sharedCampaignSections", &[("scope", scope)]))}
                </h4>
            })}
            <For each=move || rows.get() key=|(index, block)| (*index, *block)
                children=move |(index, block)| {
                    let key = block.as_str();
                    let id = match block {
                        EvaluationBlock::Registry => direct_registry_hash(product),
                        EvaluationBlock::Finance if direct => page_fact_hash(tool, product, "finance"),
                        _ => String::new(),
                    };
                    let status = Signal::derive(move || catalog.with(|catalog| {
                        catalog.blocks.iter().find(|row| row.block == block)
                            .map_or(BlockStatus::NotStarted, |row| row.status)
                    }));
                    let title = scope.with_value(|scope| ta("evaluation.active.blockTitle", &[
                        ("n", &index.to_string()),
                        ("title", &t(&format!("evaluation.blocks.{key}.title"))),
                        ("scope", scope),
                    ]));
                    view! {
                        <Disclosure preference=format!("analysis:{key}") id=id
                            class_name="rounded-lg border border-line" attr:data-evaluation-block=key>
                            <summary class="cursor-pointer px-4 py-3">
                                <span class="flex flex-col gap-0.5">
                                    <span class="flex flex-wrap items-center gap-2">
                                        <strong class="text-sm font-medium">{title}</strong>
                                        <StatusPill status />
                                    </span>
                                    <span class="text-xs text-ink-muted">{t(&format!("evaluation.blocks.{key}.lead"))}</span>
                                </span>
                            </summary>
                            <div class="flex flex-col gap-3 border-t border-line px-4 py-3 text-sm">
                                {body.and_then(|body| body.run(block)).unwrap_or_else(||
                                    block_body(project, product, block, catalog, data, direct))}
                            </div>
                        </Disclosure>
                    }
                }
            />
        </div>
    }
}

fn block_body(
    _project: Uuid,
    _product: Option<Uuid>,
    _block: EvaluationBlock,
    _catalog: Memo<EvaluationCatalog>,
    _data: Data,
    _direct: bool,
) -> AnyView {
    ().into_any()
}
