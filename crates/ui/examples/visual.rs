use guru_ui::*;
use leptos::prelude::*;

const LONG_TEXT: &str =
    "Керамическая фигурка ручной работы в подарочной упаковке. Доставка по Москве и всей России.";

#[component]
fn Reactive() -> impl IntoView {
    let (active, set_active) = signal(false);
    view! {
        <main class="mx-auto max-w-3xl px-6 py-10" id="ui-fixture">
            <Card class_name="flex flex-col gap-5 p-5">
                <Button class_name="self-start" variant=Signal::derive(move || if active.get() { ButtonVariant::Primary } else { ButtonVariant::Secondary }) on:click=move |_| set_active.update(|value| *value = !*value)>"Переключить"</Button>
                <ProjectDisclosureScope user_id="fixture-user" project_id="fixture-project">
                    <Disclosure id="reactive-detail" preference="reactive-detail" open=active class_name="rounded-lg border border-line">
                        <summary class="cursor-pointer px-3 py-2 text-sm font-medium">"Подробности"</summary>
                        <p class="px-3 py-2 text-sm">"Информация о продукте"</p>
                    </Disclosure>
                </ProjectDisclosureScope>
            </Card>
        </main>
    }
}

#[component]
fn Extras() -> impl IntoView {
    let (confirmed, set_confirmed) = signal(0);
    view! {
        <main class="mx-auto max-w-3xl px-6 py-10" id="ui-fixture">
            <Card class_name="flex flex-col gap-5 p-5">
                <div class="flex flex-wrap gap-2">
                    <Button variant=ButtonVariant::Ghost attr:title="Редактировать запись">"Редактировать"</Button>
                    <Button variant=ButtonVariant::Secondary on:click=move |_| { if confirm("Удалить запись?") {set_confirmed.update(|value| *value += 1);} }>"Удалить"</Button>
                </div>
                <output data-confirmed>{confirmed}</output>
                <DataTable>
                    <TableHead><HeaderCell>"Показатель"</HeaderCell><HeaderCell>"Значение"</HeaderCell></TableHead>
                    <tbody><EmptyTableRow columns=2>"Нет данных"</EmptyTableRow></tbody>
                </DataTable>
            </Card>
        </main>
    }
}

#[component]
fn Overlays() -> impl IntoView {
    let (picked, set_picked) = signal(false);
    let (popover, set_popover) = signal(false);
    let (dialog, set_dialog) = signal(false);
    let anchor = NodeRef::<leptos::html::Button>::new();
    view! {
        <ChoiceGroup label="Фильтр">
            <ChoiceButton pressed=Signal::derive(move || !picked.get()) on:click=move |_| set_picked.set(false)>"Все"</ChoiceButton>
            <ChoiceButton pressed=picked on:click=move |_| set_picked.set(true)>"Заполнены"</ChoiceButton>
        </ChoiceGroup>
        <ProjectDisclosureScope user_id="fixture-user" project_id="fixture-project">
            <Disclosure preference="fixture-detail" id="fixture-detail" class_name="rounded-lg border border-line">
                <summary class="cursor-pointer px-3 py-2 text-sm font-medium">"Подробности"</summary>
                <div class="px-3 py-2 text-sm">"Информация о продукте"</div>
            </Disclosure>
        </ProjectDisclosureScope>
        <DataTable>
            <TableHead><HeaderCell>"Показатель"</HeaderCell><HeaderCell>"Значение"</HeaderCell></TableHead>
            <tbody><TableRow><TableCell>"Цена"</TableCell><TableCell>"1200 ₽"</TableCell></TableRow></tbody>
        </DataTable>
        <div class="flex flex-wrap gap-2">
            <button type="button" node_ref=anchor class="inline-flex h-10 items-center justify-center gap-2 rounded-lg px-4 text-sm font-medium transition-colors disabled:cursor-not-allowed bg-brand text-on-brand hover:bg-brand-hover disabled:opacity-60" on:click=move |_| set_popover.update(|open| *open = !*open)>"Открыть меню"</button>
            <Button variant=ButtonVariant::Secondary on:click=move |_| set_dialog.set(true)>"Открыть диалог"</Button>
        </div>
        <Popover anchor=anchor open=popover on_close=Callback::new(move |_| set_popover.set(false)) class_name="w-56" role=Some("dialog".into()) aria_label=Some("Меню".into())>
            <p class="text-sm">"Информация о продукте"</p>
            <Button variant=ButtonVariant::Ghost on:click=move |_| set_popover.set(false)>"Закрыть меню"</Button>
        </Popover>
        <Show when=move || dialog.get()>
            <Dialog attr:aria-labelledby="fixture-dialog-title" on_cancel=Callback::new(move |_| set_dialog.set(false)) class_name="m-auto max-w-lg rounded-xl border border-line bg-surface p-6 text-ink backdrop:bg-black/30">
                <h2 id="fixture-dialog-title" class="mt-1 text-base font-semibold">"Подтвердить действие"</h2>
                <p class="mt-3 text-sm">"Информация о продукте"</p>
                <Button variant=ButtonVariant::Secondary class_name="mt-4" on:click=move |_| set_dialog.set(false)>"Закрыть диалог"</Button>
            </Dialog>
        </Show>
    }
}

