use ayaz_language_service::AyazMeaningKind;

/// The colours for which an editor asks.
pub struct AyazColour;

impl AyazColour {
    /// How an editor calls each of them when he asks for its colour. The order is part of what they
    /// have agreed upon, and `package.json` of the extension has a colour for each name.
    pub const ALL: [(AyazMeaningKind, &'static str); 17] = [
        (AyazMeaningKind::Package, "namespace"),
        (AyazMeaningKind::Type, "type"),
        (AyazMeaningKind::Trait, "trait"),
        (AyazMeaningKind::Function, "function"),
        (AyazMeaningKind::Event, "event"),
        (AyazMeaningKind::Thing, "thing"),
        (AyazMeaningKind::Constant, "const"),
        (AyazMeaningKind::Measure, "measure"),
        (AyazMeaningKind::Script, "script"),
        (AyazMeaningKind::Start, "inject"),
        (AyazMeaningKind::Field, "field"),
        (AyazMeaningKind::Parameter, "parameter"),
        (AyazMeaningKind::Subject, "subject"),
        (AyazMeaningKind::Unit, "unit"),
        (AyazMeaningKind::Math, "builtin"),
        (AyazMeaningKind::Keyword, "keyword"),
        (AyazMeaningKind::Basic, "basic"),
    ];

    /// The number of a colour, as it stands in the list above.
    pub fn number_of(kind: AyazMeaningKind) -> usize {
        Self::ALL.iter().position(|(own, _)| *own == kind).unwrap_or_default()
    }

    /// Its name.
    pub fn name_of(kind: AyazMeaningKind) -> &'static str {
        Self::ALL.iter().find(|(own, _)| *own == kind).map_or("", |(_, name)| name)
    }
}
