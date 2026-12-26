//! The fields of a company's launch: the ad, its page and the parameters of the
//! campaign. Port of `LaunchCreativeFields` and the media in
//! `company-launch.tsx`.

use futures::channel::oneshot;
use guru_contracts::{
    CompanyLaunch, CompanyLaunchImages, CompanyLaunchPlacement, CompanyLaunchSettings,
    RsyaGroupEdit, RsyaImage,
};
use guru_ui::use_controlled_select;
use leptos::{html, prelude::*};

use super::company_launch::{VIDEOS, tl, tla};
use super::company_launch_model::{Draft, edit_images};
use super::direct_links::LinkScope;
use super::rsya::ReadyEdit;
use super::rsya_images::{AdImages, RsyaImages};
use super::tool_fields::{Choice, INPUT};

const COLUMN: &str = "flex flex-col gap-1";

/// Writes the shown value only when the browser has another one: a date that is
/// half typed reads as empty and must stay.
fn keep_value(node: NodeRef<html::Input>, value: Signal<String>) {
    Effect::new(move |_| {
        let value = value.get();
        if let Some(input) = node.get()
            && input.value() != value
        {
            input.set_value(&value);
        }
    });
}

/// A select over the draft; a choice that is gone stays as a disabled option.
#[component]
fn Choose(
    title: &'static str,
    none: &'static str,
    gone: &'static str,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] options: Signal<Vec<Choice>>,
    #[prop(into)] on_pick: Callback<Option<String>>,
) -> impl IntoView {
    let node = NodeRef::<html::Select>::new();
    use_controlled_select(node, (move || value.get()).into());
    let lost = Memo::new(move |_| {
        let value = value.get();
        let known = value.is_empty() || options.with(|all| all.iter().any(|(of, _)| *of == value));
        (!known).then_some(value)
    });
    let lost = move || {
        let lost = lost.get();
        lost.map(|value| view! { <option value=value disabled=true>{tl(gone)}</option> })
    };
    let all = move || {
        let options = options.get().into_iter();
        let options = options.map(|(value, text)| view! { <option value=value>{text}</option> });
        options.collect_view()
    };
    let pick = move |event| {
        let picked = event_target_value(&event);
        on_pick.run(Some(picked).filter(|picked| !picked.is_empty()));
    };
    view! {
        <label class=COLUMN>
            {tl(title)}
            <select node_ref=node class=INPUT on:change=pick>
                <option value="">{tl(none)}</option>
                {lost}
                {all}
            </select>
        </label>
    }
}

#[component]
pub fn Fields(
    scope: LinkScope,
    data: Memo<CompanyLaunch>,
    draft: RwSignal<Option<Draft>>,
    settings: Memo<CompanyLaunchSettings>,
    pending: RwSignal<bool>,
) -> impl IntoView {
    let rsya = scope.placement == CompanyLaunchPlacement::Rsya;
    let edit = move |change: &dyn Fn(&mut Draft)| {
        draft.update(|draft| {
            let draft = draft.get_or_insert_with(|| data.with_untracked(Draft::of));
            draft.change += 1;
            change(draft);
        });
    };
    let set = move |change: &dyn Fn(&mut CompanyLaunchSettings)| {
        edit(&|draft: &mut Draft| change(&mut draft.settings));
    };
    let read =
        move |of: fn(&CompanyLaunchSettings) -> String| Memo::new(move |_| settings.with(of));
    let text = move |event: &leptos::ev::Event| event_target_value(event);
    let headline = read(|of| of.headline.clone());
    let ad_text = read(|of| of.ad_text.clone());
    let utm = read(|of| of.utm_template.clone().unwrap_or_default());
    let strategy = read(|of| of.strategy.clone());
    let budget = read(|of| of.budget.clone());
    let offers = Memo::new(move |_| {
        data.with(|data| {
            let offers = data.offers.iter();
            let offers = offers.map(|of| (of.id.to_string(), of.text.clone()));
            offers.collect::<Vec<Choice>>()
        })
    });
    let pages = Memo::new(move |_| {
        data.with(|data| {
            let pages = data.pages.iter();
            let pages = pages.map(|of| (of.key.clone(), format!("{} · {}", of.name, of.url)));
            pages.collect::<Vec<Choice>>()
        })
    });
    let pick_page = Callback::new(move |key: Option<String>| {
        set(&|of| of.page_key.clone_from(&key));
    });
    let pick_offer = Callback::new(move |id: Option<String>| {
        set(&|of| of.offer_id = id.as_ref().and_then(|id| id.parse().ok()));
    });
    let page = Memo::new(move |_| data.with(|data| data.page.clone()));
    let page = move || {
        if !rsya {
            return Some(
                view! {
                    <Choose title="page" none="noPage" gone="issues.page_unavailable"
                        value=read(|of| of.page_key.clone().unwrap_or_default()) options=pages
                        on_pick=pick_page />
                }
                .into_any(),
            );
        }
        page.get().map(|page| {
            let name = tla("groupPage", &[("name", &page.name)]);
            view! { <p class="break-all">{name}" · "{page.url}</p> }.into_any()
        })
    };
    let date = move |title: &str,
                     of: fn(&CompanyLaunchSettings) -> String,
                     put: fn(&mut CompanyLaunchSettings, &str)| {
        let node = NodeRef::<html::Input>::new();
        keep_value(node, read(of).into());
        view! {
            <label class=COLUMN>
                {tl(title)}
                <input node_ref=node type="date" class=INPUT on:input=move |event| {
                    let value = event_target_value(&event);
                    set(&|settings| put(settings, &value));
                } />
            </label>
        }
    };
    let media = rsya.then(|| view! { <Media scope data draft settings edit=Callback::new(move |edit_of: Edit| edit(&*edit_of)) /> });
    view! {
        <fieldset disabled=move || pending.get() class="flex flex-col gap-3">
            <label class=COLUMN>
                {tl("headline")}
                <input class=INPUT maxlength=200 prop:value=headline on:input=move |event| {
                    let value = text(&event);
                    set(&|of| of.headline.clone_from(&value));
                } />
            </label>
            <label class=COLUMN>
                {tl("adText")}
                <textarea class=INPUT rows=3 maxlength=10000 prop:value=ad_text on:input=move |event| {
                    let value = text(&event);
                    set(&|of| of.ad_text.clone_from(&value));
                }></textarea>
            </label>
            {media}
            <Choose title="offer" none="noOffer" gone="issues.offer_unavailable"
                value=read(|of| of.offer_id.map(|id| id.to_string()).unwrap_or_default()) options=offers
                on_pick=pick_offer />
            {page}
            <label class=COLUMN>
                {tl("utm")}
                <textarea class=INPUT rows=2 maxlength=2000 prop:value=utm on:input=move |event| {
                    let value = text(&event);
                    set(&|of| of.utm_template = Some(value.clone()));
                }></textarea>
            </label>
            <div class="grid gap-3 sm:grid-cols-2">
                {date(
                    "periodStart",
                    |of| of.period_start.map(|day| day.to_string()).unwrap_or_default(),
                    |of, day| of.period_start = day.parse().ok(),
                )}
                {date(
                    "periodEnd",
                    |of| of.period_end.map(|day| day.to_string()).unwrap_or_default(),
                    |of, day| of.period_end = day.parse().ok(),
                )}
                <label class=COLUMN>
                    {tl("strategy")}
                    <input class=INPUT maxlength=200 prop:value=strategy on:input=move |event| {
                        let value = text(&event);
                        set(&|of| of.strategy.clone_from(&value));
                    } />
                </label>
                <label class=COLUMN>
                    {tl("budget")}
                    <input class=INPUT inputmode="decimal" maxlength=32 prop:value=budget on:input=move |event| {
                        let value = text(&event);
                        set(&|of| of.budget.clone_from(&value));
                    } />
                </label>
            </div>
        </fieldset>
    }
}