#[component]
fn Fixture() -> impl IntoView {
    let (plain, set_plain) = signal(LONG_TEXT.to_owned());
    let (email, set_email) = signal("fixture@example.test".to_owned());
    let (description, set_description) = signal("Описание продукта.\nУсловия доставки.".to_owned());
    let (choice, set_choice) = signal("product".to_owned());
    let (checked, set_checked) = signal(false);
    let (submissions, set_submissions) = signal(0);
    view! {
        <main class="mx-auto max-w-3xl px-6 py-10" id="ui-fixture">
            <Card class_name="flex flex-col gap-5 p-5">
                <div class="flex flex-wrap gap-2">
                    <Button>"Сохранить"</Button>
                    <Button variant=ButtonVariant::Secondary>"Отмена"</Button>
                    <Button variant=ButtonVariant::Ghost>"Закрыть"</Button>
                    <Button attr:disabled=true>"Сохранить"</Button>
                    <Button variant=ButtonVariant::Secondary attr:disabled=true>"Отмена"</Button>
                    <Button variant=ButtonVariant::Ghost attr:disabled=true>"Закрыть"</Button>
                </div>
                <form class="flex flex-col gap-4" on:submit=move |event| {
                    event.prevent_default(); set_submissions.update(|count| *count += 1);
                }>
                    <TextField label="Email" input_type="email" attr:required=true attr:autocomplete="email" value=email on_change=Callback::new(move |value| set_email.set(value)) />
                    <TextField label="Название" hint="Введите название продукта." value=plain on_change=Callback::new(move |value| set_plain.set(value)) />
                    <TextField label="Пароль" input_type="password" error="Не короче 10 символов" value="short" />
                    <TextField label="Цена, ₽" input_mode="decimal" value="1200" />
                    <TextAreaField label="Описание" hint="Опишите продукт." hint_above=true value=description on_change=Callback::new(move |value| set_description.set(value)) />
                    <SelectField label="Тип продукта" value=choice on_change=Callback::new(move |value| set_choice.set(value))>
                        <option value="product">"Продукт"</option>
                        <option value="service">"Услуга"</option>
                    </SelectField>
                    <label class="flex items-center gap-2 text-sm text-ink-muted">
                        <Checkbox checked=checked on_change=Callback::new(move |value| set_checked.set(value)) />
                        <span>"Показать архивные"</span>
                    </label>
                    <Button button_type="submit" class_name="self-start">"Сохранить"</Button>
                    <output data-submissions>{submissions}</output>
                </form>
                <div class="flex flex-wrap items-center gap-2">
                    <StatusPill status=StatusKind::NotStarted label="Не начато" />
                    <StatusPill status=StatusKind::InProgress label="В работе" />
                    <StatusPill status=StatusKind::Ready label="Готово" />
                    <StatusPill status=StatusKind::Problem label="Проблема" />
                    <StatusPill status=StatusKind::NotRequired label="Не требуется" />
                </div>
                <Alert>"Не удалось сохранить данные."</Alert>
                <Skeleton class_name="h-10 w-full" />
                <Overlays />
            </Card>
        </main>
    }
}

fn main() {
    #[cfg(target_arch = "wasm32")]
    {
        let sample = location().search().unwrap_or_default();
        leptos::mount::mount_to_body(move || {
            if sample == "?reactive=1" {
                view! { <Reactive /> }.into_any()
            } else if sample == "?extras=1" {
                view! { <Extras /> }.into_any()
            } else {
                view! { <Fixture /> }.into_any()
            }
        });
    }
}
