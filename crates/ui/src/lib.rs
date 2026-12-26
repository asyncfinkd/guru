//! Shared GURU UI primitives using the shared stylesheet and semantic HTML.

mod composed;
mod disclosure;
mod fields;
mod popover;
mod primitives;

pub use composed::{
    ChoiceButton, ChoiceGroup, DataTable, Dialog, EmptyTableRow, HeaderCell, TableCell, TableHead,
    TableRow, confirm,
};
pub use disclosure::{
    Disclosure, DisclosurePreference, DisclosureScope, ProjectDisclosureScope,
    disclosure_preference, disclosure_storage_key, encode_component, manual_activation,
    project_disclosure_identity,
};
pub use fields::{
    Checkbox, FieldShell, SelectField, TextAreaField, TextField, fit_textarea, use_auto_grow,
    use_controlled_select,
};
pub use popover::{Popover, PopoverAlign};
pub use primitives::{Alert, Button, ButtonVariant, Card, Skeleton, StatusKind, StatusPill};
