//! The draft of a company's launch settings and what its plan was approved for.
//! Port of the plain parts of `company-launch.tsx` and `company-paid-plan.tsx`.

use guru_contracts::{
    CompanyLaunch, CompanyLaunchImages, CompanyLaunchSettings, CompanyPlanSource, RsyaAdList,
    RsyaGroupEdit,
};

pub const IMAGES: usize = 5;

/// The saved settings; without a template of its own the group has the
/// recommended one.
pub fn saved_settings(data: &CompanyLaunch) -> CompanyLaunchSettings {
    let mut settings = data.settings.clone();
    let template = settings.utm_template.take();
    settings.utm_template = Some(template.unwrap_or_else(|| data.recommended_utm.clone()));
    settings
}

/// What the user has changed and the version it was changed from.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    pub settings: CompanyLaunchSettings,
    pub version: i64,
    /// Pictures and videos count as changed once they were touched, even when
    /// they are the same again.
    pub media: bool,
    /// The ids of the pictures that were changed: their saved check is not theirs.
    pub touched: Vec<String>,
    /// Every change gets the next number.
    pub change: u32,
}

impl Draft {
    pub fn of(data: &CompanyLaunch) -> Self {
        Self {
            settings: saved_settings(data),
            version: data.version,
            media: false,
            touched: Vec::new(),
            change: 0,
        }
    }

    pub fn unchanged(&self, data: &CompanyLaunch) -> bool {
        !self.media && self.settings == saved_settings(data)
    }
}

/// Whether an approved plan is for what is saved now.
pub fn same_context(approved: &CompanyPlanSource, now: Option<&CompanyPlanSource>) -> bool {
    let strategy = |of: &CompanyPlanSource| of.strategy.clone().unwrap_or_default();
    now.is_some_and(|now| {
        (&approved.page.key, &approved.page.url) == (&now.page.key, &now.page.url)
            && (&approved.goal.id, &approved.goal.counter) == (&now.goal.id, &now.goal.counter)
            && approved.period == now.period
            && strategy(approved) == strategy(now)
    })
}

/// An edit of the ad's pictures; `new` is the id of an added one.
pub fn edit_images(ad: &mut CompanyLaunchImages, edit: RsyaGroupEdit, new: String) {
    match edit {
        RsyaGroupEdit::ImageAdd { mut image, .. } => {
            if ad.images.len() >= IMAGES {
                return;
            }
            if ad.preview_image.is_empty() {
                ad.preview_image.clone_from(&new);
            }
            image.id = new;
            ad.images.push(image);
        }
        RsyaGroupEdit::ImageSet {
            mut image, index, ..
        } => {
            if let Some(old) = ad.images.get_mut(index as usize) {
                image.id = std::mem::take(&mut old.id);
                *old = image;
            }
        }
        RsyaGroupEdit::ItemRemove {
            index,
            list: RsyaAdList::Images,
            ..
        } => {
            if (index as usize) < ad.images.len() {
                let gone = ad.images.remove(index as usize);
                if gone.id == ad.preview_image {
                    let first = ad.images.first();
                    ad.preview_image = first.map(|image| image.id.clone()).unwrap_or_default();
                }
            }
        }
        RsyaGroupEdit::Preview { image, .. } if ad.images.iter().any(|of| of.id == image) => {
            ad.preview_image = image;
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use guru_contracts::RsyaImage;

    use super::*;

    fn image(name: &str) -> RsyaImage {
        RsyaImage {
            height: 1,
            id: String::new(),
            link: true,
            mime: String::new(),
            name: name.into(),
            size: 0,
            url: name.into(),
            width: 1,
        }
    }

    #[test]
    fn a_plan_is_for_the_page_goal_period_and_strategy() {
        let source = serde_json::json!({
            "goal": {"counter": "1", "id": "2", "name": "Goal", "state": null},
            "group_id": "00000000-0000-4000-8000-000000000001",
            "launch_version": 1,
            "page": {"key": "home", "name": "Home", "url": "https://example.com/"},
            "period": {"start": "2026-01-01", "end": "2026-01-31"},
            "placement": "yandex_rsya",
            "strategy": null,
        });
        let approved: CompanyPlanSource = serde_json::from_value(source).unwrap();
        assert!(!same_context(&approved, None));
        let mut now = approved.clone();
        now.launch_version = 2;
        now.goal.name = "Renamed".into();
        now.strategy = Some(String::new());
        assert!(same_context(&approved, Some(&now)));
        now.strategy = Some("clicks".into());
        assert!(!same_context(&approved, Some(&now)));
    }

    #[test]
    fn the_preview_follows_the_pictures() {
        let mut ad = CompanyLaunchImages {
            images: vec![],
            preview_image: String::new(),
        };
        let own = || String::from("ad");
        for id in ["a", "b", "c", "d", "e", "f"] {
            let edit = RsyaGroupEdit::ImageAdd {
                ad: own(),
                image: image(id),
            };
            edit_images(&mut ad, edit, id.into());
        }
        assert_eq!(ad.images.len(), IMAGES);
        assert_eq!(ad.preview_image, "a");
        let edit = RsyaGroupEdit::ImageSet {
            ad: own(),
            image: image("other"),
            index: 1,
        };
        edit_images(&mut ad, edit, String::new());
        assert_eq!(
            (ad.images[1].id.as_str(), ad.images[1].name.as_str()),
            ("b", "other")
        );
        let preview = |image: &str| RsyaGroupEdit::Preview {
            ad: own(),
            image: image.into(),
        };
        edit_images(&mut ad, preview("unknown"), String::new());
        assert_eq!(ad.preview_image, "a");
        let remove = |index| RsyaGroupEdit::ItemRemove {
            ad: own(),
            index,
            list: RsyaAdList::Images,
        };
        edit_images(&mut ad, remove(0), String::new());
        assert_eq!(ad.preview_image, "b");
        edit_images(&mut ad, preview("c"), String::new());
        edit_images(&mut ad, remove(0), String::new());
        assert_eq!(ad.preview_image, "c");
    }
}