type Edit = Box<dyn Fn(&mut Draft)>;

/// The pictures and the ready videos of a РСЯ ad.
#[component]
fn Media(
    scope: LinkScope,
    data: Memo<CompanyLaunch>,
    draft: RwSignal<Option<Draft>>,
    settings: Memo<CompanyLaunchSettings>,
    edit: Callback<Edit>,
) -> impl IntoView {
    let id = scope.group.to_string();
    let ad = Memo::new(move |_| {
        let (images, preview) = settings.with(|of| {
            let own = of.ad_images.clone();
            own.map(|own| (own.images, own.preview_image))
                .unwrap_or_default()
        });
        AdImages {
            id: id.clone(),
            images,
            preview,
        }
    });
    // Only a picture that is saved as it is shown has been checked.
    let touched = Memo::new(move |_| {
        draft.with(|draft| {
            draft
                .as_ref()
                .map(|draft| draft.touched.clone())
                .unwrap_or_default()
        })
    });
    let checks = Memo::new(move |_| {
        let touched = touched.get();
        data.with(|data| {
            let saved = data.settings.ad_images.as_ref();
            let saved = saved.map(|of| of.images.as_slice()).unwrap_or_default();
            let check = |image: &RsyaImage| {
                if touched.contains(&image.id) {
                    return None;
                }
                let at = saved.iter().position(|of| of == image)?;
                data.image_checks.as_ref()?.get(at).cloned()
            };
            ad.with(|ad| ad.images.iter().map(check).collect::<Vec<_>>())
        })
    });
    let ready = Callback::new(move |()| {
        Some(Box::new(move |change: RsyaGroupEdit| {
            let (done, saved) = oneshot::channel();
            let new = window().crypto().map(|crypto| crypto.random_uuid());
            let new = new.unwrap_or_default();
            edit.try_run(Box::new(move |draft: &mut Draft| {
                draft.media = true;
                let ad = draft
                    .settings
                    .ad_images
                    .get_or_insert_with(|| CompanyLaunchImages {
                        images: Vec::new(),
                        preview_image: String::new(),
                    });
                if let RsyaGroupEdit::ImageSet { index, .. } = &change
                    && let Some(image) = ad.images.get(*index as usize)
                {
                    draft.touched.push(image.id.clone());
                }
                edit_images(ad, change.clone(), new.clone());
            }));
            let _ = done.send(());
            saved
        }) as ReadyEdit)
    });
    let videos = VIDEOS.map(|(ratio, of)| {
        let link = move || {
            settings.with(|settings| {
                let mut videos = settings.ad_videos.clone().unwrap_or_default();
                of(&mut videos).take().unwrap_or_default()
            })
        };
        let typed = move |event| {
            let link = Some(event_target_value(&event)).filter(|link| !link.is_empty());
            edit.run(Box::new(move |draft: &mut Draft| {
                draft.media = true;
                let videos = draft.settings.ad_videos.get_or_insert_default();
                *of(videos) = link.clone();
            }));
        };
        view! {
            <label class=COLUMN>
                <span>{tla("videoLink", &[("ratio", ratio)])}</span>
                <input type="url" class=INPUT prop:value=link on:input=typed />
            </label>
        }
    });
    view! {
        <RsyaImages project=scope.project ad checks ready />
        <section class="flex flex-col gap-2 rounded-lg border border-line p-3">
            <h4 class="font-medium">{tl("videos")}</h4>
            <p class="text-xs text-ink-muted">{tl("videosHint")}</p>
            {videos.collect_view()}
        </section>
    }
}
