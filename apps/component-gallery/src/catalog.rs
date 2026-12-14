#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Component {
    #[default]
    Button,
    TextInput,
    Checkbox,
    Slider,
    Progress,
    Badge,
    Card,
    Alert,
}

impl Component {
    pub const ALL: [Self; 8] = [
        Self::Button,
        Self::TextInput,
        Self::Checkbox,
        Self::Slider,
        Self::Progress,
        Self::Badge,
        Self::Card,
        Self::Alert,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Button => "Button",
            Self::TextInput => "Text Input",
            Self::Checkbox => "Checkbox",
            Self::Slider => "Slider",
            Self::Progress => "Progress Bar",
            Self::Badge => "Badge",
            Self::Card => "Card",
            Self::Alert => "Alert",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            Self::Button | Self::TextInput | Self::Checkbox | Self::Slider => "Inputs",
            Self::Progress | Self::Badge | Self::Alert => "Feedback",
            Self::Card => "Layout",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Button => "Trigger an action with semantic variants and sizes.",
            Self::TextInput => "Labeled text entry; state belongs to the consumer.",
            Self::Checkbox => "Select or clear a binary option.",
            Self::Slider => "Adjust a numeric percentage between 0 and 100.",
            Self::Progress => "Show a bounded percentage with a text equivalent.",
            Self::Badge => "Display a short semantic status label.",
            Self::Card => "Group related content with a heading and a body.",
            Self::Alert => "Explain a status with an explicit title and detail.",
        }
    }
}

pub fn filtered(query: &str) -> impl Iterator<Item = Component> + '_ {
    let q = query.trim().to_lowercase();
    Component::ALL.into_iter().filter(move |c| {
        c.name().to_lowercase().contains(&q) || c.category().to_lowercase().contains(&q)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn unique_names_and_search() {
        assert_eq!(
            Component::ALL
                .iter()
                .map(|c| c.name())
                .collect::<HashSet<_>>()
                .len(),
            8
        );
        assert_eq!(
            filtered("  BUTTON ").collect::<Vec<_>>(),
            vec![Component::Button]
        );
        assert_eq!(filtered("feedback").count(), 3);
        assert_eq!(filtered("unknown").count(), 0);
    }
}
